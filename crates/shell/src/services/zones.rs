//! The time zone, for the settings

use super::News;
use crate::act::Act;
use crate::prefs::Do;
use std::process::Command;

fn read_zones() -> Option<Do> {
    let ask = |args: &[&str]| Some(String::from_utf8_lossy(&Command::new("timedatectl").args(args).output().ok()?.stdout).trim().to_string());
    let all = ask(&["list-timezones"])?.lines().map(String::from).collect();
    Some(Do::Zones(ask(&["show", "-p", "Timezone", "--value"])?, all))
}
pub fn ask(news: News) {
    std::thread::spawn(move || read_zones().map(|d| news.send(Act::Prefs(d))));
}
/// Only root may, so a small terminal asks for the password
pub fn set(zone: String, news: News) {
    std::thread::spawn(move || {
        const SCRIPT: &str = r#"echo "Time zone → $1"; sudo timedatectl set-timezone "$1" && echo "Done." || { echo "Failed."; sleep 3; }; sleep 0.8"#;
        let how = ["--class", "najm-auth", "-o", "initial_window_width=60c", "-o", "initial_window_height=8c", "--title", "Set the time zone", "sh", "-c", SCRIPT, "sh", &zone];
        let _ = Command::new("kitty").args(how).status();
        read_zones().map(|d| news.send(Act::Prefs(d)))
    });
}
