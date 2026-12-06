use crate::paths::{cache, write_atomic};
use anyhow::{Result, bail};
use serde_json::{Value, json};
use std::path::PathBuf;

fn rules() -> Option<PathBuf> {
    let mut c: Vec<PathBuf> = vec![];
    if let Some(r) = std::env::var_os("XKB_CONFIG_ROOT") {
        c.push(PathBuf::from(r).join("rules/evdev.lst"));
    }
    for d in ["/usr/share/X11/xkb", "/run/current-system/sw/share/X11/xkb", "/etc/X11/xkb"] {
        c.push(PathBuf::from(d).join("rules/evdev.lst"));
    }
    if let Some(p) = c.into_iter().find(|p| p.exists()) {
        return Some(p);
    }

    let mut found: Vec<PathBuf> = std::fs::read_dir("/nix/store")
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.contains("-xkeyboard-config-")))
        .map(|p| p.join("share/X11/xkb/rules/evdev.lst"))
        .filter(|p| p.exists())
        .collect();
    found.sort();
    found.pop()
}

pub fn list() -> Result<()> {
    let cached = cache("").join("xkb.json");
    if let Ok(t) = std::fs::read_to_string(&cached) {
        print!("{t}");
        return Ok(());
    }
    let Some(path) = rules() else { bail!("can't find xkeyboard-config's evdev.lst") };
    let text = std::fs::read_to_string(&path)?;
    let mut section = "";
    let mut layouts: Vec<Value> = vec![];
    let mut variants: Vec<(String, String, String)> = vec![];
    let mut switches: Vec<Value> = vec![];
    for line in text.lines() {
        if let Some(s) = line.strip_prefix("! ") {
            section = match s.trim() {
                "layout" => "layout",
                "variant" => "variant",
                "option" => "option",
                _ => "",
            };
            continue;
        }
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        let (code, rest) = l.split_once(char::is_whitespace).unwrap_or((l, ""));
        let rest = rest.trim();
        match section {
            "layout" => layouts.push(json!({ "code": code, "name": rest, "variants": [] })),

            "variant" => {
                if let Some((lay, name)) = rest.split_once(':') {
                    variants.push((lay.trim().to_string(), code.to_string(), name.trim().to_string()));
                }
            }
            "option" if code.starts_with("grp:") => switches.push(json!({ "code": code, "name": rest })),
            _ => {}
        }
    }
    for (lay, code, name) in variants {
        if let Some(l) = layouts.iter_mut().find(|l| l["code"] == lay.as_str()) {
            l["variants"].as_array_mut().unwrap().push(json!({ "code": code, "name": name }));
        }
    }
    layouts.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    let out = json!({ "layouts": layouts, "switches": switches }).to_string();
    let _ = write_atomic(&cached, out.as_bytes());
    print!("{out}");
    Ok(())
}
