// `najm plugin`: built-in plugins are switched in config.json (plugins.<id>); community ones live in
// ~/.local/share/najm/plugins/<id> with a plugin.json, and their on/off is in ~/.config/najm/plugins.json.

use anyhow::{bail, Context, Result};
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}
fn plugins_dir() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".local/share")).join("najm/plugins")
}
fn data_dir(id: &str) -> PathBuf {
    crate::paths::state().join("plugins").join(id)
}
fn switches_file() -> PathBuf {
    home().join(".config/najm/plugins.json")
}
fn expand(p: &str) -> PathBuf {
    match p.strip_prefix("~/") {
        Some(rest) => home().join(rest),
        None => PathBuf::from(p),
    }
}
fn have(bin: &str) -> bool {
    Command::new("sh").args(["-c", &format!("command -v '{bin}' >/dev/null 2>&1")]).status().map(|s| s.success()).unwrap_or(false)
}
fn read_json(p: &Path) -> Value {
    fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)
}

fn catalog() -> Vec<Value> {
    read_json(&crate::paths::shell_dir().join("plugins/catalog.json"))["plugins"].as_array().cloned().unwrap_or_default()
}

fn switches() -> Map<String, Value> {
    read_json(&switches_file()).as_object().cloned().unwrap_or_default()
}
fn set_switch(id: &str, on: Option<bool>) -> Result<()> {
    let mut s = switches();
    match on {
        Some(v) => s.insert(id.into(), Value::Bool(v)),
        None => s.remove(id),
    };
    crate::paths::write_atomic(&switches_file(), serde_json::to_string_pretty(&Value::Object(s))?.as_bytes())
}

fn builtin_on(id: &str, default: bool) -> bool {
    read_json(&home().join(".config/najm/config.json"))["plugins"][id].as_bool().unwrap_or(default)
}

#[derive(PartialEq)]
enum Distro {
    Nix,
    Arch,
    Fedora,
    Debian,
    Other,
}
fn distro() -> Distro {
    if Path::new("/etc/NIXOS").exists() {
        return Distro::Nix;
    }
    let os = fs::read_to_string("/etc/os-release").unwrap_or_default().to_lowercase();
    let like = |w: &str| os.lines().any(|l| (l.starts_with("id=") || l.starts_with("id_like=")) && l.contains(w));
    if like("arch") {
        Distro::Arch
    } else if like("fedora") || like("rhel") {
        Distro::Fedora
    } else if like("debian") || like("ubuntu") {
        Distro::Debian
    } else {
        Distro::Other
    }
}

// The one command (or NixOS lines) that installs what a plugin needs
fn install_cmd(p: &Value) -> String {
    let d = distro();
    let key = match d {
        Distro::Nix => "nix",
        Distro::Arch => "arch",
        Distro::Fedora => "fedora",
        Distro::Debian | Distro::Other => "debian",
    };
    let pkgs: Vec<String> = p["packages"][key].as_array().map(|a| a.iter().filter_map(|v| v.as_str()).map(String::from).collect()).unwrap_or_default();
    let aur = pkgs.iter().any(|x| x.ends_with("(AUR)"));
    let names: Vec<String> = pkgs.iter().map(|x| x.trim_end_matches(" (AUR)").to_string()).collect();
    match d {
        Distro::Nix => {
            let mut out = String::new();
            if !names.is_empty() {
                out.push_str(&format!("environment.systemPackages = with pkgs; [ {} ];", names.join(" ")));
            }
            if let Some(n) = p["nix"].as_str() {
                if !out.is_empty() {
                    out.push('\n');
                }
                out.push_str(n);
            }
            out
        }
        _ if names.is_empty() => String::new(),
        Distro::Arch => format!("{} -S --needed {}", if aur { "yay" } else { "sudo pacman" }, names.join(" ")),
        Distro::Fedora => format!("sudo dnf install {}", names.join(" ")),
        Distro::Debian => format!("sudo apt install {}", names.join(" ")),
        Distro::Other => format!("install: {}", names.join(" ")),
    }
}

fn dir_size(p: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(p) else { return 0 };
    if meta.is_file() {
        return meta.len();
    }
    fs::read_dir(p).map(|rd| rd.flatten().map(|e| dir_size(&e.path())).sum()).unwrap_or(0)
}

fn describe(p: &Value, installed_dir: Option<&Path>) -> Value {
    let id = p["id"].as_str().unwrap_or_default();
    let builtin = p["builtin"].as_bool().unwrap_or(false);
    let needs: Vec<Value> = p["needs"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str()).map(|b| json!({ "bin": b, "have": have(b) })).collect())
        .unwrap_or_default();
    let optional: Vec<Value> = p["optional"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|o| json!({ "bin": o["bin"], "why": o["why"], "have": have(o["bin"].as_str().unwrap_or("")) }))
                .collect()
        })
        .unwrap_or_default();
    let missing: Vec<&str> = needs.iter().filter(|n| n["have"] == false).filter_map(|n| n["bin"].as_str()).collect();
    let (installed, enabled) = if builtin {
        let on = builtin_on(id, p["default"].as_bool().unwrap_or(false));
        (on, on)
    } else {
        let here = installed_dir.is_some();
        (here, here && switches().get(id).and_then(|v| v.as_bool()).unwrap_or(true))
    };
    let mut data: u64 = p["data"].as_array().map(|a| a.iter().filter_map(|v| v.as_str()).map(|d| dir_size(&expand(d))).sum()).unwrap_or(0);
    data += dir_size(&data_dir(id));
    let mut out = p.clone();
    let o = out.as_object_mut().unwrap();
    o.insert("builtin".into(), json!(builtin));
    o.insert("installed".into(), json!(installed));
    o.insert("enabled".into(), json!(enabled));
    o.insert("needs".into(), json!(needs));
    o.insert("optional".into(), json!(optional));
    o.insert("missing".into(), json!(missing));
    o.insert("install".into(), json!(install_cmd(p)));
    o.insert("dataBytes".into(), json!(data));
    o.insert("dataDir".into(), json!(data_dir(id)));
    if let Some(d) = installed_dir {
        o.insert("dir".into(), json!(d));
    }
    out
}

fn manifest(dir: &Path) -> Result<Value> {
    let m = read_json(&dir.join("plugin.json"));
    let id = m["id"].as_str().context("plugin.json needs an \"id\"")?;
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
        bail!("the id \"{id}\" can only have a-z, 0-9 and -");
    }
    if m["name"].as_str().is_none() {
        bail!("plugin.json needs a \"name\"");
    }
    if let Some(main) = m["main"].as_str() {
        if !dir.join(main).exists() {
            bail!("plugin.json says main is {main}, but it isn't there");
        }
    }
    Ok(m)
}

fn installed() -> Vec<(PathBuf, Value)> {
    let mut out = vec![];
    if let Ok(rd) = fs::read_dir(plugins_dir()) {
        for e in rd.flatten() {
            if let Ok(m) = manifest(&e.path()) {
                out.push((e.path(), m));
            }
        }
    }
    out
}

pub fn list() -> Result<()> {
    let cat = catalog();
    let here = installed();
    let mut out: Vec<Value> = vec![];
    for p in &cat {
        let id = p["id"].as_str().unwrap_or_default();
        let local = here.iter().find(|(_, m)| m["id"] == id);
        // an installed copy's own manifest wins (its version, main, settings…)
        let merged = match local {
            Some((_, m)) => {
                let mut v = p.clone();
                for (k, val) in m.as_object().unwrap() {
                    v[k] = val.clone();
                }
                v
            }
            None => p.clone(),
        };
        out.push(describe(&merged, local.map(|(d, _)| d.as_path())));
    }
    for (dir, m) in &here {
        if !cat.iter().any(|p| p["id"] == m["id"]) {
            out.push(describe(m, Some(dir)));
        }
    }
    println!("{}", serde_json::to_string(&out)?);
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    if to.exists() {
        fs::remove_dir_all(to)?;
    }
    fs::create_dir_all(to.parent().unwrap())?;
    let ok = Command::new("cp").arg("-a").arg(from).arg(to).status()?.success();
    if !ok {
        bail!("couldn't copy {}", from.display());
    }
    let _ = fs::remove_dir_all(to.join(".git"));
    Ok(())
}

fn place(src: &Path) -> Result<String> {
    let m = manifest(src)?;
    let id = m["id"].as_str().unwrap().to_string();
    if catalog().iter().any(|p| p["id"] == id.as_str() && p["builtin"] == true) {
        bail!("\"{id}\" is a built-in plugin's name");
    }
    copy_dir(src, &plugins_dir().join(&id))?;
    set_switch(&id, Some(true))?;
    Ok(id)
}

pub fn install(target: &str) -> Result<()> {
    let cat = catalog();
    if let Some(p) = cat.iter().find(|p| p["id"] == target) {
        if p["builtin"] == true {
            crate::config::set(&format!("plugins.{target}"), "true")?;
            report(target);
            return Ok(());
        }
        let source = p["source"].as_str().context("this plugin has no source")?;
        let id = if source.starts_with("http") || source.starts_with("git@") {
            from_git(source)?
        } else {
            place(&crate::paths::shell_dir().join(source))?
        };
        report(&id);
        return Ok(());
    }
    let id = if target.starts_with("http") || target.starts_with("git@") {
        from_git(target)?
    } else if expand(target).join("plugin.json").exists() {
        place(&expand(target))?
    } else {
        bail!("no plugin called \"{target}\": give its id, a git link, or a folder with a plugin.json");
    };
    report(&id);
    Ok(())
}

fn from_git(url: &str) -> Result<String> {
    let tmp = std::env::temp_dir().join(format!("najm-plugin-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let ok = Command::new("git").args(["clone", "--depth", "1", "--quiet", url]).arg(&tmp).status().context("git isn't installed")?.success();
    if !ok {
        bail!("couldn't download {url}");
    }
    let r = place(&tmp);
    let _ = fs::remove_dir_all(&tmp);
    r
}

fn report(id: &str) {
    let cat = catalog();
    let p = cat.iter().find(|p| p["id"] == id).cloned().unwrap_or_else(|| {
        installed().into_iter().find(|(_, m)| m["id"] == id).map(|(_, m)| m).unwrap_or(json!({ "id": id }))
    });
    let missing: Vec<&str> = p["needs"].as_array().map(|a| a.iter().filter_map(|v| v.as_str()).filter(|b| !have(b)).collect()).unwrap_or_default();
    println!("installed {id}");
    if !missing.is_empty() {
        println!("still needs: {}", missing.join(", "));
        let cmd = install_cmd(&p);
        if !cmd.is_empty() {
            println!("{cmd}");
        }
    }
}

pub fn uninstall(id: &str, keep_data: bool) -> Result<()> {
    let cat = catalog();
    let entry = cat.iter().find(|p| p["id"] == id);
    if entry.map(|p| p["builtin"] == true).unwrap_or(false) {
        crate::config::set(&format!("plugins.{id}"), "false")?;
        if !keep_data {
            forget_builtin(id, entry.unwrap());
        }
        println!("removed {id}");
        return Ok(());
    }
    let dir = plugins_dir().join(id);
    if !dir.exists() {
        bail!("{id} isn't installed");
    }
    fs::remove_dir_all(&dir)?;
    set_switch(id, None)?;
    if !keep_data {
        let _ = fs::remove_dir_all(data_dir(id));
        forget_settings(id);
    }
    println!("removed {id}");
    Ok(())
}

// What a built-in leaves behind, so uninstall really cleans up
fn forget_builtin(id: &str, p: &Value) {
    for d in p["data"].as_array().into_iter().flatten().filter_map(|v| v.as_str()) {
        let _ = fs::remove_dir_all(expand(d));
    }
    match id {
        "emoji" => {
            let _ = crate::config::set("emoji.recent", "[]");
        }
        "tablet" => {
            let _ = Command::new("systemctl").args(["--user", "stop", "sunshine"]).status();
            let _ = Command::new("hyprctl").args(["output", "remove", "NAJM-TABLET"]).output();
            let conf = home().join(".config/sunshine/sunshine.conf");
            if let Ok(t) = fs::read_to_string(&conf) {
                let kept: Vec<&str> = t
                    .lines()
                    .filter(|l| !["capture", "output_name", "sunshine_name"].iter().any(|k| l.trim_start().starts_with(k)))
                    .collect();
                let _ = fs::write(&conf, kept.join("\n") + "\n");
            }
        }
        "rgb" => {
            let _ = crate::rgb::off();
            let _ = crate::config::set("rgb.enabled", "false");
        }
        _ => {}
    }
}

fn forget_settings(id: &str) {
    let f = home().join(".config/najm/plugin-settings.json");
    let mut all = read_json(&f).as_object().cloned().unwrap_or_default();
    if all.remove(id).is_some() {
        let _ = crate::paths::write_atomic(&f, serde_json::to_string_pretty(&Value::Object(all)).unwrap_or_default().as_bytes());
    }
}

pub fn enable(id: &str, on: bool) -> Result<()> {
    if catalog().iter().any(|p| p["id"] == id && p["builtin"] == true) {
        return crate::config::set(&format!("plugins.{id}"), if on { "true" } else { "false" });
    }
    if !plugins_dir().join(id).exists() {
        bail!("{id} isn't installed: najm plugin install {id}");
    }
    set_switch(id, Some(on))
}

pub fn deps(id: &str) -> Result<()> {
    let p = catalog()
        .into_iter()
        .find(|p| p["id"] == id)
        .or_else(|| installed().into_iter().find(|(_, m)| m["id"] == id).map(|(_, m)| m))
        .context("no such plugin")?;
    println!("{}", install_cmd(&p));
    Ok(())
}
