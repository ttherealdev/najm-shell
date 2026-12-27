//! A tablet as a second screen: a screen without a monitor, sent to it by Sunshine

use super::{News, hypr};
use crate::act::Act;
use najm_core::config::Tablet as Settings;
use std::process::{Command, Stdio};

pub const OUTPUT: &str = "NAJM-TABLET";

/// Sunshine reads which screen to send when it starts, so: the screen first, then Sunshine.
/// najm's three lines are rewritten; anything else set in Sunshine stays.
const START: &str = r#"
set -e
command -v sunshine >/dev/null || { echo "Sunshine isn't installed (NixOS: services.sunshine.enable)"; exit 3; }
mkdir -p "$(dirname "$1")"; touch "$1"
sed -i '/^\s*\(capture\|output_name\|sunshine_name\)\s*=/d' "$1"
printf 'capture = wlr\noutput_name = %s\nsunshine_name = %s\n' "$2" "$(cat /proc/sys/kernel/hostname)" >> "$1"
hyprctl monitors all -j | grep -q '"name": "'"$2"'"' || hyprctl output create headless "$2" >/dev/null
hyprctl eval "$3" >/dev/null
systemctl --user restart sunshine
"#;
const STOP: &str = r#"systemctl --user stop sunshine; hyprctl output remove "$1" >/dev/null 2>&1; true"#;

/// Beside the main screen (x, y, width, height), on the side the settings say
fn place(s: &Settings, main: (i32, i32, i32, i32)) -> (i32, i32) {
    let (x, y, w, h) = main;
    let own = ((s.width as f64 / s.scale).round() as i32, (s.height as f64 / s.scale).round() as i32);
    match s.side.as_str() {
        "left" => (x - own.0, y),
        "above" => (x, y - own.1),
        "below" => (x, y + h),
        _ => (x + w, y),
    }
}

fn screen(s: &Settings, desk: &hypr::Desk) -> String {
    let main = desk.outputs.iter().find(|o| o.name != OUTPUT).map_or((0, 0, 1920, 1080), |o| o.area);
    let (x, y) = place(s, main);
    format!(
        "hl.monitor({{ output = \"{OUTPUT}\", mode = \"{}x{}@{}\", position = \"{x}x{y}\", scale = {:.4} }})",
        s.width, s.height, s.refresh, s.scale
    )
}
/// It is on and something about it changed
pub fn apply(s: &Settings, desk: &hypr::Desk) {
    hypr::configure(screen(s, desk), String::new());
}

pub fn switch(on: bool, s: &Settings, desk: &hypr::Desk, news: News) {
    let lua = screen(s, desk);
    let conf = najm_core::paths::config_home().join("sunshine/sunshine.conf");
    std::thread::spawn(move || {
        let mut c = Command::new("sh");
        if on {
            c.args(["-c", START, "sh"]).arg(conf).args([OUTPUT, &lua]);
        } else {
            c.args(["-c", STOP, "sh", OUTPUT]);
        }
        let said = c.stdin(Stdio::null()).output();
        let error = match said {
            Ok(o) if o.status.success() => String::new(),
            Ok(o) => {
                let all = [o.stdout, o.stderr].concat();
                String::from_utf8_lossy(&all).lines().rfind(|l| !l.trim().is_empty()).unwrap_or("That didn't work").to_string()
            }
            Err(e) => e.to_string(),
        };
        news.send(Act::Tablet(error));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stands_beside_the_main_screen() {
        let s = |side: &str| Settings { width: 1920, height: 1200, scale: 1.25, side: side.into(), ..Default::default() };
        let main = (100, 0, 2560, 1440);
        let at = ["right", "left", "above", "below"].map(|side| place(&s(side), main));
        assert_eq!(at, [(2660, 0), (-1436, 0), (100, -960), (100, 1440)]);
    }
}
