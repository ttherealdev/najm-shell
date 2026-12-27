//! What the launcher finds for what is typed. No state and no side effects: words in, a list out.

use super::calc;
use crate::act::Act;
use crate::clip;
use crate::emoji;
use crate::notifs;
use crate::player;
use crate::services::{apps::App, emoji::Emojis, media, search::Found, walls::Preset};
use crate::wallpaper;
use najm_core::config::Config;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;

/// What is shown in front of a result
#[derive(Clone, Debug, PartialEq)]
pub enum Face {
    /// An app's own icon, by name
    App(String),
    Icon(&'static str),
    Emoji(String),
}
#[derive(Clone)]
pub enum Run {
    App(Arc<App>),
    Act(Act),
    Terminal,
    /// Type this instead
    Query(&'static str),
    Copy(String),
    /// The sign, and how it looks with the chosen skin
    Emoji(String, String),
    File(PathBuf),
}
#[derive(Clone)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub face: Face,
    /// It asks once more
    pub confirm: bool,
    /// The launcher stays open after it
    pub keep: bool,
    pub run: Run,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Apps,
    Commands,
    Maths,
    Emoji,
    Files,
    Walls,
    Schemes,
    /// The clipboard has a drawer of its own
    Clips,
}
impl Mode {
    pub fn of(query: &str, s: &Config) -> Self {
        if query.starts_with('>') {
            match command(query).0.as_str() {
                "wall" | "walls" | "wallpaper" | "wallpapers" => Self::Walls,
                "clip" | "clipboard" | "paste" => Self::Clips,
                "scheme" | "schemes" | "theme" | "color" | "colors" | "colour" | "colours" => Self::Schemes,
                _ => Self::Commands,
            }
        } else if s.launcher.calc && calc::asked(query).is_some() {
            Self::Maths
        } else if s.launcher.emoji && s.plugins.emoji && query.starts_with(':') && query.len() > 1 {
            Self::Emoji
        } else if s.launcher.files && query.starts_with('/') {
            Self::Files
        } else {
            Self::Apps
        }
    }
    /// A list of rows, not a grid of tiles
    pub fn rows(self) -> bool {
        self != Self::Apps
    }
}

pub struct Category {
    pub name: &'static str,
    pub icon: &'static str,
    /// The desktop files' names for it; none means all
    has: &'static [&'static str],
}
const fn category(name: &'static str, icon: &'static str, has: &'static [&'static str]) -> Category {
    Category { name, icon, has }
}
pub const CATEGORIES: [Category; 9] = [
    category("All", "apps", &[]),
    category("Internet", "language", &["Network", "WebBrowser", "Email", "Chat"]),
    category("Develop", "code", &["Development", "IDE", "TextEditor"]),
    category("Games", "sports_esports", &["Game"]),
    category("Media", "play_circle", &["AudioVideo", "Audio", "Video", "Player"]),
    category("Graphics", "palette", &["Graphics", "Photography"]),
    category("Office", "description", &["Office", "Education"]),
    category("System", "memory", &["System", "Settings", "Monitor", "TerminalEmulator"]),
    category("Utilities", "handyman", &["Utility", "Archiving", "FileManager"]),
];

/// ">wall moon" is "wall" and "moon"
pub fn command(query: &str) -> (String, &str) {
    let q = query.strip_prefix('>').unwrap_or(query).trim_start();
    let (word, rest) = q.split_once(char::is_whitespace).unwrap_or((q, ""));
    (word.to_lowercase(), rest.trim())
}
/// The words that are looked for
pub fn search(query: &str) -> String {
    query.strip_prefix('>').unwrap_or(query).trim().to_lowercase()
}

/// How well a text fits: its start is best, then the start of a word, then anywhere, then just the letters in order
fn score(q: &str, text: &str) -> u32 {
    let t = text.to_lowercase();
    if t.is_empty() || q.is_empty() {
        0
    } else if t.starts_with(q) {
        4
    } else if t.split([' ', '\t', '-', '_', '.']).any(|w| w.starts_with(q)) {
        3
    } else if t.contains(q) {
        2
    } else {
        let mut left = q.chars().peekable();
        for c in t.chars() {
            left.next_if_eq(&c);
        }
        left.peek().is_none() as u32
    }
}
/// Best first; equals keep their order
pub fn rank<T>(q: &str, all: impl Iterator<Item = T>, fields: impl Fn(&T, &mut dyn FnMut(&str))) -> Vec<T> {
    if q.is_empty() {
        return all.collect();
    }
    let mut hits: Vec<(u32, T)> = all
        .filter_map(|t| {
            let mut best = 0;
            fields(&t, &mut |f| best = best.max(score(q, f)));
            (best > 0).then_some((best, t))
        })
        .collect();
    hits.sort_by_key(|h| std::cmp::Reverse(h.0));
    hits.into_iter().map(|h| h.1).collect()
}

pub fn apps(q: &str, all: &[Arc<App>], recent: &[String], category: usize) -> Vec<Item> {
    let has = CATEGORIES[category.min(CATEGORIES.len() - 1)].has;
    let pool = || all.iter().filter(|a| has.is_empty() || a.categories.iter().any(|c| has.contains(&c.as_str())));
    let found: Vec<&Arc<App>> = if q.is_empty() {
        // What is used comes first
        let known = |a: &Arc<App>| recent.iter().position(|r| *r == a.id);
        let mut first: Vec<_> = pool().filter_map(|a| Some((known(a)?, a))).collect();
        first.sort_by_key(|f| f.0);
        first.into_iter().map(|f| f.1).chain(pool().filter(|a| known(a).is_none())).collect()
    } else {
        rank(q, pool(), |a, look| {
            look(&a.name);
            look(&a.generic);
            a.keywords.iter().for_each(|k| look(k));
        })
    };
    found.into_iter().map(from_app).collect()
}
fn from_app(a: &Arc<App>) -> Item {
    Item {
        id: a.id.clone(),
        name: a.name.clone(),
        subtitle: if a.generic.is_empty() { a.comment.clone() } else { a.generic.clone() },
        face: Face::App(if a.icon.is_empty() { "application-x-executable".into() } else { a.icon.clone() }),
        confirm: false,
        keep: false,
        run: Run::App(a.clone()),
    }
}

/// What can be done from here
pub fn commands(q: &str, s: &Config, night: &str, extra: &[Item]) -> Vec<Item> {
    let item = |id: &str, name: &str, subtitle: &str, icon, run| Item {
        id: id.into(),
        name: name.into(),
        subtitle: subtitle.into(),
        face: Face::Icon(icon),
        confirm: matches!(id, "logout" | "reboot" | "poweroff"),
        keep: matches!(id, "night" | "wallpaper" | "scheme"),
        run,
    };
    let page = |p| Run::Act(Act::OpenPage(p));
    let mut all = vec![
        item("settings", "Settings", "Everything about the shell", "tune", Run::Act(Act::Open("settings"))),
        item("settings-frame", "Frame & bar", "Style, frame, melt", "crop_free", page("frame")),
        item("settings-motion", "Motion & jelly", "Speed, how much panels wobble", "animation", page("motion")),
        item("player", "Player", "Show or hide the music card", "music_note", Run::Act(Act::Player(player::Do::Toggle))),
        item("lyrics", "Lyrics", "The player, on the words", "lyrics", Run::Act(Act::Player(player::Do::Pin))),
        item("playpause", "Play / pause", "The current player", "play_pause", Run::Act(Act::Play(media::Do::Toggle))),
        item("next", "Next track", "", "skip_next", Run::Act(Act::Play(media::Do::Next))),
        item("previous", "Previous track", "", "skip_previous", Run::Act(Act::Play(media::Do::Previous))),
        item("switch", "Switch player", "Spotify, YouTube, … in turn", "swap_horiz", Run::Act(Act::Player(player::Do::NextPlayer))),
        item("wallpaper", "Wallpaper", "Browse them right here (>wall animated, >wall image)", "wallpaper", Run::Query(">wallpaper ")),
        item("scheme", "Colour scheme", "Wallpaper colours, Catppuccin, Gruvbox, Nord… (>scheme)", "palette", Run::Query(">scheme ")),
        item("wall-random", "Random wallpaper", "Surprise me", "shuffle", Run::Act(Act::Wall(wallpaper::Do::Random))),
        item("settings-wallpaper", "Wallpaper & colours", "Folders, pause on battery, scheme, variant", "palette", page("wallpaper")),
        item("monitor", "System monitor", "CPU, memory, GPU, network, processes", "monitor_heart", Run::Act(Act::Open("monitor"))),
    ];
    if s.plugins.emoji {
        all.push(item("emoji", "Emoji", "Every emoji, with skin tones (Super + .)", "mood", Run::Act(Act::Emoji(emoji::Do::Open(emoji::Tab::Emoji)))));
        all.push(item("gifs", "GIFs", "Search GIFs and copy one (Super + Shift + .)", "gif_box", Run::Act(Act::Emoji(emoji::Do::Open(emoji::Tab::Gifs)))));
    }
    if s.plugins.night {
        all.push(item("night", "Night light", night, "nightlight", Run::Act(Act::ToggleNight)));
    }
    all.extend([
        item("clipboard", "Clipboard", "Everything you copied, text and pictures (>clip)", "content_paste", Run::Act(Act::Clip(clip::Do::Open))),
        item("display", "Display", "Brightness, resolution, refresh rate, scale", "desktop_windows", page("screens")),
        item("notifications", "Notifications", "The notification centre", "notifications", Run::Act(Act::Notif(notifs::Do::Toggle))),
        item("dnd", "Do not disturb", "No pop-ups (critical ones still come)", "do_not_disturb_on", Run::Act(Act::ToggleQuiet)),
        item("terminal", "Terminal", "Open a terminal", "terminal", Run::Terminal),
        item("shot", "Screenshot", "Pick a region, copied to the clipboard", "screenshot_region", Run::Act(Act::Capture(crate::capture::Do::Open(Some("region"), false)))),
        item("record", "Record", "Film a region, a window or the screen", "screen_record", Run::Act(Act::Capture(crate::capture::Do::Open(None, true)))),
        item("lock", "Lock", "", "lock", Run::Act(Act::Power("lock"))),
        item("sleep", "Sleep", "", "bedtime", Run::Act(Act::Power("sleep"))),
        item("logout", "Log out", "", "logout", Run::Act(Act::Power("logout"))),
        item("reboot", "Restart", "", "restart_alt", Run::Act(Act::Power("reboot"))),
        item("poweroff", "Shut down", "", "power_settings_new", Run::Act(Act::Power("off"))),
    ]);
    all.extend(extra.iter().cloned());
    rank(q, all.into_iter(), |c, look| {
        look(&c.name);
        look(&c.subtitle);
    })
}

/// Where the colours come from: the wallpaper, or a ready-made scheme and one of its accents
pub fn schemes(query: &str, s: &Config, presets: &[Preset]) -> Vec<Item> {
    let (c, words) = (&s.colors, command(query).1.to_lowercase());
    let set = |pairs: &[(&str, &str)]| {
        let all = pairs.iter().map(|(k, v)| (k.to_string(), Value::from(*v))).collect();
        Run::Act(Act::Set("colors", Arc::new(all)))
    };
    let item = |id: String, name: String, about: String, used: bool, icon, run| Item {
        id,
        name,
        subtitle: if used { format!("{about}  ·  in use") } else { about },
        face: Face::Icon(icon),
        confirm: false,
        keep: true,
        run,
    };
    let strategies = [
        ("auto", "From the wallpaper", "Neutral base on black & white pictures, its colour as accent"),
        ("vivid", "Wallpaper · vivid", "The most colourful part of the picture everywhere"),
        ("dominant", "Wallpaper · dominant", "What covers the most of the picture"),
    ];
    // What is shown, and what it is found by
    let mut all: Vec<(Item, String)> = vec![];
    for (k, name, about) in strategies {
        let used = c.preset.is_empty() && c.strategy == k;
        let run = set(&[("preset", ""), ("accent", ""), ("strategy", k)]);
        all.push((item(format!("strategy-{k}"), name.into(), about.into(), used, "wallpaper", run), name.into()));
    }
    for p in presets {
        let about = format!("{} · {} accents", if p.dark { "Dark" } else { "Light" }, p.accents.len());
        let run = set(&[("preset", &p.key), ("accent", "")]);
        all.push((item(format!("preset-{}", p.key), p.name.clone(), about, c.preset == p.key, "palette", run), format!("{} {}", p.name, p.key)));
        // Its accents only when somebody looks for something: there are many
        for a in p.accents.iter().filter(|_| !words.is_empty()) {
            let used = c.preset == p.key && c.accent == a.name;
            let run = set(&[("preset", &p.key), ("accent", &a.name)]);
            let name = format!("{} · {}", p.name, a.name);
            all.push((item(format!("preset-{}-{}", p.key, a.name), name, a.color.clone(), used, "circle", run), format!("{} {} {}", p.name, p.key, a.name)));
        }
    }
    // every word has to fit
    let sum = |text: &str| words.split_whitespace().map(|w| Some(score(w, text)).filter(|s| *s > 0)).sum::<Option<u32>>();
    let mut hits: Vec<(u32, Item)> = all.into_iter().filter_map(|(i, text)| Some((sum(&text)?, i))).collect();
    hits.sort_by_key(|h| std::cmp::Reverse(h.0));
    hits.into_iter().map(|h| h.1).collect()
}

pub fn maths(query: &str) -> Vec<Item> {
    let Some(v) = calc::asked(query) else { return vec![] };
    let sum = query.trim().trim_start_matches('=').trim_start();
    vec![Item {
        id: "calc".into(),
        name: format!("= {}", calc::format(v, false)),
        subtitle: format!("{sum}  ·  Enter copies the answer"),
        face: Face::Icon("calculate"),
        confirm: false,
        keep: false,
        run: Run::Copy(calc::format(v, true)),
    }]
}

pub fn signs(query: &str, all: &Emojis, skin: u32) -> Vec<Item> {
    let found = all.find(query.trim_start_matches(':'), 60).into_iter();
    let item = |e: &crate::services::emoji::Emoji| {
        let mut name = e.name.chars();
        let glyph = e.glyph(skin).to_string();
        Item {
            id: format!("emoji-{}", e.sign),
            name: name.next().map_or(String::new(), |c| c.to_uppercase().chain(name).collect()),
            subtitle: e.codes.iter().map(|c| format!(":{c}:")).collect::<Vec<_>>().join(" "),
            face: Face::Emoji(glyph.clone()),
            confirm: false,
            keep: false,
            run: Run::Emoji(e.sign.clone(), glyph),
        }
    };
    found.map(item).collect()
}

pub fn files(all: &[Found]) -> Vec<Item> {
    let item = |f: &Found| Item {
        id: format!("file-{}", f.path.display()),
        name: f.name(),
        subtitle: f.place(),
        face: Face::Icon(f.icon()),
        confirm: false,
        keep: false,
        run: Run::File(f.path.clone()),
    };
    all.iter().map(item).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str, name: &str, generic: &str, category: &str) -> Arc<App> {
        Arc::new(App { id: id.into(), name: name.into(), generic: generic.into(), categories: vec![category.into()], ..Default::default() })
    }
    fn ids(all: &[Item]) -> Vec<&str> {
        all.iter().map(|i| i.id.as_str()).collect()
    }

    #[test]
    fn better_fits_come_first() {
        assert_eq!(["fire", "fox", "ref", "ffx", "zz", ""].map(|q| score(q, "Firefox Web")), [4, 2, 2, 1, 0, 0]);
        assert_eq!(score("web", "Firefox Web"), 3);
        let all = [app("a", "Files", "File manager", "System"), app("b", "Firefox", "Web Browser", "Network"), app("c", "Profile Editor", "", "Utility")];
        assert_eq!(ids(&apps("fi", &all, &[], 0)), ["a", "b", "c"]);
        assert_eq!(ids(&apps("browser", &all, &[], 0)), ["b"]);
        assert_eq!(ids(&apps("", &all, &["c".into(), "gone".into(), "a".into()], 0)), ["c", "a", "b"]);
        assert_eq!(ids(&apps("", &all, &[], 1)), ["b"]);
    }

    #[test]
    fn the_first_letter_says_what_is_meant() {
        let s = Config::default();
        let mode = |q| Mode::of(q, &s);
        assert_eq!([mode("fire"), mode(">lock"), mode("2+2"), mode(":"), mode(":cat"), mode("/notes")], [Mode::Apps, Mode::Commands, Mode::Maths, Mode::Apps, Mode::Emoji, Mode::Files]);
        let found = commands(&search("> shut"), &s, "", &[]);
        assert_eq!(ids(&found)[0], "poweroff");
        assert!(found[0].confirm);
        assert!(!ids(&commands("", &Config { plugins: najm_core::config::Plugins { night: false, ..s.plugins.clone() }, ..s.clone() }, "", &[])).contains(&"night"));
        assert_eq!(maths("= 7")[0].name, "= 7");
        assert_eq!([mode(">wall"), mode("> Wallpapers moon"), mode(">wallet"), mode(">colours nord")], [Mode::Walls, Mode::Walls, Mode::Commands, Mode::Schemes]);
        assert_eq!(command("> Wallpapers  blue moon "), ("wallpapers".into(), "blue moon"));
    }

    #[test]
    fn schemes_and_their_accents() {
        let accent = |n: &str| crate::services::walls::Accent { name: n.into(), color: "#88c0d0".into() };
        let preset = |key: &str, name: &str| Preset { key: key.into(), name: name.into(), dark: true, accents: vec![accent("frost"), accent("red")] };
        let all = [preset("nord", "Nord"), preset("gruvbox-dark", "Gruvbox")];
        let mut s = Config::default();
        s.colors.preset = "nord".into();
        assert_eq!(ids(&schemes(">scheme", &s, &all)), ["strategy-auto", "strategy-vivid", "strategy-dominant", "preset-nord", "preset-gruvbox-dark"]);
        assert_eq!(schemes(">scheme", &s, &all)[3].subtitle, "Dark · 2 accents  ·  in use");
        assert_eq!(ids(&schemes(">scheme nord red", &s, &all)), ["preset-nord-red"]);
    }
}
