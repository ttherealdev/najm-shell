//! The wallpaper: what is on the screen, how the next one comes, and its colours

pub mod colours;
mod layer;
pub mod picker;
pub mod strip;

pub use layer::view;

use crate::services::walls::{Wall, whole};
use colours::Memory;
use jiff::Zoned;
use najm_core::config::Config;
use najm_ui::paint::Color;
use picker::Picker;
use serde_json::{Map, Value, json};
use strip::Strip;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub enum Do {
    List(Arc<[Wall]>),
    /// Use this one. It opens from this point of the screen, 0 to 1 across and down.
    Set(String, (f32, f32)),
    Random,
    Next,
    /// Find out what there is, if that isn't known
    Look,
    /// The pictures of this change are there (or it has waited long enough)
    Started(u32),
    Settled(u32),
    SchemeSoon(u32),
    SchemeDone,
    KeepMemory(u32),
    /// The main colour a wallpaper would give
    Accent(String, Color),
    Picker(picker::Do),
    Strip(strip::Do),
    /// Look what is in the folders again
    Again,
    /// This wallpaper has no colours of its own any more, or none has
    ForgetThis,
    ForgetAll,
    /// The colours of this one are for all that have none
    MakeDefault,
}
pub enum Effect {
    In(u64, Do),
    /// Change settings: a section, and what in it
    Set(&'static str, Map<String, Value>),
    List,
    Scheme(Vec<String>),
    ThemeApps,
    Remember(Value),
    LookAt(String, Vec<String>),
    /// One was chosen in the strip: whatever shows it can close
    Chosen,
}

/// How a wallpaper takes the place of another
pub struct Change {
    pub from: Option<PathBuf>,
    pub to: PathBuf,
    pub kind: &'static str,
    pub ms: f32,
    pub turn: u32,
    pub started: bool,
    pub origin: (f32, f32),
    /// Small pictures of others, for a transition that is made of them
    pub thumbs: Vec<PathBuf>,
}

/// najm's own, in one shader; the first is not among the surprises
pub const OWN: [&str; 6] = ["fade", "ripple", "burn", "glitch", "iris", "blinds"];
/// Ported from skwd: a shader file each
pub const PORTED: [&str; 44] = [
    "bounce", "chromatic-bloom", "circle-crop", "colour-distance", "crazy-parametric", "crosshatch", "crosswarp", "directional",
    "directional-scaled", "directional-wipe", "edge-transition", "fadecolor", "flyeye", "glitch-displace", "heat-melt", "ink-splash",
    "inkwell-drop", "liquid-ripple", "morph", "mosaic-tumble", "overexposure", "parametric-glitch", "perlin", "pixelate",
    "pixelfade-wave", "plasma-flow", "polar-function", "polka-dots-curtain", "puzzle-right", "randomsquares", "smoke", "soft-warp-fade",
    "static-fade", "voronoi-shatter", "wave-warp", "zoom-blur-pull", "skwd-glitch", "skwd-iris", "crossfade", "photo-cutout", "crop-relay",
    "paper-heart", "slat-turn", "sunlit-arcade",
];
/// How long it waits for pictures before it goes on without them
const PATIENCE_MS: u64 = 1500;

pub struct Walls {
    pub list: Arc<[Wall]>,
    pub listing: bool,
    /// On the screen, or on its way there
    pub shown: Option<PathBuf>,
    pub change: Option<Change>,
    preview: Option<String>,
    turn: u32,
    /// Transitions still to come before one comes again
    deck: Vec<&'static str>,
    last: &'static str,
    chance: u64,
    /// Go on to the next one once the list is there: at random, or in order
    waiting: Option<Do>,
    /// The minute since which this one has been up
    since: Option<i64>,

    memory: Option<Memory>,
    memory_turn: u32,
    seen: Option<(String, najm_core::config::Colors)>,
    asked: String,
    scheme_turn: u32,
    engine: bool,
    again: bool,
    /// What the scheme on disk was made from
    pub tag: String,

    pub picker: Option<Picker>,
    pub strip: Strip,
}
impl Default for Walls {
    fn default() -> Self {
        Self {
            list: [].into(),
            listing: false,
            shown: None,
            change: None,
            preview: None,
            turn: 0,
            deck: vec![],
            last: "",
            chance: Zoned::now().timestamp().as_nanosecond() as u64 | 1,
            waiting: None,
            since: None,
            memory: None,
            memory_turn: 0,
            seen: None,
            asked: String::new(),
            scheme_turn: 0,
            engine: false,
            again: false,
            tag: String::new(),
            picker: None,
            strip: Strip::default(),
        }
    }
}

fn map(k: &str, v: Value) -> Map<String, Value> {
    Map::from_iter([(k.to_string(), v)])
}

impl Walls {
    pub fn new(tag: String) -> Self {
        Self { tag, ..Self::default() }
    }
    /// A number below `n`
    fn dice(&mut self, n: usize) -> usize {
        // xorshift: good enough for surprises
        self.chance ^= self.chance << 13;
        self.chance ^= self.chance >> 7;
        self.chance ^= self.chance << 17;
        (self.chance % n.max(1) as u64) as usize
    }
    fn mix<T>(&mut self, all: &mut [T]) {
        for i in (1..all.len()).rev() {
            all.swap(i, self.dice(i + 1));
        }
    }
    fn pick_kind(&mut self, s: &Config) -> &'static str {
        let own = OWN.iter().chain(&PORTED).find(|k| **k == s.wallpaper.transition);
        if let Some(k) = own {
            return k;
        }
        if self.deck.is_empty() {
            let mut all: Vec<_> = OWN[1..].iter().chain(&PORTED).copied().collect();
            self.mix(&mut all);
            // not the same one twice in a row
            if all.last() == Some(&self.last) {
                all.rotate_right(1);
            }
            self.deck = all;
        }
        self.last = self.deck.pop().unwrap_or("fade");
        self.last
    }

    /// Bring a picture up. `from` is what is seen now, unless something else is said.
    fn show(&mut self, to: PathBuf, from: Option<PathBuf>, origin: (f32, f32), fancy: bool, s: &Config, out: &mut Vec<Effect>) {
        self.turn += 1;
        let fancy = fancy && s.wallpaper.transition != "fade";
        let kind = if fancy { self.pick_kind(s) } else { "fade" };
        let mut thumbs = vec![];
        if kind == "mosaic-tumble" {
            thumbs = self.list.iter().filter_map(|w| w.thumb.clone()).collect();
            self.mix(&mut thumbs);
            thumbs.truncate(20);
        }
        let ms = if fancy { s.wallpaper.transition_ms.max(300) as f32 } else { 420.0 };
        self.shown = Some(to.clone());
        self.change = Some(Change { from, to, kind, ms, turn: self.turn, started: false, origin, thumbs });
        out.push(Effect::In(PATIENCE_MS, Do::Started(self.turn)));
    }
    /// What the settings say it should be
    fn chosen(s: &Config) -> Option<PathBuf> {
        Some(whole(&s.wallpaper.path)).filter(|p| !p.as_os_str().is_empty())
    }

    /// Bring this in line with the settings and the clock
    pub fn follow(&mut self, s: &Config, now: &Zoned, gaming: bool) -> Vec<Effect> {
        let mut out = vec![];
        let path = s.wallpaper.path.clone();
        let want = self.preview.as_ref().map(|p| whole(p)).or_else(|| Self::chosen(s));
        if want != self.shown {
            match (want, self.shown.take()) {
                (Some(to), Some(from)) => self.show(to, Some(from), (0.5, 0.5), self.preview.is_none(), s, &mut out),
                // the first one is just there
                (to, _) => (self.shown, self.change) = (to, None),
            }
        }

        let minute = now.timestamp().as_second() / 60;
        let since = *self.since.get_or_insert(minute);
        if s.wallpaper.rotate > 0 && !gaming && minute - since >= s.wallpaper.rotate as i64 {
            self.since = Some(minute);
            out.push(Effect::In(0, Do::Next));
        }

        // ── Colours ──
        let state = (path.clone(), s.colors.clone());
        if self.seen.as_ref() != Some(&state) {
            let memory = self.memory.get_or_insert_with(|| {
                let file = najm_core::files::read_json(&najm_core::paths::state().join("walls.json"));
                Memory::read(file, &path, &s.colors)
            });
            match self.seen.replace(state) {
                Some((old, _)) if s.colors.per_wall && old != path && !path.is_empty() => {
                    let change = memory.recall(&path, &s.colors);
                    if !change.is_empty() {
                        // They come from there: this is not somebody choosing them
                        self.seen = Some((path.clone(), colours::with(&s.colors, &change)));
                        out.push(Effect::Set("colors", change));
                    }
                    self.since = Some(minute);
                }
                Some((old, colours)) if s.colors.per_wall && old == path && !path.is_empty() && Memory::differ(&colours, &s.colors) => {
                    if memory.remember(&path, &s.colors) {
                        self.memory_turn += 1;
                        out.push(Effect::In(400, Do::KeepMemory(self.memory_turn)));
                    }
                }
                _ => {}
            }
        }
        let asked = colours::request(&s.colors, &path, &colours::mode(&s.colors, now.time()));
        if asked != self.asked {
            self.asked = asked;
            self.scheme_turn += 1;
            out.push(Effect::In(150, Do::SchemeSoon(self.scheme_turn)));
        }
        out
    }

    fn make_scheme(&mut self, s: &Config, now: &Zoned, out: &mut Vec<Effect>) {
        if self.tag == self.asked {
            return;
        }
        if self.engine {
            self.again = true;
            return;
        }
        self.engine = true;
        let file = najm_core::paths::state().join("scheme.json");
        out.push(Effect::Scheme(colours::command(&s.colors, &s.wallpaper.path, &colours::mode(&s.colors, now.time()), &file.to_string_lossy())));
    }

    pub fn act(&mut self, what: Do, s: &Config, now: &Zoned) -> Vec<Effect> {
        let mut out = vec![];
        match what {
            Do::Again => self.look(&mut out),
            Do::ForgetThis => self.change_memory(s, |m| m.forget(&s.wallpaper.path), &mut out),
            Do::ForgetAll => self.change_memory(s, Memory::forget_all, &mut out),
            Do::MakeDefault => self.change_memory(s, |m| m.make_default(&s.colors), &mut out),
            Do::List(all) => {
                (self.list, self.listing) = (all, false);
                if let Some(p) = &mut self.picker {
                    out.extend(p.listed(&self.list, s, now));
                }
                self.strip.listed(&self.list, &s.wallpaper.path);
                if let Some(d) = self.waiting.take().filter(|_| !self.list.is_empty()) {
                    out.extend(self.act(d, s, now));
                }
            }
            Do::Set(path, origin) => {
                let to = whole(&path);
                let real = Self::chosen(s);
                // Chosen while it was only looked at, or chosen again: it comes in once more, properly
                if self.shown.as_ref() == Some(&to) {
                    if s.wallpaper.transition != "fade" {
                        self.show(to, real, origin, true, s, &mut out);
                    }
                } else {
                    let from = self.shown.clone();
                    self.show(to, from, origin, true, s, &mut out);
                }
                self.preview = None;
                self.since = Some(now.timestamp().as_second() / 60);
                out.push(Effect::Set("wallpaper", map("path", path.into())));
            }
            Do::Look if self.list.is_empty() => self.look(&mut out),
            Do::Look => {}
            Do::Random | Do::Next if self.list.is_empty() => {
                self.waiting = Some(what);
                self.look(&mut out);
            }
            Do::Next if !s.wallpaper.shuffle => {
                let i = self.list.iter().position(|w| w.path == s.wallpaper.path).map_or(0, |i| (i + 1) % self.list.len());
                return self.act(Do::Set(self.list[i].path.clone(), (0.5, 0.5)), s, now);
            }
            Do::Random | Do::Next => {
                let others: Vec<String> = self.list.iter().filter(|w| w.path != s.wallpaper.path).map(|w| w.path.clone()).collect();
                if !others.is_empty() {
                    let i = self.dice(others.len());
                    return self.act(Do::Set(others[i].clone(), (0.5, 0.5)), s, now);
                }
            }
            Do::Started(turn) => {
                if let Some(c) = self.change.as_mut().filter(|c| c.turn == turn && !c.started) {
                    c.started = true;
                    // a few frames more, so the last one is drawn
                    out.push(Effect::In(c.ms as u64 + 60, Do::Settled(turn)));
                }
            }
            Do::Settled(turn) => drop(self.change.take_if(|c| c.turn == turn)),

            Do::SchemeSoon(turn) => {
                if turn == self.scheme_turn {
                    self.make_scheme(s, now, &mut out);
                }
            }
            Do::SchemeDone => {
                self.engine = false;
                if std::mem::take(&mut self.again) {
                    self.make_scheme(s, now, &mut out);
                } else if s.colors.apps {
                    out.push(Effect::ThemeApps);
                }
            }
            Do::KeepMemory(turn) => {
                if let Some(m) = self.memory.as_ref().filter(|_| turn == self.memory_turn) {
                    out.push(Effect::Remember(m.json()));
                }
            }

            Do::Accent(path, c) => {
                if let Some(p) = &mut self.picker {
                    p.accent(&path, c);
                }
            }
            Do::Picker(d) => return self.pick(d, s, now),
            Do::Strip(d) => {
                if matches!(d, strip::Do::Find(_)) {
                    self.look(&mut out);
                }
                for e in self.strip.act(d, &self.list, &s.wallpaper.path, s.launcher.wall_preview) {
                    match e {
                        strip::Out::In(ms, d) => out.push(Effect::In(ms, Do::Strip(d))),
                        strip::Out::Preview(p) => self.preview(p),
                        strip::Out::Chosen(path) => {
                            out.extend(self.act(Do::Set(path, (0.5, 0.5)), s, now));
                            out.push(Effect::Chosen);
                        }
                    }
                }
            }
        }
        out
    }
    /// What is on the screen as a picture: of a video, its small one
    pub fn still(&self) -> Option<PathBuf> {
        let p = self.shown.as_ref()?;
        if !najm_ui::video::is_video(p) {
            return Some(p.clone());
        }
        self.list.iter().find(|w| whole(&w.path) == *p)?.thumb.clone()
    }
    /// Show one, but don't keep it; nothing for the real one
    pub fn preview(&mut self, p: Option<String>) {
        self.preview = p;
    }
    /// Whether this wallpaper has colours of its own, and how many do
    pub fn own_colours(&self, path: &str) -> (bool, usize) {
        self.memory.as_ref().map_or((false, 0), |m| (m.has(path), m.count()))
    }
    fn change_memory(&mut self, s: &Config, f: impl FnOnce(&mut Memory), out: &mut Vec<Effect>) {
        let path = s.wallpaper.path.clone();
        let Some(m) = &mut self.memory else { return };
        f(m);
        let change = m.recall(&path, &s.colors);
        // these come from the memory: they are no choice to remember
        self.seen = Some((path, colours::with(&s.colors, &change)));
        if !change.is_empty() {
            out.push(Effect::Set("colors", change));
        }
        self.memory_turn += 1;
        out.push(Effect::In(400, Do::KeepMemory(self.memory_turn)));
    }
    fn look(&mut self, out: &mut Vec<Effect>) {
        if !self.listing {
            self.listing = true;
            out.push(Effect::List);
        }
    }

    fn pick(&mut self, d: picker::Do, s: &Config, now: &Zoned) -> Vec<Effect> {
        let mut out = vec![];
        if matches!(d, picker::Do::Toggle | picker::Do::Open) && self.picker.is_none() {
            let mut p = Picker::default();
            out.extend(p.listed(&self.list, s, now));
            // Show what is known, and see if there is more
            self.look(&mut out);
            out.push(Effect::In(30, Do::Picker(picker::Do::Shown)));
            self.picker = Some(p);
            return out;
        }
        let dice = self.dice(self.list.len());
        let Some(p) = &mut self.picker else { return out };
        for e in p.act(d, s, now, dice) {
            match e {
                picker::Out::Gone => self.picker = None,
                picker::Out::Chosen(path, origin) => out.extend(self.act(Do::Set(path, origin), s, now)),
                picker::Out::Layout(l) => out.push(Effect::Set("wallpaper", map("pickerLayout", json!(l)))),
                picker::Out::In(ms, d) => out.push(Effect::In(ms, Do::Picker(d))),
                picker::Out::LookAt(path, args) => out.push(Effect::LookAt(path, args)),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall(p: &str) -> Wall {
        Wall { path: p.into(), name: p.into(), ..Default::default() }
    }
    fn with(path: &str) -> Config {
        let mut s = Config::default();
        s.wallpaper.path = path.into();
        s
    }

    #[test]
    fn the_first_is_there_and_the_next_comes_in() {
        let (mut w, now) = (Walls::default(), Zoned::now());
        w.follow(&with("/a.png"), &now, false);
        assert!(w.change.is_none() && w.shown == Some("/a.png".into()));
        w.follow(&with("/b.png"), &now, false);
        let c = w.change.as_ref().unwrap();
        assert_eq!((c.from.as_deref(), c.to.as_path()), (Some("/a.png".as_ref()), "/b.png".as_ref()));
        assert_ne!(c.kind, "fade");
        let turn = c.turn;
        w.act(Do::Started(turn), &with("/b.png"), &now);
        w.act(Do::Settled(turn - 1), &with("/b.png"), &now);
        assert!(w.change.is_some(), "an old timer");
        w.act(Do::Settled(turn), &with("/b.png"), &now);
        assert!(w.change.is_none());
    }

    #[test]
    fn looking_fades_and_choosing_does_it_properly() {
        let (mut w, now, s) = (Walls::default(), Zoned::now(), with("/a.png"));
        w.follow(&s, &now, false);
        w.preview(Some("/b.png".into()));
        w.follow(&s, &now, false);
        assert_eq!(w.change.as_ref().unwrap().kind, "fade");
        let out = w.act(Do::Set("/b.png".into(), (0.2, 0.8)), &s, &now);
        let c = w.change.as_ref().unwrap();
        assert_eq!((c.from.as_deref(), c.origin), (Some("/a.png".as_ref()), (0.2, 0.8)));
        assert_ne!(c.kind, "fade");
        assert!(out.iter().any(|e| matches!(e, Effect::Set("wallpaper", m) if m["path"] == "/b.png")));
        let turn = c.turn;
        w.follow(&with("/b.png"), &now, false);
        assert_eq!(w.change.as_ref().unwrap().turn, turn, "the setting arriving changes nothing");
    }

    #[test]
    fn every_transition_has_its_turn() {
        let (mut w, s) = (Walls::default(), Config::default());
        let mut first: Vec<_> = (0..49).map(|_| w.pick_kind(&s)).collect();
        let next = w.pick_kind(&s);
        assert_ne!(next, first[48]);
        first.sort_unstable();
        first.dedup();
        assert_eq!(first.len(), 49);
        let shaders = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shaders/transitions");
        for k in PORTED {
            assert!(shaders.join(format!("{k}.frag")).is_file(), "{k}");
        }
        let mut own = Config::default();
        own.wallpaper.transition = "burn".into();
        assert_eq!(w.pick_kind(&own), "burn");
    }

    #[test]
    fn goes_through_the_list_in_order_or_not() {
        let (mut w, now) = (Walls::default(), Zoned::now());
        let mut s = with("/c.png");
        s.wallpaper.shuffle = false;
        assert!(matches!(w.act(Do::Next, &s, &now)[..], [Effect::List]), "first it has to know them");
        w.act(Do::List([wall("/a.png"), wall("/b.png"), wall("/c.png")].into()), &s, &now);
        assert_eq!(w.shown, Some("/a.png".into()), "and then it goes on");
        s.wallpaper.shuffle = true;
        for _ in 0..20 {
            w.act(Do::Random, &s, &now);
            assert_ne!(w.shown, Some("/c.png".into()));
        }
    }
}
