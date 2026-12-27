//! Which colours go with a wallpaper: what the engine is asked for, and what is remembered for each picture

use jiff::civil::Time;
use najm_core::config::{Colors, Config};
use serde_json::{Map, Value};

/// The settings that make up a set of colours
const KEYS: [&str; 13] =
    ["fromWallpaper", "mode", "variant", "contrast", "pick", "source", "strategy", "preset", "accent", "hue", "chroma", "tint", "depth"];

type Set = Map<String, Value>;

/// Those settings as they are now
pub fn snapshot(c: &Colors) -> Set {
    let all = serde_json::to_value(c).unwrap_or_default();
    KEYS.iter().map(|k| (k.to_string(), all[*k].clone())).collect()
}
fn defaults() -> Set {
    snapshot(&Config::default().colors)
}
/// 1 and 1.0 are the same
fn same(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(a), Some(b)) => (a - b).abs() < 1e-9,
        _ => a == b,
    }
}

/// The colours with these settings changed
pub fn with(c: &Colors, change: &Set) -> Colors {
    let mut all = serde_json::to_value(c).unwrap_or_default();
    if let Some(all) = all.as_object_mut() {
        all.extend(change.clone());
    }
    Config::from_value(&serde_json::json!({ "colors": all })).colors
}

/// `walls.json`: a set of colours for each wallpaper that has its own, and under "*" the one for all others
#[derive(Clone, Debug, Default)]
pub struct Memory {
    all: Map<String, Value>,
}
impl Memory {
    pub fn read(file: Option<Value>, path: &str, c: &Colors) -> Self {
        if let Some(Value::Object(all)) = file {
            return Self { all };
        }
        let mut all = Map::from_iter([("*".to_string(), Value::Object(defaults()))]);
        if !path.is_empty() {
            all.insert(path.into(), Value::Object(snapshot(c)));
        }
        Self { all }
    }
    pub fn json(&self) -> Value {
        Value::Object(self.all.clone())
    }
    /// The settings to change when this wallpaper comes
    pub fn recall(&self, path: &str, c: &Colors) -> Set {
        let set = |k: &str| self.all.get(k).and_then(Value::as_object).cloned();
        let want = set(path).unwrap_or_else(|| {
            let mut all = set("*").unwrap_or_else(defaults);
            // the third best colour of one picture says nothing about another
            all.insert("pick".into(), 0.into());
            all
        });
        let now = snapshot(c);
        want.into_iter().filter(|(k, v)| now.get(k).is_some_and(|n| !same(n, v))).collect()
    }
    /// Keep the colours that were just chosen for it. True if that is news.
    pub fn remember(&mut self, path: &str, c: &Colors) -> bool {
        let now = Value::Object(snapshot(c));
        let old = self.all.insert(path.into(), now.clone());
        old.as_ref() != Some(&now)
    }
    /// How many wallpapers have colours of their own
    pub fn count(&self) -> usize {
        self.all.keys().filter(|k| *k != "*").count()
    }
    pub fn has(&self, path: &str) -> bool {
        self.all.contains_key(path)
    }
    pub fn forget(&mut self, path: &str) {
        self.all.remove(path);
    }
    pub fn forget_all(&mut self) {
        self.all.retain(|k, _| k == "*");
    }
    /// What is there now is for every wallpaper without its own
    pub fn make_default(&mut self, c: &Colors) {
        self.all.insert("*".into(), Value::Object(snapshot(c)));
    }
    /// The colours differ between two states of the settings
    pub fn differ(a: &Colors, b: &Colors) -> bool {
        let (a, b) = (snapshot(a), snapshot(b));
        KEYS.iter().any(|k| !same(&a[*k], &b[*k]))
    }
}

/// "dark", "light" or "auto". "time" is one of the first two.
pub fn mode(c: &Colors, now: Time) -> String {
    if c.mode != "time" {
        return c.mode.clone();
    }
    let at = |s: &str| crate::services::screen::minutes(s).unwrap_or(0);
    let (from, to, now) = (at(&c.night_from), at(&c.night_to), now.hour() as i32 * 60 + now.minute() as i32);
    let night = if from < to { now >= from && now < to } else { from != to && (now >= from || now < to) };
    if night { "dark" } else { "light" }.into()
}

/// Everything the colours depend on, in one line. The scheme keeps it, so nothing is made twice.
pub fn request(c: &Colors, path: &str, mode: &str) -> String {
    let tune = [c.hue, c.chroma, c.tint, c.depth].map(|v| format!("{v:.2}")).join(",");
    if !c.preset.is_empty() {
        return ["preset", &c.preset, &c.accent, &tune].join("|");
    }
    let path = if c.from_wallpaper { path } else { "" };
    [path, mode, &c.variant, &c.contrast.to_string(), &c.pick.to_string(), &c.source, &c.strategy, &tune].join("|")
}

/// `najm scheme …` for it
pub fn command(c: &Colors, path: &str, mode: &str, out: &str) -> Vec<String> {
    let mut a: Vec<String> = vec!["scheme".into()];
    let mut say = |k: &str, v: &str| a.extend([k.to_string(), v.to_string()]);
    let (tag, picture) = (request(c, path, mode), c.from_wallpaper && !path.is_empty());
    for (k, v) in [("--tag", tag.as_str()), ("--out", out), ("--chroma", &c.chroma.to_string()), ("--tint", &c.tint.to_string()), ("--depth", &c.depth.to_string())] {
        say(k, v);
    }
    if !c.preset.is_empty() {
        say("--preset", &c.preset);
        if !c.accent.is_empty() {
            say("--accent", &c.accent);
        }
        return a;
    }
    let strategy = if c.strategy.is_empty() { "auto" } else { &c.strategy };
    for (k, v) in [("--strategy", strategy), ("--mode", mode), ("--variant", &c.variant), ("--contrast", &c.contrast.to_string()), ("--hue", &c.hue.to_string())] {
        say(k, v);
    }
    if !c.source.is_empty() {
        say("--source", &c.source);
    } else if c.pick > 0 {
        say("--pick", &c.pick.to_string());
    } else if !picture {
        say("--source", "#6750a4");
    }
    if picture {
        a.push(path.into());
    }
    a
}

/// The same for a look at what a wallpaper would give
pub fn look_command(c: &Colors, picture: &str, mode: &str) -> Vec<String> {
    let strategy = if c.strategy.is_empty() { "auto" } else { &c.strategy };
    let (hue, chroma, tint) = (c.hue.to_string(), c.chroma.to_string(), c.tint.to_string());
    let words = ["scheme", picture, "--mode", mode, "--variant", &c.variant, "--strategy", strategy, "--hue", &hue, "--chroma", &chroma, "--tint", &tint];
    words.map(String::from).to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn asks_like_the_other_shell_does() {
        // so that starting this one doesn't make the same colours again
        let c = Colors::default();
        assert_eq!(request(&c, "/w/a.png", "auto"), "/w/a.png|auto|tonal-spot|0|0||auto|0.00,1.00,1.00,0.00");
        let nord = Colors { preset: "nord".into(), accent: "blue".into(), ..c.clone() };
        assert_eq!(request(&nord, "/w/a.png", "auto"), "preset|nord|blue|0.00,1.00,1.00,0.00");
        assert!(!command(&nord, "/w/a.png", "auto", "/x").contains(&"/w/a.png".to_string()));
        let own = command(&Colors { from_wallpaper: false, ..c.clone() }, "/w/a.png", "dark", "/x");
        assert!(own.windows(2).any(|w| w == ["--source", "#6750a4"]) && !own.contains(&"/w/a.png".to_string()));
        assert_eq!(command(&c, "/w/a.png", "auto", "/x").last().unwrap(), "/w/a.png");
    }

    #[test]
    fn every_wallpaper_gets_its_colours_back() {
        let plain = Colors::default();
        let vivid = Colors { variant: "vibrant".into(), pick: 2, ..plain.clone() };
        let mut m = Memory::read(None, "/a.png", &plain);
        assert!(m.remember("/a.png", &vivid) && !m.remember("/a.png", &vivid));
        // to one without any: the defaults
        let back = m.recall("/b.png", &vivid);
        assert_eq!(Value::Object(back), json!({ "variant": "tonal-spot", "pick": 0 }));
        assert_eq!(Value::Object(m.recall("/a.png", &plain)), json!({ "variant": "vibrant", "pick": 2 }));
        assert!(m.recall("/a.png", &vivid).is_empty());
        // numbers as JavaScript wrote them
        let js = Memory::read(Some(json!({ "*": { "chroma": 1, "contrast": 0, "hue": 0 } })), "", &plain);
        assert!(js.recall("/c.png", &plain).is_empty());
    }

    #[test]
    fn dark_by_the_clock() {
        let c = Colors { mode: "time".into(), night_from: "19:00".into(), night_to: "07:00".into(), ..Colors::default() };
        let at = |h| mode(&c, Time::constant(h, 0, 0, 0));
        assert_eq!([at(18), at(19), at(3), at(7)], ["light", "dark", "dark", "light"]);
        assert_eq!(mode(&Colors::default(), Time::midnight()), "auto");
    }
}
