use crate::{hypr, theme};
use anyhow::Result;
use najm_core::config::Config;
use najm_core::store;
use serde_json::json;
use std::fs;

const RIVALS: &[&str] =
    &["waybar", "ags", "gjs", "eww", "hyprpanel", "dunst", "mako", "swaync", "hyprpaper", "swww-daemon", "awww-daemon", "noctalia-shell"];

pub fn run(dry_run: bool) -> Result<()> {
    let settings = if dry_run { store::read()? } else { store::check()?.value };
    let colors = Config::from_value(&settings).colors;
    let apps = if colors.apps { theme::reclaim(&colors.apps_off, dry_run).unwrap_or_default() } else { vec![] };
    println!(
        "{}",
        json!({
            "repair": if dry_run { None } else { store::take_repair() },
            "apps": apps,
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
