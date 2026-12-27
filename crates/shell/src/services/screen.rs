//! How bright and how warm the screens are: the laptop's backlight, a monitor's own setting (DDC), or hyprsunset for
//! everything else. Also hyprsunset's other job, the night light.

use super::News;
use crate::act::Act;
use najm_core::config::{Display as Settings, Night};
use std::collections::BTreeMap;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

fn run(program: &str, args: &[&str]) -> Option<String> {
    let o = Command::new(program).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

// ── Brightness ──────────────────────────────────────────────────────────

/// What can be dimmed, and how. Found once, and again when a monitor is plugged in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lamps {
    pub backlight: Option<String>,
    /// Output to I²C bus
    pub ddc: BTreeMap<String, u32>,
    pub levels: BTreeMap<String, f32>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Backlight,
    Ddc,
    Software,
}
impl Method {
    pub fn name(self) -> &'static str {
        match self {
            Self::Backlight => "Backlight",
            Self::Ddc => "Monitor (DDC/CI)",
            Self::Software => "Software dimming",
        }
    }
    /// Software can make a screen black, and then nobody finds the slider
    pub fn least(self) -> f32 {
        if self == Self::Software { 0.2 } else { 0.01 }
    }
}
/// A laptop's own screen
fn is_inside(output: &str) -> bool {
    ["eDP", "LVDS", "DSI"].iter().any(|p| output.starts_with(p))
}

impl Lamps {
    pub fn method(&self, s: &Settings, output: &str) -> Method {
        let backlight = self.backlight.is_some() && is_inside(output);
        let ddc = self.ddc.contains_key(output);
        match s.brightness_mode.as_str() {
            "gamma" => Method::Software,
            "backlight" if backlight => Method::Backlight,
            "ddc" if ddc => Method::Ddc,
            "backlight" | "ddc" => Method::Software,
            _ if backlight => Method::Backlight,
            _ if ddc => Method::Ddc,
            _ => Method::Software,
        }
    }
    pub fn level(&self, s: &Settings, output: &str) -> f32 {
        let saved = || s.brightness.get(output).and_then(|v| v.as_f64()).map(|v| v as f32);
        self.levels.get(output).copied().or_else(saved).unwrap_or(1.0)
    }
    /// How much hyprsunset has to dim: it does all screens alike, so the one in use decides
    pub fn gamma(&self, s: &Settings, outputs: &[String], focused: &str) -> f32 {
        let soft: Vec<&String> = outputs.iter().filter(|o| self.method(s, o) == Method::Software).collect();
        let one = soft.iter().find(|o| o.as_str() == focused).or(soft.first());
        one.map_or(1.0, |o| self.level(s, o))
    }
    /// Tell the hardware
    pub fn apply(&self, method: Method, output: &str, level: f32) {
        let percent = (level * 100.0).round().max(1.0) as u32;
        match method {
            Method::Backlight => order(Order::Backlight(self.backlight.clone().unwrap_or_default(), percent)),
            Method::Ddc => order(Order::Ddc(self.ddc.get(output).copied().unwrap_or(0), percent)),
            Method::Software => {}
        }
    }
}

fn find() -> Lamps {
    let mut l = Lamps::default();
    // name,class,current,percent,max
    let list = run("brightnessctl", &["-l", "-m", "-c", "backlight"]).unwrap_or_default();
    if let Some(f) = list.lines().map(|l| l.split(',').collect::<Vec<_>>()).find(|f| f.len() > 4 && f[1] == "backlight") {
        l.backlight = Some(f[0].into());
        let level = f[2].parse::<f32>().unwrap_or(1.0) / f[4].parse::<f32>().unwrap_or(1.0).max(1.0);
        l.levels.insert("eDP-1".into(), level);
    }
    let mut bus = None;
    for line in run("ddcutil", &["detect", "--brief"]).unwrap_or_default().lines().map(str::trim) {
        if line.starts_with("Display ") || line.starts_with("Invalid display") {
            bus = None;
        } else if let Some(n) = line.split_once("/dev/i2c-") {
            bus = n.1.parse::<u32>().ok();
        } else if let (Some(bus), Some((_, card))) = (bus, line.split_once("connector:"))
            && let Some((_, output)) = card.trim().split_once('-')
        {
            l.ddc.insert(output.into(), bus);
        }
    }
    for (output, bus) in &l.ddc {
        // VCP 10 C 70 100
        let answer = run("ddcutil", &["--bus", &bus.to_string(), "--terse", "getvcp", "10"]).unwrap_or_default();
        let n: Vec<f32> = answer.split_whitespace().skip(3).filter_map(|v| v.parse().ok()).collect();
        if let [now, max, ..] = n[..] {
            l.levels.insert(output.clone(), now / max.max(1.0));
        }
    }
    l
}
/// Looking for monitors that can be dimmed takes a second or more
pub fn search(news: News) {
    std::thread::spawn(move || news.send(Act::Lamps(Arc::new(find()))));
}

// ── The worker: slow things, one at a time, the newest value wins ───────

#[derive(Clone, Debug, PartialEq)]
enum Order {
    Backlight(String, u32),
    Ddc(u32, u32),
    /// Kelvin and percent; `None` for "leave the screen alone"
    Sunset(Option<(u32, u32)>),
}
static ORDERS: Mutex<Vec<Order>> = Mutex::new(vec![]);
static MORE: Condvar = Condvar::new();

fn order(o: Order) {
    if let Ok(mut all) = ORDERS.lock() {
        all.retain(|x| std::mem::discriminant(x) != std::mem::discriminant(&o));
        all.push(o);
        MORE.notify_one();
    }
}

/// What hyprsunset should do now
pub fn colour(temperature: u32, gamma: f32) {
    let plain = temperature >= 6450 && gamma >= 0.995;
    order(Order::Sunset((!plain).then_some((temperature, (gamma.max(0.2) * 100.0).round() as u32))));
}

pub fn watch(news: News) {
    search(news);
    let mut sunset: Option<Child> = None;
    loop {
        let Ok(mut all) = ORDERS.lock() else { return };
        while all.is_empty() {
            let Ok(next) = MORE.wait(all) else { return };
            all = next;
        }
        let next = all.remove(0);
        drop(all);
        match next {
            Order::Backlight(device, percent) => drop(run("brightnessctl", &["-q", "-d", &device, "set", &format!("{percent}%")])),
            Order::Ddc(bus, percent) => {
                let args = ["--bus", &bus.to_string(), "--noverify", "--sleep-multiplier", "0.4", "setvcp", "10", &percent.to_string()];
                run("ddcutil", &args);
            }
            Order::Sunset(None) => {
                if let Some(mut c) = sunset.take() {
                    let _ = c.kill();
                    let _ = c.wait();
                }
            }
            Order::Sunset(Some((kelvin, gamma))) => {
                if sunset.as_mut().is_none_or(|c| !matches!(c.try_wait(), Ok(None))) {
                    let start = Command::new("hyprsunset").arg("-i").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
                    sunset = start.ok();
                    std::thread::sleep(Duration::from_millis(350));
                }
                if kelvin >= 6450 { run("hyprctl", &["hyprsunset", "identity"]) } else { run("hyprctl", &["hyprsunset", "temperature", &kelvin.to_string()]) };
                run("hyprctl", &["hyprsunset", "gamma", &gamma.to_string()]);
            }
        }
    }
}

// ── The night light ─────────────────────────────────────────────────────

/// Minutes since midnight in "HH:MM"
pub fn minutes(s: &str) -> Option<i32> {
    let (h, m) = s.split_once(':')?;
    Some(h.trim().parse::<i32>().ok()? * 60 + m.get(..2)?.parse::<i32>().ok()?)
}

/// The night light at one moment
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Warmth {
    /// 0 is off, 1 is as warm as set; in between it is fading
    pub amount: f32,
    pub kelvin: u32,
    /// It is night by the clock (or the sun)
    pub night: bool,
    pub from: i32,
    pub to: i32,
}

/// `force` is somebody saying otherwise until the next change; `sun` is today's sunset and sunrise, if known
pub fn warmth(s: &Night, allowed: bool, force: Option<bool>, sun: Option<(i32, i32)>, now: i32) -> Warmth {
    let own = (minutes(&s.from).unwrap_or(-1), minutes(&s.to).unwrap_or(-1));
    let (from, to) = if s.schedule == "sun" { sun.unwrap_or(own) } else { own };
    let scheduled = if s.schedule == "always" {
        1.0
    } else {
        let inside = if from < to { now >= from && now < to } else { now >= from || now < to };
        if from < 0 || to < 0 || from == to || !inside {
            0.0
        } else {
            let fade = s.fade.max(1) as f32;
            let (since, left) = ((now - from).rem_euclid(1440), (to - now).rem_euclid(1440));
            (((since + 1) as f32 / fade).min(left as f32 / fade)).min(1.0)
        }
    };
    let amount = match force {
        _ if !s.enabled || !allowed => 0.0,
        Some(on) => if on { 1.0 } else { 0.0 },
        None => scheduled,
    };
    let kelvin = (6500.0 - (6500.0 - s.temperature as f32) * amount).round() as u32;
    Warmth { amount, kelvin, night: scheduled > 0.0, from, to }
}
impl Warmth {
    pub fn label(&self, s: &Night, force: Option<bool>) -> String {
        let at = |m: i32| format!("{:02}:{:02}", m.rem_euclid(1440) / 60, m.rem_euclid(60));
        match force {
            _ if !s.enabled => "Off".into(),
            Some(false) if s.schedule == "always" => "Off for now".into(),
            _ if s.schedule == "always" => "On".into(),
            Some(false) => format!("Off until {}", at(self.from)),
            Some(true) => format!("On until {}", at(self.to)),
            None if self.amount > 0.0 => format!("On until {}", at(self.to)),
            None => format!("From {}", at(self.from)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_night_fades_in_and_out() {
        let s = Night { enabled: true, schedule: "custom".into(), from: "20:00".into(), to: "07:00".into(), fade: 30, temperature: 4000 };
        let at = |t: &str, force| warmth(&s, true, force, None, minutes(t).unwrap());
        assert_eq!((at("19:59", None).amount, at("23:00", None).amount, at("07:00", None).amount), (0.0, 1.0, 0.0));
        assert!((at("20:14", None).amount - 0.5).abs() < 0.01 && (at("06:45", None).amount - 0.5).abs() < 0.01);
        assert_eq!((at("23:00", None).kelvin, at("12:00", None).kelvin), (4000, 6500));
        assert_eq!((at("23:00", Some(false)).amount, at("12:00", Some(true)).amount), (0.0, 1.0));
        assert_eq!(at("12:00", None).label(&s, None), "From 20:00");
        assert_eq!(at("23:00", Some(false)).label(&s, Some(false)), "Off until 20:00");
        assert_eq!(warmth(&s, false, None, None, 0).amount, 0.0);
        let sun = Night { schedule: "sun".into(), ..s };
        assert_eq!(warmth(&sun, true, None, Some((1022, 409)), 1100).amount, 1.0);
    }

    #[test]
    fn dims_the_way_each_screen_can() {
        let l = Lamps { backlight: Some("intel".into()), ddc: BTreeMap::from([("DP-1".into(), 4)]), levels: BTreeMap::new() };
        let mut s = Settings::default();
        assert_eq!(["eDP-1", "DP-1", "HDMI-A-1"].map(|o| l.method(&s, o)), [Method::Backlight, Method::Ddc, Method::Software]);
        s.brightness_mode = "gamma".into();
        s.brightness.insert("DP-1".into(), 0.5.into());
        assert_eq!(l.method(&s, "DP-1"), Method::Software);
        assert_eq!(l.gamma(&s, &["DP-1".into(), "HDMI-A-1".into()], "DP-1"), 0.5);
    }
}
