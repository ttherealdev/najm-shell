use super::News;
use crate::act::Act;
use crate::prefs::Do;
use std::process::Command;

// NOTE: The list comes from the time zone files, not from systemd: it is there on every system.
fn cities() -> Vec<String> {
    let mut all: Vec<String> = jiff::tz::db().available().map(|z| z.to_string()).filter(|z| z.contains('/') && !["Etc/", "posix/", "right/", "SystemV/", "US/"].iter().any(|p| z.starts_with(p))).collect();
    all.sort();
    all
}
fn read_zones() -> Option<Do> {
    let said = Command::new("timedatectl").args(["show", "-p", "Timezone", "--value"]).output();
    let said = said.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    let here = if said.is_empty() { jiff::tz::TimeZone::system().iana_name().unwrap_or("UTC").to_string() } else { said };
    Some(Do::Zones(here, cities()))
}
pub fn ask(news: News) {
    std::thread::spawn(move || read_zones().map(|d| news.send(Act::Prefs(d))));
}
pub fn set(zone: String, news: News) {
    std::thread::spawn(move || {
        const SCRIPT: &str = r#"echo "Time zone → $1"; sudo timedatectl set-timezone "$1" && echo "Done." || { echo "Failed."; sleep 3; }; sleep 0.8"#;
        let how = ["--class", "najm-auth", "-o", "initial_window_width=60c", "-o", "initial_window_height=8c", "--title", "Set the time zone", "sh", "-c", SCRIPT, "sh", &zone];
        let _ = Command::new("kitty").args(how).status();
        read_zones().map(|d| news.send(Act::Prefs(d)))
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn knows_the_cities() {
        let all = super::cities();
        assert!(["Africa/Cairo", "America/New_York", "Asia/Tokyo"].iter().all(|z| all.iter().any(|a| a == z)));
        assert!(!all.iter().any(|z| z.starts_with("Etc/")));
    }
}
