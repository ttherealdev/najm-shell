//! Small things the CLI or a file keeps: the calendar's notes, the names of keyboard layouts, and whether game mode is on

use super::{News, cli, hypr};
use crate::act::Act;
use najm_core::paths;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;

// ── Calendar notes ──────────────────────────────────────────────────────

/// What was written on a day ("2026-12-26")
pub type Notes = BTreeMap<String, Vec<String>>;

pub fn load_notes(news: News) {
    std::thread::spawn(move || {
        // It is kept as a string with JSON in it
        let text = cli::ask(&["db", "get", "calendar"], None).and_then(|t| serde_json::from_str::<Option<String>>(&t).ok());
        // An unreadable answer is not "no notes": saving after that would lose them
        if let Some(kept) = text {
            news.send(Act::Notes(Arc::new(kept.and_then(|k| serde_json::from_str(&k).ok()).unwrap_or_default())));
        }
    });
}
pub fn save_notes(notes: &Notes) {
    if let Ok(text) = serde_json::to_string(notes) {
        cli::tell(&["db", "set", "calendar", &text]);
    }
}

// ── Apps used lately ────────────────────────────────────────────────────

pub fn load_recent(news: News) {
    std::thread::spawn(move || {
        let list = cli::ask(&["db", "recent-list", "--limit", "24"], None).and_then(|t| serde_json::from_str::<Vec<Value>>(&t).ok()).unwrap_or_default();
        let ids = list.iter().filter_map(|r| Some(r["id"].as_str()?.to_string())).collect();
        news.send(Act::Launcher(crate::launcher::Do::Recent(ids)));
    });
}

// ── Keyboard layouts ────────────────────────────────────────────────────

/// "us" to "English (US)", and "us dvorak" to "English (Dvorak)"
pub type LayoutNames = HashMap<String, String>;

pub fn load_layouts(news: News) {
    std::thread::spawn(move || {
        let all = cli::ask(&["keyboard", "list"], None).and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap_or_default();
        let mut names = LayoutNames::new();
        let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
        for l in all["layouts"].as_array().into_iter().flatten() {
            let code = text(&l["code"]);
            for v in l["variants"].as_array().into_iter().flatten() {
                names.insert(format!("{code} {}", text(&v["code"])), text(&v["name"]));
            }
            names.insert(code, text(&l["name"]));
        }
        news.send(Act::LayoutNames(Arc::new(names)));
    });
}

// ── Game mode ───────────────────────────────────────────────────────────

fn game_flag() -> PathBuf {
    paths::state().join("game-mode")
}
pub fn game_mode() -> bool {
    std::fs::read_to_string(game_flag()).is_ok_and(|t| t.contains("on"))
}
/// Nothing that costs frames: no animations, blur, gaps or round corners
pub fn set_game_mode(on: bool) {
    const LUA: &str = "hl.config({ animations = { enabled = false }, general = { gaps_in = 0, gaps_out = 0, border_size = 1 }, \
                       decoration = { rounding = 0, blur = { enabled = false }, shadow = { enabled = false } } })";
    const OLD: &str = "keyword animations:enabled 0 ; keyword general:gaps_in 0 ; keyword general:gaps_out 0 ; keyword general:border_size 1 ; \
                       keyword decoration:rounding 0 ; keyword decoration:blur:enabled 0 ; keyword decoration:shadow:enabled 0";
    if on {
        hypr::configure(LUA.into(), OLD.into());
        let _ = std::fs::write(game_flag(), "on\n");
    } else {
        let _ = std::fs::remove_file(game_flag());
        hypr::reload();
    }
}
