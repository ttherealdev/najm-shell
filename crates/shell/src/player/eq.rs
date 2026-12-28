use najm_core::config::Eq as Settings;
use serde_json::{Map, Value, json};
use std::time::Instant;

pub const BANDS: usize = 10;
pub const FREQS: [f32; BANDS] = [31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0];
pub const NAMES: [&str; BANDS] = ["31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k"];
pub const RANGE: f32 = 12.0;
pub type Curve = [f32; BANDS];

pub const PRESETS: [(&str, &str, Curve); 9] = [
    ("flat", "Flat", [0.0; BANDS]),
    ("bass", "Bass", [6.0, 5.0, 4.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ("vocal", "Vocal", [-2.0, -2.0, -1.0, 1.0, 3.0, 4.0, 3.0, 1.0, 0.0, -1.0]),
    ("treble", "Treble", [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 4.0, 5.0, 6.0]),
    ("pop", "Pop", [-1.0, 1.0, 3.0, 4.0, 2.0, 0.0, -1.0, -1.0, 1.0, 2.0]),
    ("rock", "Rock", [4.0, 3.0, 1.0, -1.0, -2.0, -1.0, 1.0, 3.0, 4.0, 4.0]),
    ("jazz", "Jazz", [3.0, 2.0, 1.0, 2.0, -1.0, -1.0, 0.0, 1.0, 2.0, 3.0]),
    ("classical", "Classical", [4.0, 3.0, 2.0, 1.0, -1.0, -1.0, 0.0, 2.0, 3.0, 4.0]),
    ("electronic", "Electronic", [5.0, 4.0, 1.0, 0.0, -2.0, 1.0, 0.0, 1.0, 4.0, 5.0]),
];

#[derive(Clone, Debug)]
pub enum Do {
    Toggle,
    Use(String),
    Band(usize, f32),
    Nudge(usize, f32),
    LetGo,
    Naming(Option<String>),
    Keep,
    Remove(String),
}
pub enum Effect {
    Set(Map<String, Value>),
    Thock,
}

#[derive(Default)]
pub struct Equalizer {
    // NOTE: Under the hand: heard at once, kept when it is let go.
    held: Option<(Curve, usize)>,
    pub naming: Option<String>,
    arming: Option<String>,
    ticked: Option<Instant>,
}

fn read(all: &[f32]) -> Curve {
    std::array::from_fn(|i| all.get(i).copied().filter(|v| v.is_finite()).unwrap_or(0.0).clamp(-RANGE, RANGE))
}
pub fn own(s: &Settings) -> Vec<(String, Curve)> {
    let one = |v: &Value| {
        let gains: Vec<f32> = v["gains"].as_array()?.iter().map(|g| g.as_f64().unwrap_or(0.0) as f32).collect();
        Some((v["name"].as_str()?.to_string(), read(&gains)))
    };
    s.saved.iter().filter_map(one).collect()
}
fn curve(key: &str, s: &Settings) -> Curve {
    if key == "custom" {
        return read(&s.custom);
    }
    if let Some(name) = key.strip_prefix("user:") {
        return own(s).into_iter().find(|p| p.0 == name).map_or([0.0; BANDS], |p| p.1);
    }
    PRESETS.iter().find(|p| p.0 == key).map_or([0.0; BANDS], |p| p.2)
}

impl Equalizer {
    pub fn now(&self, s: &Settings) -> Curve {
        self.held.map_or_else(|| curve(&s.preset, s), |h| h.0)
    }
    pub fn holds(&self) -> Option<usize> {
        self.held.map(|h| h.1)
    }
    pub fn arming(&self, name: &str) -> bool {
        self.arming.as_deref() == Some(name)
    }
    fn tick(&mut self, s: &Settings, always: bool, out: &mut Vec<Effect>) {
        // NOTE: One for each step, but not a buzz when it is dragged fast.
        let soon = self.ticked.is_some_and(|t| t.elapsed().as_millis() < 55);
        if s.sound && (always || !soon) {
            self.ticked = Some(Instant::now());
            out.push(Effect::Thock);
        }
    }
    fn change(&mut self, band: usize, db: f32, s: &Settings, out: &mut Vec<Effect>) {
        let mut g = self.now(s);
        let Some(v) = g.get_mut(band) else { return };
        let to = (db.clamp(-RANGE, RANGE) * 2.0).round() / 2.0;
        let moved = *v != to;
        *v = to;
        self.held = Some((g, band));
        if moved {
            self.tick(s, false, out);
        }
    }

    pub fn act(&mut self, d: Do, s: &Settings) -> Vec<Effect> {
        let mut out = vec![];
        let mut set = |all: Value| out.push(Effect::Set(all.as_object().cloned().unwrap_or_default()));
        if !matches!(d, Do::Remove(_)) {
            self.arming = None;
        }
        match d {
            Do::Toggle => {
                set(json!({ "enabled": !s.enabled }));
                self.tick(s, true, &mut out);
            }
            // NOTE: Whoever chooses one wants to hear it.
            Do::Use(key) => {
                (self.held, self.naming) = (None, None);
                set(json!({ "preset": key, "enabled": true }));
                self.tick(s, true, &mut out);
            }
            Do::Band(i, db) => self.change(i, db, s, &mut out),
            Do::Nudge(i, by) => {
                self.change(i, self.now(s).get(i).copied().unwrap_or(0.0) + by, s, &mut out);
                out.extend(self.act(Do::LetGo, s));
            }
            Do::LetGo => {
                if let Some((g, _)) = self.held.take().filter(|h| h.0 != curve(&s.preset, s)) {
                    set(json!({ "preset": "custom", "custom": g, "enabled": true }));
                }
            }
            Do::Naming(n) => self.naming = n,
            Do::Keep => {
                let Some(name) = self.naming.take().map(|n| n.trim().chars().take(24).collect::<String>()).filter(|n| !n.is_empty()) else { return out };
                let new = json!({ "name": name, "gains": self.now(s) });
                let mut all = s.saved.clone();
                match all.iter_mut().find(|p| p["name"] == name.as_str()) {
                    Some(p) => *p = new,
                    None => all.push(new),
                }
                set(json!({ "saved": all, "preset": format!("user:{name}") }));
                self.tick(s, true, &mut out);
            }
            Do::Remove(name) if self.arming(&name) => {
                self.arming = None;
                let g = self.now(s);
                let left: Vec<&Value> = s.saved.iter().filter(|p| p["name"] != name.as_str()).collect();
                let mut all = json!({ "saved": left });
                // NOTE: What you hear stays what you hear.
                if s.preset == format!("user:{name}") {
                    (all["preset"], all["custom"]) = ("custom".into(), json!(g));
                }
                set(all);
            }
            Do::Remove(name) => self.arming = Some(name),
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn does(e: &mut Equalizer, s: &mut Settings, d: Do) -> usize {
        let mut thocks = 0;
        for x in e.act(d, s) {
            match x {
                Effect::Thock => thocks += 1,
                Effect::Set(all) => {
                    let mut now = serde_json::to_value(&*s).unwrap();
                    now.as_object_mut().unwrap().extend(all);
                    *s = serde_json::from_value(now).unwrap();
                }
            }
        }
        thocks
    }

    #[test]
    fn a_band_is_heard_while_held_and_kept_when_let_go() {
        let (mut e, mut s) = (Equalizer::default(), Settings::default());
        assert_eq!(does(&mut e, &mut s, Do::Band(2, 3.3)), 1);
        assert_eq!((e.now(&s)[2], s.preset.as_str(), e.holds()), (3.5, "flat", Some(2)));
        assert_eq!(does(&mut e, &mut s, Do::Band(2, 3.6)), 0, "the same step makes no sound");
        does(&mut e, &mut s, Do::LetGo);
        assert_eq!((e.now(&s)[2], s.preset.as_str(), s.enabled), (3.5, "custom", true));
        does(&mut e, &mut s, Do::Nudge(2, 40.0));
        assert_eq!(e.now(&s)[2], RANGE);
        s.sound = false;
        assert_eq!(does(&mut e, &mut s, Do::Use("bass".into())), 0);
        assert_eq!(e.now(&s)[0], 6.0);
    }

    #[test]
    fn a_touch_that_changes_nothing_keeps_the_preset() {
        let (mut e, mut s) = (Equalizer::default(), Settings::default());
        does(&mut e, &mut s, Do::Use("rock".into()));
        does(&mut e, &mut s, Do::Band(0, 4.1));
        does(&mut e, &mut s, Do::LetGo);
        assert_eq!(s.preset, "rock");
    }

    #[test]
    fn keeps_and_forgets_your_own() {
        let (mut e, mut s) = (Equalizer::default(), Settings::default());
        does(&mut e, &mut s, Do::Band(5, -4.0));
        does(&mut e, &mut s, Do::LetGo);
        does(&mut e, &mut s, Do::Naming(Some("  Night ".into())));
        does(&mut e, &mut s, Do::Keep);
        assert_eq!((s.preset.as_str(), own(&s).len(), e.now(&s)[5]), ("user:Night", 1, -4.0));
        does(&mut e, &mut s, Do::Remove("Night".into()));
        assert_eq!(own(&s).len(), 1, "it asks first");
        does(&mut e, &mut s, Do::Remove("Night".into()));
        assert_eq!((own(&s).len(), s.preset.as_str(), e.now(&s)[5]), (0, "custom", -4.0));
    }
}
