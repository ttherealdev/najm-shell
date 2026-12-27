use crate::paths::{shell_dir, write_atomic};
use anyhow::{Context, Result, bail};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}
fn config() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".config"))
}
fn hypr_dir() -> PathBuf {
    config().join("hypr")
}
fn najm_cfg() -> PathBuf {
    config().join("najm")
}
pub fn project() -> PathBuf {
    shell_dir().join("hypr")
}
fn backups() -> PathBuf {
    home().join(".local/share/najm/hypr-backups")
}
fn stamp() -> String {
    Command::new("date")
        .arg("+%Y-%m-%d_%H-%M-%S")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}
pub(crate) fn hyprctl(args: &[&str]) -> Option<String> {
    // NOTE: Without a running Hyprland it prints that as if it were the answer.
    std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE")?;
    let out = Command::new("hyprctl").args(args).output().ok().filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}
fn ok(s: &str) {
    println!("  \x1b[32m✓\x1b[0m {s}");
}
fn warn(s: &str) {
    println!("  \x1b[33m!\x1b[0m {s}");
}
fn bad(s: &str) {
    println!("  \x1b[31m✗\x1b[0m {s}");
}

fn linked(name: &str) -> bool {
    std::fs::read_link(hypr_dir().join(name)).map(|t| t == project().join(name)).unwrap_or(false)
}
pub(crate) fn installed() -> bool {
    linked("hyprland.lua") && linked("najm")
}

pub(crate) fn replaced() -> bool {
    linked("najm") && !linked("hyprland.lua")
}

fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    let st = Command::new("cp").arg("-a").arg(from).arg(to).status()?;
    if !st.success() {
        bail!("copying {} failed", from.display());
    }
    Ok(())
}

pub fn backup() -> Result<PathBuf> {
    let to = backups().join(stamp());
    std::fs::create_dir_all(&to)?;
    let src = hypr_dir();
    if src.exists() {
        let st = Command::new("cp").arg("-aL").arg(format!("{}/.", src.display())).arg(&to).status()?;
        if !st.success() {
            bail!("backing up {} failed", src.display());
        }
    }
    Ok(to)
}

pub fn install(copy: bool) -> Result<()> {
    let p = project();
    if !p.join("hyprland.lua").exists() {
        bail!("no project at {} (set NAJM_SHELL to the shell's folder)", p.display());
    }
    if installed() && !copy {
        ok("already installed (linked to the project)");
        return reload();
    }
    let b = backup()?;
    ok(&format!("backed up your config to {}", b.display()));
    let dir = hypr_dir();
    std::fs::create_dir_all(&dir)?;
    for name in ["hyprland.lua", "najm"] {
        let t = dir.join(name);
        if t.is_symlink() || t.is_file() {
            std::fs::remove_file(&t)?;
        } else if t.is_dir() {
            std::fs::remove_dir_all(&t)?;
        }
        if copy {
            copy_dir(&p.join(name), &t)?;
        } else {
            std::os::unix::fs::symlink(p.join(name), &t).with_context(|| format!("linking {}", t.display()))?;
        }
    }
    ok(if copy { "copied the config into ~/.config/hypr" } else { "linked ~/.config/hypr to the project (updates follow it)" });

    let old = config().join("najm-shell");
    std::fs::create_dir_all(najm_cfg())?;
    for f in ["hypr.lua", "hypr-user.lua", "hypr-toggles.json"] {
        let (from, to) = (old.join(f), najm_cfg().join(f));
        if from.exists() && !to.exists() {
            std::fs::copy(&from, &to)?;
            ok(&format!("kept your {f} from the old najm"));
        }
    }
    reload()?;
    println!();
    if let Err(e) = check() {
        warn(&format!("installed, but there is something to look at: {e}"));
    }
    Ok(())
}

fn is_najms(backup: &Path) -> bool {
    backup.join("najm/binds").is_dir()
}

pub fn uninstall() -> Result<()> {
    let mut all: Vec<PathBuf> = std::fs::read_dir(backups()).map(|r| r.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    all.sort();
    // NOTE: A backup with najm's own config in it was made after installing: it isn't what was there before.
    let last = all.into_iter().rfind(|b| !is_najms(b));
    for name in ["hyprland.lua", "najm"] {
        let t = hypr_dir().join(name);
        if t.is_symlink() || t.is_file() {
            std::fs::remove_file(&t)?;
        } else if t.is_dir() {
            std::fs::remove_dir_all(&t)?;
        }
    }
    let Some(last) = last else {
        ok("there was no config before najm's, so there is none to put back");
        return reload();
    };
    let st = Command::new("cp").arg("-a").arg(format!("{}/.", last.display())).arg(hypr_dir()).status()?;
    if !st.success() {
        bail!("restoring failed");
    }
    ok(&format!("restored {}", last.display()));
    reload()
}

pub fn reload() -> Result<()> {
    let out = hyprctl(&["reload"]).unwrap_or_default();
    if out.is_empty() {
        warn("Hyprland isn't running here");
        return Ok(());
    }
    std::thread::sleep(std::time::Duration::from_millis(400));
    let errs = config_errors();
    if errs.is_empty() {
        ok("reloaded, no errors");
    } else {
        for e in &errs {
            bad(e);
        }
    }
    Ok(())
}

pub(crate) fn config_errors() -> Vec<String> {
    hyprctl(&["configerrors"])
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && *l != "no errors")
        .map(String::from)
        .collect()
}

fn read_json(p: &Path) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()
}
fn defaults() -> Result<Value> {
    let p = project().join("najm/binds.json");
    read_json(&p).with_context(|| format!("reading {}", p.display()))
}
fn overrides() -> Map<String, Value> {
    read_json(&najm_cfg().join("binds.json")).and_then(|v| v.as_object().cloned()).unwrap_or_default()
}
fn keys_of(v: &Value) -> Vec<String> {
    match v {
        Value::String(s) => vec![s.clone()],
        Value::Array(a) => a.iter().filter_map(|x| x.as_str().map(String::from)).collect(),
        _ => vec![],
    }
}

pub fn merged() -> Result<Vec<Value>> {
    let d = defaults()?;
    let mine = overrides();
    Ok(d["binds"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|b| {
            let id = b["id"].as_str().unwrap_or("").to_string();
            let def = keys_of(&b["keys"]);
            let keys = mine.get(&id).map(keys_of).unwrap_or_else(|| def.clone());
            json!({ "id": id, "group": b["group"], "desc": b["desc"], "keys": keys, "default": def,
                    "changed": mine.contains_key(&id), "do": b["do"], "flags": b["flags"] })
        })
        .collect())
}

fn norm(key: &str) -> String {
    let parts: Vec<String> = key.split('+').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
    let Some((last, mods)) = parts.split_last() else { return String::new() };
    let mut m: Vec<String> = mods.iter().map(|x| x.to_uppercase()).collect();
    m.sort();
    m.dedup();
    m.push(last.to_lowercase());
    m.join("+")
}

fn expand(key: &str) -> Vec<String> {
    if key.contains("{ws}") { (0..10).map(|i| key.replace("{ws}", &i.to_string())).collect() } else { vec![key.to_string()] }
}

pub fn conflicts(all: &[Value]) -> Vec<(String, Vec<String>)> {
    let mut by: BTreeMap<String, (String, Vec<String>)> = BTreeMap::new();
    for b in all {
        let id = b["id"].as_str().unwrap_or("").to_string();
        for k in keys_of(&b["keys"]) {
            for e in expand(&k) {
                let ent = by.entry(norm(&e)).or_insert_with(|| (e.clone(), vec![]));
                if !ent.1.contains(&id) {
                    ent.1.push(id.clone());
                }
            }
        }
    }
    by.into_values().filter(|(_, ids)| ids.len() > 1).collect()
}

pub fn binds(as_json: bool) -> Result<()> {
    let all = merged()?;
    if as_json {
        let d = defaults()?;
        let c: Vec<Value> = conflicts(&all).into_iter().map(|(k, ids)| json!({ "keys": k, "ids": ids })).collect();
        println!("{}", json!({ "groups": d["groups"], "binds": all, "conflicts": c }));
        return Ok(());
    }
    let mut group = String::new();
    for b in &all {
        let g = b["group"].as_str().unwrap_or("");
        if g != group {
            println!("\n\x1b[1m{g}\x1b[0m");
            group = g.to_string();
        }
        let keys = keys_of(&b["keys"]);
        let k = if keys.is_empty() { "(off)".to_string() } else { keys.join("  ·  ") };
        println!("  {:<38} {}{}", k, b["desc"].as_str().unwrap_or(""), if b["changed"] == true { "  \x1b[36m(yours)\x1b[0m" } else { "" });
    }
    Ok(())
}

pub fn bind(id: &str, keys: &[String], reset: bool) -> Result<()> {
    let all = merged()?;
    if !all.iter().any(|b| b["id"] == id) {
        bail!("no shortcut called {id} (najm hypr binds --json lists the ids)");
    }
    let mut mine = overrides();
    if reset {
        mine.remove(id);
    } else {
        mine.insert(id.to_string(), json!(keys));
    }
    write_atomic(&najm_cfg().join("binds.json"), serde_json::to_string_pretty(&Value::Object(mine))?.as_bytes())?;
    ok(&if reset {
        format!("{id}: back to the default")
    } else if keys.is_empty() {
        format!("{id}: off")
    } else {
        format!("{id}: {}", keys.join(" · "))
    });
    for (k, ids) in conflicts(&merged()?) {
        if ids.iter().any(|x| x == id) {
            warn(&format!("{k} is also {}", ids.iter().filter(|x| *x != id).cloned().collect::<Vec<_>>().join(", ")));
        }
    }
    if installed() {
        reload()?;
    }
    Ok(())
}

// NOTE: Reads both `"kitty"` and `first("a", "b")`, which is the first of them that is installed.
fn choice(value: &str) -> Option<String> {
    let all: Vec<&str> = value.split('"').skip(1).step_by(2).collect();
    let there = |c: &&&str| c.split_whitespace().next().is_some_and(on_path);
    let one = if value.starts_with("first(") { all.iter().find(there).or(all.first()) } else { all.first().filter(|_| value.starts_with('"')) };
    one.map(|c| c.to_string())
}
fn apps() -> Vec<(String, String)> {
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    for f in [project().join("najm/vars.lua"), najm_cfg().join("hypr.lua")] {
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        for line in text.lines() {
            let l = line.trim();
            if l.starts_with("--") {
                continue;
            }
            for name in ["terminal", "browser", "editor", "fileExplorer", "tuiFileExplorer", "audioSettings"] {
                let Some(value) = l.strip_prefix(name).and_then(|r| r.trim_start().strip_prefix('=')) else { continue };
                if let Some(cmd) = choice(value.trim()) {
                    out.insert(name.to_string(), cmd);
                }
            }
        }
    }
    out.into_iter().collect()
}
fn on_path(prog: &str) -> bool {
    Command::new("sh").args(["-c", &format!("command -v {prog} >/dev/null 2>&1")]).status().map(|s| s.success()).unwrap_or(false)
}

pub fn check() -> Result<()> {
    let mut problems = 0;
    println!("\x1b[1mInstall\x1b[0m");
    if installed() {
        ok("~/.config/hypr is linked to the project");
    } else if hypr_dir().join("najm/binds.json").exists() {
        warn("installed as a copy: `najm hypr install` again to update it");
    } else {
        bad("not installed: najm hypr install");
        problems += 1;
    }
    if home().join(".local/bin/najm").exists() {
        ok("najm is in ~/.local/bin");
    } else {
        bad("najm isn't in ~/.local/bin: run `najm install`");
        problems += 1;
    }

    println!("\x1b[1mHyprland\x1b[0m");
    match hyprctl(&["version"]) {
        Some(v) if !v.is_empty() => {
            ok(v.lines().next().unwrap_or(""));
            let errs = config_errors();
            if errs.is_empty() {
                ok("no config errors");
            }
            for e in errs {
                bad(&e);
                problems += 1;
            }
        }
        _ => warn("Hyprland isn't running here: only the files were checked"),
    }

    println!("\x1b[1mShortcuts\x1b[0m");
    let all = merged()?;
    ok(&format!("{} shortcuts, {} changed by you", all.len(), all.iter().filter(|b| b["changed"] == true).count()));
    let c = conflicts(&all);
    if c.is_empty() {
        ok("no two shortcuts share keys");
    }
    for (k, ids) in c {
        bad(&format!("{k}: {}", ids.join(" and ")));
        problems += 1;
    }
    for (id, _) in overrides() {
        if !all.iter().any(|b| b["id"] == id.as_str()) {
            warn(&format!("~/.config/najm/binds.json changes {id}, which doesn't exist any more"));
        }
    }

    println!("\x1b[1mApps\x1b[0m");
    for (name, cmd) in apps() {
        let prog = cmd.split_whitespace().next().unwrap_or("");
        if on_path(prog) {
            ok(&format!("{name}: {cmd}"));
        } else {
            warn(&format!("{name}: {prog} isn't installed (set it in ~/.config/najm/hypr.lua)"));
        }
    }
    println!();
    if problems > 0 {
        bail!("{problems} problem(s)");
    }
    println!("All good.");
    Ok(())
}

pub fn status() -> Result<()> {
    let all = merged().unwrap_or_default();
    let n_backups = std::fs::read_dir(backups()).map(|r| r.count()).unwrap_or(0);
    let errs = config_errors();
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "project": project(),
            "installed": installed(),
            "hyprland": hyprctl(&["version"]).and_then(|v| v.lines().next().map(String::from)),
            "errors": errs,
            "shortcuts": all.len(),
            "changed": all.iter().filter(|b| b["changed"] == true).count(),
            "conflicts": conflicts(&all).len(),
            "backups": n_backups,
        }))?
    );
    Ok(())
}

pub fn edit() -> Result<()> {
    let f = najm_cfg().join("hypr.lua");
    if !f.exists() {
        std::fs::create_dir_all(najm_cfg())?;
        std::fs::write(&f, "-- Overrides for najm/vars.lua: only list what you change.\nreturn {\n    -- terminal = \"kitty\",\n}\n")?;
    }
    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "xdg-open".into());
    Command::new("sh").args(["-c", &format!("{editor} \"$1\""), "sh"]).arg(&f).status()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_first_app_that_is_there() {
        assert_eq!(choice("\"kitty -e yazi\","), Some("kitty -e yazi".into()));
        assert_eq!(choice("first(\"not-here-at-all\", \"sh -c x\", \"cat\"),"), Some("sh -c x".into()));
        assert_eq!(choice("first(\"not-here\", \"nor-this\"),"), Some("not-here".into()));
        assert_eq!(choice("find_cli(),"), None);
    }
}
