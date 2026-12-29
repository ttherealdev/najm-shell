use crate::{hypr, paths};
use anyhow::Result;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, SystemTime};

struct Tally {
    problems: usize,
    warnings: usize,
}

impl Tally {
    fn ok(&self, s: &str) {
        println!("  \x1b[32m✓\x1b[0m {s}");
    }
    fn warn(&mut self, s: &str, fix: &str) {
        self.warnings += 1;
        println!("  \x1b[33m!\x1b[0m {s}");
        if !fix.is_empty() {
            println!("    \x1b[2m→ {fix}\x1b[0m");
        }
    }
    fn bad(&mut self, s: &str, fix: &str) {
        self.problems += 1;
        println!("  \x1b[31m✗\x1b[0m {s}");
        if !fix.is_empty() {
            println!("    \x1b[2m→ {fix}\x1b[0m");
        }
    }
}

fn head(s: &str) {
    println!("\n\x1b[1m{s}\x1b[0m");
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}

fn config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".config"))
}

fn run(cmd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(cmd).args(args).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    Some(text.trim().to_string())
}

pub fn have(cmd: &str) -> bool {
    std::env::var_os("PATH").map(|p| std::env::split_paths(&p).any(|d| d.join(cmd).is_file())).unwrap_or(false)
}

fn on_nixos() -> bool {
    std::path::Path::new("/etc/NIXOS").exists()
}

fn install_hint(pkg: &str) -> String {
    if on_nixos() {
        format!("add `{pkg}` to environment.systemPackages (or home.packages) and rebuild")
    } else {
        format!("install `{pkg}` with your package manager")
    }
}

pub fn run_doctor() -> Result<()> {
    let mut t = Tally { problems: 0, warnings: 0 };
    println!("\x1b[1;36mnajm doctor\x1b[0m  \x1b[2mchecking your setup…\x1b[0m");

    head("Core");
    if crate::shell::rust_shell().is_file() {
        t.ok("the shell is built");
    } else {
        t.bad("the shell isn't built", "run ./install.sh --update from the repo");
    }
    match hypr::hyprctl(&["version"]) {
        Some(v) if !v.is_empty() => t.ok(&v.split_whitespace().take(2).collect::<Vec<_>>().join(" ")),
        _ => t.warn("Hyprland isn't running here", "start a Hyprland session, then run `najm doctor` again"),
    }
    let shell = paths::shell_dir();
    if shell.join("crates/Cargo.toml").exists() {
        t.ok(&format!("the shell lives in {}", shell.display()));
    } else {
        t.bad(&format!("no shell found in {}", shell.display()), "clone najm there, or set NAJM_SHELL to where it is");
    }
    if have("najm") {
        t.ok("`najm` is on your PATH");
    } else if home().join(".local/bin/najm").exists() {
        t.warn("~/.local/bin/najm exists but ~/.local/bin isn't on your PATH", "add ~/.local/bin to PATH in your shell config");
    } else {
        t.bad("`najm` isn't installed in ~/.local/bin", "run ./install.sh from the repo");
    }
    if crate::shell::running() {
        t.ok("the shell is running");
    } else {
        t.warn("the shell isn't running", "najm run");
    }

    head("Programs");
    let tools: [(&str, &str, bool); 17] = [
        ("hyprctl", "talking to Hyprland", true),
        ("git", "installing and updating najm", true),
        ("grim", "screenshots", false),
        ("swappy", "editing screenshots", false),
        ("wl-copy", "the clipboard", false),
        ("wl-paste", "clipboard history", false),
        ("notify-send", "notifications from scripts", false),
        ("ffmpeg", "video wallpapers", false),
        ("ffprobe", "video wallpaper thumbnails", false),
        ("gpu-screen-recorder", "screen recording", false),
        ("hyprpicker", "the colour picker", false),
        ("nmcli", "the Wi-Fi page", false),
        ("bluetoothctl", "the Bluetooth page", false),
        ("dconf", "GTK dark/light and the cursor", false),
        ("curl", "the weather", false),
        ("fastfetch", "the terminal greeting", false),
        ("fd", "file search in the launcher (/ name)", false),
    ];
    let mut missing = 0;
    for (cmd, what, required) in tools {
        if have(cmd) {
            continue;
        }
        missing += 1;
        if required {
            t.bad(&format!("{cmd} is missing: needed for {what}"), &install_hint(cmd));
        } else {
            t.warn(&format!("{cmd} is missing: {what} won't work"), &install_hint(cmd));
        }
    }
    if missing == 0 {
        t.ok(&format!("all {} programs najm uses are here", tools.len()));
    }

    head("Fonts");
    let fonts = run("fc-list", &[":", "family"]).unwrap_or_default().to_lowercase();
    for (name, what, needle) in [
        ("Inter", "the shell's text", "inter"),
        ("Material Symbols Rounded", "every icon", "material symbols rounded"),
        ("a Nerd Font", "terminal icons and the prompt", "nerd font"),
        ("Noto Color Emoji", "colour emoji", "noto color emoji"),
    ] {
        if fonts.contains(needle) {
            t.ok(&format!("{name} ({what})"));
        } else {
            t.warn(&format!("{name} isn't installed: {what} will look wrong"), &install_hint(&name.to_lowercase().replace(' ', "-")));
        }
    }

    head("Plugins");
    let cfg: serde_json::Value = std::fs::read_to_string(home().join(".config/najm/config.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let on = |k: &str, default: bool| cfg["plugins"][k].as_bool().unwrap_or(default);
    let plugins: [(&str, &str, bool, &[&str]); 5] = [
        ("emoji", "Emoji & GIFs", true, &["wl-copy", "ffmpeg"]),
        ("eq", "Equalizer", true, &["pipewire", "pw-cli", "pw-dump", "wireplumber"]),
        ("night", "Night light", true, &["hyprsunset"]),
        ("tablet", "Tablet as a screen", false, &["sunshine"]),
        ("rgb", "RGB lighting", false, &["openrgb"]),
    ];
    let mut any = false;
    for (key, name, default, bins) in plugins {
        if !on(key, default) {
            continue;
        }
        any = true;
        let gone: Vec<&str> = bins.iter().copied().filter(|b| !have(b)).collect();
        if gone.is_empty() {
            t.ok(name);
        } else {
            t.warn(&format!("{name} is on but {} is missing", gone.join(", ")), &install_hint(gone[0]));
        }
    }
    if !any {
        t.ok("no plugins on (Settings › Plugins)");
    }

    head("Hyprland config");
    if hypr::installed() {
        t.ok("~/.config/hypr is linked to najm");
    } else {
        t.warn("najm's Hyprland config isn't installed", "najm hypr install  (your current config is backed up first)");
    }
    if hypr::hyprctl(&["version"]).is_some() {
        let errs = hypr::config_errors();
        if errs.is_empty() {
            t.ok("no config errors");
        }
        for e in errs {
            t.bad(&e, "najm hypr edit");
        }
    }
    if let Ok(all) = hypr::merged() {
        let c = hypr::conflicts(&all);
        if c.is_empty() {
            t.ok(&format!("{} shortcuts, none clash", all.len()));
        }
        for (k, ids) in c {
            t.warn(&format!("{k} is used by {}", ids.join(" and ")), "najm hypr bind ID \"NEW + KEYS\"");
        }
    }

    head("Your settings");
    let cfg = config_dir().join("najm/config.json");
    match std::fs::read_to_string(&cfg) {
        Ok(text) => match serde_json::from_str::<serde_json::Value>(&text) {
            Ok(v) => {
                t.ok(&format!("config.json is valid ({} sections)", v.as_object().map(|o| o.len()).unwrap_or(0)));
            }
            Err(e) => t.bad(&format!("config.json is broken: {e}"), "fix it by hand, or delete it to start from the defaults"),
        },
        Err(_) => t.ok("no config.json yet: najm uses its defaults"),
    }
    for (path, name, fix) in [
        ("kitty/kitty.conf", "terminal (kitty)", "najm setup terminal"),
        ("fish/conf.d/najm.fish", "fish setup", "najm setup terminal"),
        ("nvim/init.lua", "Neovim setup", "najm setup nvim"),
        ("strata/overrides.toml", "Strata look", "najm setup strata"),
        ("yazi/init.lua", "Yazi look", "najm setup yazi"),
        ("mpv/input.conf", "mpv setup", "najm setup mpv"),
    ] {
        if config_dir().join(path).exists() {
            t.ok(name);
        } else {
            println!("  \x1b[2m·\x1b[0m {name} not set up \x1b[2m(optional: {fix})\x1b[0m");
        }
    }

    if have("quickshell") {
        head("Stability");
        let crashes = home().join(".cache/quickshell/crashes");
        let week = SystemTime::now().checked_sub(Duration::from_secs(7 * 86400)).unwrap_or(SystemTime::UNIX_EPOCH);
        let mut recent = 0;
        let mut pipewire = 0;
        if let Ok(entries) = std::fs::read_dir(&crashes) {
            for e in entries.flatten() {
                let report = if e.path().is_dir() { e.path().join("report.txt") } else { e.path() };
                if report.file_name().and_then(|n| n.to_str()) != Some("report.txt") {
                    continue;
                }
                let fresh = std::fs::metadata(&report).and_then(|m| m.modified()).map(|m| m > week).unwrap_or(false);
                if !fresh {
                    continue;
                }
                recent += 1;
                if std::fs::read_to_string(&report).map(|s| s.contains("pw_proxy_destroy")).unwrap_or(false) {
                    pipewire += 1;
                }
            }
        }
        if recent == 0 {
            t.ok("no Quickshell crashes this week");
        } else {
            t.warn(
                &format!(
                    "{recent} Quickshell crash{} this week{}",
                    if recent == 1 { "" } else { "es" },
                    if pipewire > 0 { format!(" ({pipewire} in its PipeWire code, a Quickshell bug)") } else { String::new() }
                ),
                "a newer Quickshell may fix it; reports are in ~/.cache/quickshell/crashes",
            );
        }
    }

    println!();
    if t.problems == 0 && t.warnings == 0 {
        println!("\x1b[1;32m✓ everything looks good\x1b[0m");
    } else {
        println!(
            "\x1b[1m{} problem{}, {} warning{}\x1b[0m",
            t.problems,
            if t.problems == 1 { "" } else { "s" },
            t.warnings,
            if t.warnings == 1 { "" } else { "s" }
        );
    }
    if t.problems > 0 {
        std::process::exit(1);
    }
    Ok(())
}
