//! `najm guard`: run when the shell starts. Another shell may have run in between and left its own colours, cursor
//! and settings behind; this finds what is no longer najm's and puts only that back.

use crate::{hypr, theme};
use anyhow::Result;
use najm_core::config::Config;
use najm_core::store;
use serde_json::json;
use std::fs;

/// Programs that do a part of najm's job; two at once fight over the bar, notifications or wallpaper
const RIVALS: &[&str] =
    &["waybar", "ags", "gjs", "eww", "hyprpanel", "dunst", "mako", "swaync", "hyprpaper", "swww-daemon", "awww-daemon", "noctalia-shell"];

pub fn run(dry_run: bool) -> Result<()> {
    let settings = if dry_run { store::read()? } else { store::check()?.value };
    let colors = Config::from_value(&settings).colors;
    let apps = if colors.apps { theme::reclaim(&colors.apps_off, dry_run).unwrap_or_default() } else { vec![] };
    println!(
        "{}",
        json!({
            // the settings may have been repaired before the shell started, with nobody there to say so
            "repair": if dry_run { None } else { store::take_repair() },
            "apps": apps,
            // najm's Hyprland config was linked in, and now something else is in its place
            "hyprlandReplaced": hypr::replaced(),
            "rivals": rivals(),
        })
    );
    Ok(())
}

fn rivals() -> Vec<String> {
    let mut found: Vec<String> = fs::read_dir("/proc")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|p| fs::read_to_string(p.path().join("comm")).ok())
        .map(|name| name.trim().trim_start_matches('.').trim_end_matches("-wrapped").to_string())
        .filter(|name| RIVALS.contains(&name.as_str()))
        .collect();
    found.sort();
    found.dedup();
    found
}
