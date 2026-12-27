//! What najm looks after by itself: USB devices that come and go, and what another shell may have changed

use super::{Helper, cli};
use serde::Deserialize;
use std::process::{Command, Stdio};
use std::time::Duration;

/// The CLI listens to the kernel and sends the notifications; here it only runs or not
pub fn devices(args: &[&str]) -> Option<Helper> {
    Helper::start(Command::new(cli::program()).args(["devices", "watch"]).args(args).stdout(Stdio::null()))
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Report {
    repair: Option<Repair>,
    apps: Vec<String>,
    hyprland_replaced: bool,
    rivals: Vec<String>,
}
#[derive(Default, Deserialize)]
#[serde(default)]
struct Repair {
    status: String,
    restored: u32,
}

fn names(all: &[String]) -> String {
    match all {
        [rest @ .., last] if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => all.concat(),
    }
}
/// Titles and texts of what there is to say
fn news(r: &Report) -> Vec<(String, String)> {
    let mut out = vec![];
    let mut say = |title: String, text: String| out.push((title, text));
    if let Some(repair) = r.repair.as_ref().filter(|r| r.restored > 0) {
        let why = match repair.status.as_str() {
            "damaged" => "The settings file was damaged",
            "wiped" => "Something reset your settings",
            "missing" => "The settings file was gone",
            _ => "",
        };
        if !why.is_empty() {
            say("Your settings are back".into(), format!("{why}. najm put {} of them back.", repair.restored));
        }
    }
    if !r.apps.is_empty() {
        say("Colours are back".into(), format!("Another program had changed {}.", names(&r.apps)));
    }
    if !r.rivals.is_empty() {
        let are = if r.rivals.len() > 1 { "are" } else { "is" };
        say(format!("{} {are} running too", names(&r.rivals)), "It does part of najm's job, so the two can get in each other's way.".into());
    }
    out
}

/// Put back what another shell changed since najm last ran, and say so
pub fn look() {
    std::thread::spawn(|| {
        // let the desktop, and our own notifications, come up first
        std::thread::sleep(Duration::from_millis(1500));
        let Some(r) = cli::ask(&["guard"], None).and_then(|t| serde_json::from_str::<Report>(&t).ok()) else { return };
        for (title, text) in news(&r) {
            let _ = Command::new("notify-send").args(["-a", "najm", "--", &title, &text]).status();
        }
        if r.hyprland_replaced {
            let asks = ["-a", "najm", "-A", "back=Use najm's", "--", "Hyprland has another config", "Another shell put its own in place of najm's."];
            let answer = Command::new("notify-send").args(asks).output();
            if answer.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).trim() == "back") {
                cli::ask(&["hypr", "install"], None);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_was_put_back() {
        let r: Report = serde_json::from_str(r#"{"repair":{"status":"wiped","restored":3},"apps":["kitty","GTK","Qt"],"hyprlandReplaced":false,"rivals":["waybar"]}"#).unwrap();
        let all = news(&r);
        assert_eq!(all[0].1, "Something reset your settings. najm put 3 of them back.");
        assert_eq!(all[1].1, "Another program had changed kitty, GTK and Qt.");
        assert_eq!(all[2].0, "waybar is running too");
        assert!(news(&serde_json::from_str(r#"{"repair":{"status":"ok","restored":0}}"#).unwrap()).is_empty());
    }
}
