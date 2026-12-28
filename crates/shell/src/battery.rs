use crate::services::links::{Links, Paired};
use najm_core::config::Battery as Settings;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
enum Level {
    Fine,
    Low,
    Empty,
}

#[derive(Debug, PartialEq)]
pub enum Effect {
    Say { title: String, text: String, urgent: bool, icon: &'static str },
    Profile(String),
}

#[derive(Default)]
pub struct Watch {
    said: HashMap<String, Level>,
    before: Option<String>,
}

fn time(minutes: u32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("About {m} minutes left"),
        (h, 0) => format!("About {h} h left"),
        (h, m) => format!("About {h} h {m} min left"),
    }
}

impl Watch {
    // NOTE: Each level is said once. A few percent up are needed before it is said again, or a battery that
    // wavers around the line would nag all the time.
    fn fell(&mut self, key: &str, percent: u32, charging: bool, s: &Settings) -> Option<Level> {
        let was = self.said.get(key).copied().unwrap_or(Level::Fine);
        let now = match percent {
            _ if charging => Level::Fine,
            p if p <= s.empty => Level::Empty,
            p if p <= s.low => Level::Low,
            p if p <= s.low + 3 && was > Level::Fine => was,
            _ => Level::Fine,
        };
        let now = if !charging && now == Level::Low && was == Level::Empty && percent <= s.empty + 3 { was } else { now };
        self.said.insert(key.into(), now);
        (now > was).then_some(now)
    }

    pub fn look(&mut self, l: &Links, s: &Settings) -> Vec<Effect> {
        let mut out = vec![];
        if let Some(b) = l.battery {
            let fell = self.fell("", b.percent, b.charging, s).filter(|_| s.warn);
            if let Some(level) = fell {
                let empty = level == Level::Empty;
                let saves = s.saver && l.profiles.iter().any(|p| p == "power-saver") && l.profile != "power-saver" && self.before.is_none();
                if saves {
                    self.before = Some(l.profile.clone());
                    out.push(Effect::Profile("power-saver".into()));
                }
                let left = b.left.filter(|m| *m > 0).map(time);
                let help = if empty { "Plug it in now, or save your work" } else if saves { "Power saver is on until you plug it in" } else { "Plug it in soon" };
                out.push(Effect::Say {
                    title: format!("Battery {}: {}%", if empty { "almost empty" } else { "low" }, b.percent),
                    text: left.into_iter().chain([help.to_string()]).collect::<Vec<_>>().join(" · "),
                    urgent: empty,
                    icon: if empty { "battery-empty" } else { "battery-low" },
                });
            }
            if b.charging
                && let Some(was) = self.before.take()
                && l.profile == "power-saver"
            {
                out.push(Effect::Profile(was));
            }
        }
        for d in l.bluetooth.devices.iter().filter(|d| d.connected) {
            let Some(percent) = d.battery.map(u32::from) else { continue };
            if self.fell(&d.path, percent, false, s).is_some() && s.devices {
                out.push(Effect::Say { title: format!("{}: {percent}%", d.name), text: "Its battery is low: charge it soon".into(), urgent: false, icon: sign(d) });
            }
        }
        self.said.retain(|k, _| k.is_empty() || l.bluetooth.devices.iter().any(|d| d.path == *k));
        out
    }
}

fn sign(d: &Paired) -> &'static str {
    match d.icon {
        "headphones" => "audio-headphones",
        "keyboard" => "input-keyboard",
        "mouse" => "input-mouse",
        "sports_esports" => "input-gaming",
        "smartphone" => "phone",
        _ => "battery-low",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::links::Battery;

    fn at(percent: u32, charging: bool) -> Links {
        let profiles = ["power-saver", "balanced"].map(String::from).to_vec();
        Links { battery: Some(Battery { percent, charging, left: Some(75) }), profiles, profile: "balanced".into(), ..Links::default() }
    }
    fn titles(all: &[Effect]) -> Vec<&str> {
        all.iter().filter_map(|e| if let Effect::Say { title, .. } = e { Some(title.as_str()) } else { None }).collect()
    }

    #[test]
    fn says_it_once_for_each_level() {
        let (mut w, s) = (Watch::default(), Settings { saver: false, ..Settings::default() });
        assert!(w.look(&at(50, false), &s).is_empty());
        let low = w.look(&at(20, false), &s);
        assert_eq!(titles(&low), ["Battery low: 20%"]);
        assert!(matches!(&low[0], Effect::Say { text, urgent: false, .. } if text == "About 1 h 15 min left · Plug it in soon"));
        assert!([19, 21, 20, 15, 11].iter().all(|p| w.look(&at(*p, false), &s).is_empty()), "it wavers");
        assert_eq!(titles(&w.look(&at(10, false), &s)), ["Battery almost empty: 10%"]);
        assert!(w.look(&at(12, false), &s).is_empty() && w.look(&at(10, false), &s).is_empty());
        assert!(w.look(&at(11, true), &s).is_empty());
        assert_eq!(titles(&w.look(&at(9, false), &s)), ["Battery almost empty: 9%"], "unplugged again");
    }

    #[test]
    fn saves_power_and_gives_it_back() {
        let (mut w, s) = (Watch::default(), Settings::default());
        assert_eq!(w.look(&at(18, false), &s)[0], Effect::Profile("power-saver".into()));
        let mut now = at(17, false);
        now.profile = "power-saver".into();
        assert!(w.look(&now, &s).is_empty());
        now.battery.as_mut().unwrap().charging = true;
        assert_eq!(w.look(&now, &s), [Effect::Profile("balanced".into())]);
        assert!(w.look(&now, &s).is_empty());
    }

    #[test]
    fn headphones_too() {
        let (mut w, s) = (Watch::default(), Settings::default());
        let mut l = Links::default();
        l.bluetooth.devices = vec![Paired { path: "/a".into(), name: "Buds".into(), icon: "headphones", connected: true, battery: Some(15), ..Paired::default() }];
        assert_eq!(titles(&w.look(&l, &s)), ["Buds: 15%"]);
        assert!(w.look(&l, &s).is_empty());
        let quiet = Settings { devices: false, ..s };
        assert!(Watch::default().look(&l, &quiet).is_empty());
    }
}
