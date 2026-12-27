//! `najm plugin`. The work is in najm-core; what is here is the switching and cleaning up of the built-in ones,
//! which are parts of najm. Every command answers with one line of JSON, so the plugins page can show it.

use anyhow::Result;
use najm_core::{paths, plugins, store};
use serde_json::{Value, json};
use std::fs;
use std::process::Command;

pub fn list() -> Result<()> {
    let settings = store::read().unwrap_or(Value::Null);
    println!("{}", serde_json::to_string(&plugins::list(&settings))?);
    Ok(())
}

fn say(id: &str, text: &str) -> Result<()> {
    println!("{}", json!({ "id": id, "text": text }));
    Ok(())
}

fn switch_builtin(id: &str, on: bool) -> Result<()> {
    crate::config::set(&format!("plugins.{id}"), if on { "true" } else { "false" })
}

pub fn install(target: &str) -> Result<()> {
    if plugins::builtin(target).is_some() {
        switch_builtin(target, true)?;
        return say(target, "Switched on");
    }
    let id = plugins::install(target)?;
    say(&id, "Installed")
}

pub fn update(id: Option<String>) -> Result<()> {
    if let Some(id) = id {
        let text = if plugins::update(&id)? { "Updated" } else { "Already the newest" };
        return say(&id, text);
    }
    let mut failed = vec![];
    for id in plugins::check()? {
        match plugins::update(&id) {
            Ok(_) => say(&id, "Updated")?,
            Err(e) => failed.push(format!("{id}: {e:#}")),
        }
    }
    if failed.is_empty() { Ok(()) } else { anyhow::bail!(failed.join("; ")) }
}

pub fn check() -> Result<()> {
    println!("{}", json!({ "updates": plugins::check()? }));
    Ok(())
}

pub fn uninstall(id: &str, keep_data: bool) -> Result<()> {
    let Some(entry) = plugins::builtin(id) else {
        plugins::uninstall(id, keep_data)?;
        return say(id, "Uninstalled");
    };
    switch_builtin(id, false)?;
    if !keep_data {
        clean_builtin(id, &entry);
    }
    say(id, "Switched off and cleaned up")
}

/// What a built-in leaves behind
fn clean_builtin(id: &str, entry: &Value) {
    for d in entry["data"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        let _ = fs::remove_dir_all(paths::expand(d));
    }
    match id {
        "emoji" => {
            let _ = crate::config::set("emoji.recent", "[]");
        }
        "tablet" => {
            let _ = Command::new("systemctl").args(["--user", "stop", "sunshine"]).status();
            let _ = Command::new("hyprctl").args(["output", "remove", "NAJM-TABLET"]).output();
            let conf = paths::config_home().join("sunshine/sunshine.conf");
            if let Ok(t) = fs::read_to_string(&conf) {
                let ours = ["capture", "output_name", "sunshine_name"];
                let kept: Vec<&str> = t.lines().filter(|l| !ours.iter().any(|k| l.trim_start().starts_with(k))).collect();
                let _ = najm_core::files::write_atomic(&conf, (kept.join("\n") + "\n").as_bytes());
            }
        }
        "rgb" => {
            let _ = crate::rgb::off();
            let _ = crate::config::set("rgb.enabled", "false");
        }
        _ => {}
    }
}

pub fn enable(id: &str, on: bool) -> Result<()> {
    if plugins::builtin(id).is_some() { switch_builtin(id, on)? } else { plugins::enable(id, on)? }
    say(id, if on { "Switched on" } else { "Switched off" })
}

pub fn deps(id: &str) -> Result<()> {
    println!("{}", plugins::dependencies(id)?);
    Ok(())
}
