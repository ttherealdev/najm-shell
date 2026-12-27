//! The wallpapers there are, and the colours made from them. The CLI looks, shrinks and calculates.

use super::{News, cli};
use crate::act::Act;
use crate::wallpaper::Do;
use najm_core::paths;
use najm_ui::paint::Color;
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Wall {
    pub path: String,
    pub name: String,
    #[serde(deserialize_with = "video")]
    #[serde(rename = "kind")]
    pub video: bool,
    pub thumb: Option<PathBuf>,
}
fn video<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    Ok(String::deserialize(d)? == "video")
}

/// A ready-made scheme
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Preset {
    pub key: String,
    pub name: String,
    pub dark: bool,
    pub accents: Vec<Accent>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Accent {
    pub name: String,
    pub color: String,
}
pub fn presets(news: News) {
    std::thread::spawn(move || {
        let all: Vec<Preset> = cli::ask(&["scheme", "--list-presets"], None).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        news.send(Act::Launcher(crate::launcher::Do::Presets(all.into())));
    });
}

/// "~/Pictures" to where that is
pub fn whole(p: &str) -> PathBuf {
    p.strip_prefix("~/").map_or_else(|| p.into(), |rest| paths::home().join(rest))
}

pub fn list(folders: Vec<String>, news: News) {
    std::thread::spawn(move || {
        let folders: Vec<String> = folders.iter().map(|f| whole(f).to_string_lossy().into_owned()).collect();
        let args: Vec<&str> = ["wall", "list"].into_iter().chain(folders.iter().map(String::as_str)).collect();
        let all: Vec<Wall> = cli::ask(&args, None).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        news.send(Act::Wall(Do::List(all.into())));
    });
}

/// Make the colours. `args` say from what; the file they go to is watched, so the shell hears of them by itself.
pub fn scheme(args: Vec<String>, news: News) {
    std::thread::spawn(move || {
        cli::ask(&args.iter().map(String::as_str).collect::<Vec<_>>(), None);
        news.send(Act::Wall(Do::SchemeDone));
    });
}
/// Give the colours to the other apps
pub fn theme_apps(off: &[String]) {
    let off = off.join(",");
    if off.is_empty() { cli::tell(&["theme", "apply"]) } else { cli::tell(&["theme", "apply", "--skip", &off]) }
}

/// The main colour a wallpaper would give, without using it. Asked for again it comes from a file.
pub fn accent(path: String, args: Vec<String>, news: News) {
    std::thread::spawn(move || {
        let mut h = DefaultHasher::new();
        args.hash(&mut h);
        let file = paths::cache().join(format!("scheme/accent-{:016x}.json", h.finish()));
        if !file.is_file() {
            let _ = std::fs::create_dir_all(file.parent().unwrap_or(&file));
            let out = file.to_string_lossy().into_owned();
            let args: Vec<&str> = args.iter().map(String::as_str).chain(["--out", &out]).collect();
            cli::ask(&args, None);
        }
        let scheme: Value = std::fs::read(&file).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default();
        if let Some(c) = scheme["colors"]["primary"].as_str().and_then(Color::hex) {
            news.send(Act::Wall(Do::Accent(path, c)));
        }
    });
}
