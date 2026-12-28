use super::News;
use crate::act::Act;
use libpulse_binding as pulse;
use pulse::callbacks::ListResult;
use pulse::context::{Context, FlagSet, State, subscribe::InterestMaskSet};
use pulse::mainloop::standard::{IterateResult, Mainloop};
use pulse::proplist::Proplist;
use pulse::volume::{ChannelVolumes, Volume};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Level {
    pub volume: f32,
    pub muted: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Device {
    pub key: String,
    pub name: String,
    pub icon: &'static str,
    pub level: Level,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Playing {
    pub name: String,
    pub icons: Vec<String>,
    pub streams: Vec<(u32, Level)>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Audio {
    pub outputs: Vec<Device>,
    pub inputs: Vec<Device>,
    pub output: String,
    pub input: String,
    pub apps: Vec<Playing>,
    pub headsets: Vec<Headset>,
}
// NOTE: How a Bluetooth headset is used: for good sound, or with its microphone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Headset {
    pub key: String,
    pub address: String,
    pub ways: Vec<(String, String)>,
    pub way: String,
}

impl Playing {
    pub fn level(&self) -> Level {
        Level { volume: self.streams.iter().map(|s| s.1.volume).fold(0.0, f32::max), muted: self.streams.iter().all(|s| s.1.muted) }
    }
}
impl Audio {
    pub fn speaker(&self) -> Option<&Device> {
        self.outputs.iter().find(|d| d.key == self.output)
    }
    pub fn microphone(&self) -> Option<&Device> {
        self.inputs.iter().find(|d| d.key == self.input)
    }
    pub fn level(&self) -> Level {
        self.speaker().map(|d| d.level).unwrap_or_default()
    }
    pub fn percent(&self) -> u32 {
        (self.level().volume * 100.0).round() as u32
    }
    pub fn icon(&self) -> &'static str {
        match self.percent() {
            _ if self.level().muted => "volume_off",
            0 => "volume_mute",
            1..50 => "volume_down",
            _ => "volume_up",
        }
    }
    pub fn expect(&mut self, on: &Target, f: impl Fn(&mut Level)) {
        match on {
            Target::Speaker => self.outputs.iter_mut().filter(|d| d.key == self.output).for_each(|d| f(&mut d.level)),
            Target::Microphone => self.inputs.iter_mut().filter(|d| d.key == self.input).for_each(|d| f(&mut d.level)),
            Target::App(name) => self.apps.iter_mut().filter(|a| a.name == *name).flat_map(|a| &mut a.streams).for_each(|s| f(&mut s.1)),
        }
    }
    fn targets(&self, on: &Target) -> Vec<(&'static str, String)> {
        match on {
            Target::Speaker => vec![("sink", "@DEFAULT_SINK@".into())],
            Target::Microphone => vec![("source", "@DEFAULT_SOURCE@".into())],
            Target::App(name) => self.apps.iter().filter(|a| a.name == *name).flat_map(|a| &a.streams).map(|s| ("sink-input", s.0.to_string())).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Speaker,
    Microphone,
    App(String),
}

static WANTED: Mutex<BTreeMap<(String, String), String>> = Mutex::new(BTreeMap::new());
static MORE: Condvar = Condvar::new();

fn ask(what: String, whom: String, to: String) {
    if let Ok(mut w) = WANTED.lock() {
        w.insert((what, whom), to);
        MORE.notify_one();
    }
}
pub fn set_volume(a: &Audio, on: &Target, volume: f32) {
    for (kind, whom) in a.targets(on) {
        ask(format!("set-{kind}-volume"), whom.clone(), format!("{}%", (volume * 100.0).round() as u32));
        ask(format!("set-{kind}-mute"), whom, "0".into());
    }
}
pub fn set_mute(a: &Audio, on: &Target, mute: bool) {
    for (kind, whom) in a.targets(on) {
        ask(format!("set-{kind}-mute"), whom, if mute { "1" } else { "0" }.into());
    }
}
pub fn use_device(output: bool, key: &str) {
    ask(if output { "set-default-sink" } else { "set-default-source" }.into(), key.into(), String::new());
}
pub fn use_headset(key: &str, way: &str) {
    ask("set-card-profile".into(), key.into(), way.into());
}
// NOTE: "High Fidelity Playback (A2DP Sink, codec AAC)" becomes "Music · AAC".
fn way_name(name: &str, about: &str) -> Option<String> {
    let kind = if name.starts_with("a2dp") { "Music" } else if name.starts_with("headset") || name.starts_with("handsfree") { "Calls" } else { return None };
    let codec = about.rsplit_once("codec ").map(|c| c.1.trim_end_matches(')'));
    Some(codec.map_or(kind.into(), |c| format!("{kind} · {c}")))
}
fn carry_out() {
    loop {
        let Ok(mut w) = WANTED.lock() else { return };
        while w.is_empty() {
            let Ok(next) = MORE.wait(w) else { return };
            w = next;
        }
        let Some(((what, whom), to)) = w.pop_first() else { continue };
        drop(w);
        let mut c = Command::new("pactl");
        c.args([&what, &whom]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        if !to.is_empty() {
            c.arg(&to);
        }
        let _ = c.status();
    }
}

pub fn watch(news: News) {
    std::thread::spawn(carry_out);
    while listen(&news) {
        std::thread::sleep(Duration::from_secs(3));
    }
}

fn level(v: &ChannelVolumes, muted: bool) -> Level {
    Level { volume: (v.avg().0 as f64 / Volume::NORMAL.0 as f64 * 100.0).round() as f32 / 100.0, muted }
}
fn device(key: Option<&str>, description: Option<&str>, props: &Proplist, level: Level, output: bool) -> Device {
    let key = key.unwrap_or_default();
    let about = format!("{} {key}", description.unwrap_or_default()).to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| about.contains(w));
    let icon = if has(&["bluez", "headset", "headphone", "buds"]) {
        "headphones"
    } else if has(&["hdmi", "displayport"]) {
        "tv"
    } else if has(&["usb"]) {
        "usb"
    } else if output {
        "speaker"
    } else {
        "mic"
    };
    let name = props.get_str("node.nick").filter(|n| !n.is_empty()).or(description.map(String::from)).unwrap_or_else(|| key.into());
    Device { key: key.into(), name, icon, level }
}

fn listen(news: &News) -> bool {
    let Some(mut main) = Mainloop::new() else { return true };
    let Some(mut cx) = Context::new(&main, "najm") else { return true };
    if cx.connect(None, FlagSet::NOAUTOSPAWN, None).is_err() {
        return true;
    }
    let (changed, gone) = (Rc::new(Cell::new(true)), Rc::new(Cell::new(false)));
    let last = Rc::new(RefCell::new(None::<Audio>));
    let mut subscribed = false;
    loop {
        if !matches!(main.iterate(true), IterateResult::Success(_)) {
            return true;
        }
        match cx.get_state() {
            State::Ready => {}
            State::Failed | State::Terminated => return true,
            _ => continue,
        }
        if !subscribed {
            subscribed = true;
            let changed = changed.clone();
            cx.set_subscribe_callback(Some(Box::new(move |_, _, _| changed.set(true))));
            cx.subscribe(InterestMaskSet::SINK | InterestMaskSet::SOURCE | InterestMaskSet::SINK_INPUT | InterestMaskSet::CARD | InterestMaskSet::SERVER, |_| {});
        }
        if gone.get() {
            return false;
        }
        if changed.take() {
            look(&cx, news, &last, &gone);
        }
    }
}

// NOTE: Answers come in the order of the questions, so the last one has the whole picture.
fn look(cx: &Context, news: &News, last: &Rc<RefCell<Option<Audio>>>, gone: &Rc<Cell<bool>>) {
    let now = Rc::new(RefCell::new(Audio::default()));
    let ask = cx.introspect();
    let a = now.clone();
    ask.get_server_info(move |i| {
        let name = |n: &Option<std::borrow::Cow<str>>| n.as_deref().unwrap_or_default().to_string();
        let mut a = a.borrow_mut();
        (a.output, a.input) = (name(&i.default_sink_name), name(&i.default_source_name));
    });
    let a = now.clone();
    ask.get_sink_info_list(move |r| {
        // NOTE: The equalizer looks like an output, but the real one is behind it.
        if let ListResult::Item(s) = r
            && s.name.as_deref() != Some(super::eq::NODE)
        {
            a.borrow_mut().outputs.push(device(s.name.as_deref(), s.description.as_deref(), &s.proplist, level(&s.volume, s.mute), true));
        }
    });
    let a = now.clone();
    ask.get_source_info_list(move |r| {
        if let ListResult::Item(s) = r
            && s.monitor_of_sink.is_none()
        {
            a.borrow_mut().inputs.push(device(s.name.as_deref(), s.description.as_deref(), &s.proplist, level(&s.volume, s.mute), false));
        }
    });
    let a = now.clone();
    ask.get_card_info_list(move |r| {
        if let ListResult::Item(c) = r
            && let Some(key) = c.name.as_deref().filter(|n| n.starts_with("bluez_card."))
        {
            let word = |w: &Option<std::borrow::Cow<str>>| w.as_deref().unwrap_or_default().to_string();
            let ways = c.profiles.iter().filter(|p| p.available).filter_map(|p| Some((word(&p.name), way_name(&word(&p.name), &word(&p.description))?))).collect();
            let way = c.active_profile.as_ref().map(|p| word(&p.name)).unwrap_or_default();
            a.borrow_mut().headsets.push(Headset { key: key.into(), address: key["bluez_card.".len()..].replace('_', ":"), ways, way });
        }
    });
    let (news, last, gone) = (news.clone(), last.clone(), gone.clone());
    ask.get_sink_input_info_list(move |r| match r {
        ListResult::Item(s) if s.proplist.get_str("node.name").is_some_and(|n| n.starts_with(super::eq::NODE)) => {}
        ListResult::Item(s) => {
            let prop = |k: &str| s.proplist.get_str(k).filter(|v| !v.is_empty());
            let name = prop("application.name").or(s.name.as_deref().map(String::from)).unwrap_or_else(|| "Unknown".into());
            let stream = (s.index, level(&s.volume, s.mute));
            let mut a = now.borrow_mut();
            match a.apps.iter_mut().find(|x| x.name == name) {
                Some(app) => app.streams.push(stream),
                None => {
                    let icons = [prop("application.process.binary"), prop("application.icon_name"), Some(name.to_lowercase())];
                    a.apps.push(Playing { name, icons: icons.into_iter().flatten().collect(), streams: vec![stream] });
                }
            }
        }
        _ => {
            let now = now.borrow().clone();
            if last.borrow().as_ref() != Some(&now) {
                *last.borrow_mut() = Some(now.clone());
                if !news.send(Act::Audio(Arc::new(now))) {
                    gone.set(true);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_ways_of_a_headset() {
        let say = |n, a| way_name(n, a).unwrap_or_default();
        assert_eq!(say("a2dp-sink", "High Fidelity Playback (A2DP Sink, codec AAC)"), "Music · AAC");
        assert_eq!(say("headset-head-unit", "Headset Head Unit (HSP/HFP, codec mSBC)"), "Calls · mSBC");
        assert_eq!((say("a2dp-sink", "Music"), way_name("off", "Off")), ("Music".into(), None));
    }
}
