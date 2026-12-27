//! What some settings pages need to know, asked for when they open

use super::{News, cli};
use crate::act::Act;
use crate::prefs::Do;
use serde_json::{Value, json};
use najm_core::{files::read_json, paths};
use std::io::Write;
use std::process::{Command, Stdio};

fn from_cli(args: &[&str]) -> Value {
    cli::ask(args, None).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}
fn shell(script: &str) -> String {
    Command::new("sh").args(["-c", script]).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

fn learn(what: &str, with: &str) -> Value {
    match what {
        "apps" => from_cli(&["apps", "list"]),
        "monitors" => serde_json::from_str(&shell("hyprctl monitors all -j")).unwrap_or_default(),
        "presets" => from_cli(&["scheme", "--list-presets"]),
        "scheme" => {
            let s = read_json(&paths::state().join("scheme.json")).unwrap_or_default();
            json!({ "candidates": s["candidates"], "source": s["source"], "grey": s["grey"], "dark": s["dark"], "colors": s["colors"] })
        }
        "theme" => from_cli(&["theme", "status"]),
        "binds" => from_cli(&["hypr", "binds", "--json"]),
        "check" => {
            let all = Command::new(cli::program()).args(["hypr", "check"]).output().map(|o| [o.stdout, o.stderr].concat()).unwrap_or_default();
            let all = String::from_utf8_lossy(&all).into_owned();
            // colours of a terminal mean nothing here
            let mut clean = String::new();
            let mut rest = all.as_str();
            while let Some(i) = rest.find('\u{1b}') {
                clean.push_str(&rest[..i]);
                rest = rest[i..].find('m').map_or("", |m| &rest[i + m + 1..]);
            }
            clean.push_str(rest);
            let said: Vec<&str> = clean.lines().map(str::trim).filter(|l| ["✗", "!", "All good", "problem"].iter().any(|k| l.contains(k))).take(4).collect();
            json!(if said.is_empty() { "All good".into() } else { said.join("  ·  ") })
        }
        "plugins" => json!({ "list": from_cli(&["plugin", "list"]), "settings": read_json(&paths::config().join("plugin-settings.json")).unwrap_or_default() }),
        "nearby" => {
            let all = shell("bluetoothctl --timeout 8 scan on >/dev/null 2>&1; bluetoothctl devices; echo -; bluetoothctl devices Paired");
            let (all, mine) = all.split_once("\n-\n").unwrap_or((&all, ""));
            let one = |l: &str| {
                let (address, name) = l.strip_prefix("Device ")?.split_once(' ')?;
                // those without a name only have their address again
                (!mine.contains(address) && name.replace('-', ":") != address).then(|| json!({ "address": address, "name": name }))
            };
            json!(all.lines().filter_map(one).collect::<Vec<_>>())
        }
        "device" => {
            let info = shell(&format!("bluetoothctl info {}", with.chars().filter(|c| c.is_ascii_hexdigit() || *c == ':').collect::<String>()));
            let yes = |k: &str| info.contains(&format!("{k}: yes"));
            json!({ "address": with, "trusted": yes("Trusted"), "blocked": yes("Blocked") })
        }
        "rgb" => json!({ "devices": from_cli(&["rgb", "devices"])["devices"], "look": from_cli(&["rgb", "apply", "--dry", "--settings", with]) }),
        "fonts" => {
            let all = shell("fc-list :charset=1f600 family | sort -u");
            let mut all: Vec<&str> = all.lines().filter_map(|l| l.split(',').next()).map(str::trim).filter(|l| l.to_lowercase().contains("moji")).collect();
            // the usual one first
            all.sort_by_key(|f| (*f != "Noto Color Emoji", *f));
            json!(all)
        }
        "tablet" => {
            let state = shell("command -v sunshine >/dev/null || { echo missing; exit; }; systemctl --user is-active sunshine");
            let net = shell("ip -4 -o addr show scope global | awk '{print $2\" \"$4}'");
            let one = |l: &str| {
                let (dev, ip) = l.split_once(' ')?;
                let usb = ["usb", "rndis", "enx"].iter().any(|p| dev.starts_with(p)) || dev.starts_with("enp") && dev.contains('u');
                Some(format!("{} ({})", ip.split('/').next()?, if usb { "USB" } else { dev }))
            };
            json!({ "installed": state.trim() != "missing", "running": state.trim() == "active", "addresses": net.lines().filter_map(one).collect::<Vec<_>>() })
        }
        _ => Value::Null,
    }
}
pub fn ask(what: &'static str, with: String, news: News) {
    std::thread::spawn(move || news.send(Act::Prefs(Do::Fact(what, learn(what, &with).into()))));
}
/// Have the CLI do something, then look how it is now
pub fn after(args: Vec<String>, what: &'static str, news: News) {
    std::thread::spawn(move || {
        cli::ask(&args.iter().map(String::as_str).collect::<Vec<_>>(), None);
        news.send(Act::Prefs(Do::Fact(what, learn(what, "{}").into())));
    });
}
/// How a screen is set up, kept for the next time Hyprland starts (`hypr/najm/conf/monitors.lua` reads it)
pub fn keep_monitor(output: &str, how: Value) {
    let file = paths::config().join("monitors.json");
    let mut all = read_json(&file).filter(Value::is_object).unwrap_or_else(|| json!({}));
    all[output] = how;
    if let Err(e) = najm_core::files::write_json(&file, &all) {
        eprintln!("najm: {}: {e:#}", file.display());
    }
}
/// Any program; it may be told something nobody else should read, like a password
pub fn run(command: Vec<String>, secret: Option<String>, then: &'static str, with: String, news: News) {
    std::thread::spawn(move || {
        let Some((program, args)) = command.split_first() else { return };
        let child = Command::new(program).args(args).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn();
        let said = child.and_then(|mut c| {
            if let (Some(s), Some(mut to)) = (secret, c.stdin.take()) {
                let _ = writeln!(to, "{s}");
            }
            c.wait_with_output()
        });
        let trouble = match said {
            Ok(o) if o.status.success() => String::new(),
            Ok(o) => String::from_utf8_lossy(&o.stderr).trim().lines().last().unwrap_or("That didn't work").trim_start_matches("Error: ").to_string(),
            Err(e) => format!("{program}: {e}"),
        };
        news.send(Act::Prefs(Do::Trouble(trouble)));
        if !then.is_empty() {
            news.send(Act::Prefs(Do::Fact(then, learn(then, &with).into())));
        }
    });
}
/// Something with a plugin, and what came of it. `about` is what it was asked for: an id or a link.
pub fn plugin(args: Vec<String>, about: String, news: News) {
    std::thread::spawn(move || {
        let out = Command::new(cli::program()).arg("plugin").args(&args).stdin(Stdio::null()).output();
        let answer = match out {
            Ok(o) if o.status.success() => Ok(String::from_utf8_lossy(&o.stdout).trim().lines().last().unwrap_or_default().to_string()),
            Ok(o) => {
                let text = String::from_utf8_lossy(&o.stderr);
                let lines: Vec<&str> = text.lines().map(|l| l.trim().trim_start_matches("Error: ")).filter(|l| !l.is_empty() && *l != "Caused by:").collect();
                Err(if lines.is_empty() { "That didn't work".into() } else { lines.join(": ") })
            }
            Err(e) => Err(e.to_string()),
        };
        news.send(Act::Prefs(Do::Fact("plugins", learn("plugins", "").into())));
        news.send(Act::Prefs(Do::PluginDone(about, answer)));
    });
}
/// This app for that from now on; Hyprland's shortcuts start it too
pub fn use_app(role: String, id: String, terminal: String, news: News) {
    std::thread::spawn(move || {
        let said = Command::new(cli::program()).args(["apps", "set", &role, &id]).env("NAJM_TERMINAL", if terminal.is_empty() { "kitty" } else { &terminal }).output();
        if let Some(r) = said.ok().and_then(|o| serde_json::from_slice::<Value>(&o.stdout).ok()) {
            if ["terminal", "browser", "files", "editor"].contains(&role.as_str()) {
                let all = serde_json::Map::from_iter([(role.clone(), r["id"].clone()), (format!("{role}Cmd"), r["command"].clone())]);
                news.send(Act::Set("apps", all.into()));
                std::thread::sleep(std::time::Duration::from_millis(400));
                cli::ask(&["hypr", "reload"], None);
            }
        }
        news.send(Act::Prefs(Do::Fact("apps", learn("apps", "").into())));
    });
}
