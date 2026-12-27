//! Pictures of the screen (the CLI takes them) and films of it (gpu-screen-recorder)

use super::{Helper, News, cli};
use crate::act::Act;
use crate::capture::{Do, Scene, Spot};
use najm_core::config::{Record, Shot};
use najm_core::paths;
use serde_json::Value;
use std::process::{Command, Stdio};

/// Which windows are where on the monitor in use
pub fn scene() -> Option<Scene> {
    let ask = |what: &str| -> Option<Vec<Value>> { serde_json::from_slice(&Command::new("hyprctl").args(["-j", what]).output().ok()?.stdout).ok() };
    let (monitors, clients) = (ask("monitors")?, ask("clients").unwrap_or_default());
    let m = monitors.iter().find(|m| m["focused"] == true).or(monitors.first())?;
    let n = |v: &Value| v.as_f64().unwrap_or(0.0) as f32;
    let scale = if n(&m["scale"]) > 0.0 { n(&m["scale"]) } else { 1.0 };
    let shown = [&m["activeWorkspace"]["id"], &m["specialWorkspace"]["id"]].map(|v| v.as_i64().unwrap_or(0));
    let here = |c: &&Value| c["mapped"] != false && c["hidden"] != true && c["workspace"]["id"].as_i64().is_some_and(|w| w != 0 && shown.contains(&w));
    let mut all: Vec<&Value> = clients.iter().filter(here).collect();
    // what covers the others first
    all.sort_by_key(|c| (c["fullscreen"].as_i64().unwrap_or(0) == 0, c["focusHistoryID"].as_i64().unwrap_or(0)));
    let spot = |c: &Value| Spot { x: n(&c["at"][0]) - n(&m["x"]), y: n(&c["at"][1]) - n(&m["y"]), w: n(&c["size"][0]), h: n(&c["size"][1]) };
    let turned = m["transform"].as_i64().unwrap_or(0) % 2 == 1;
    let (w, h) = (n(&m["width"]) / scale, n(&m["height"]) / scale);
    Some(Scene {
        output: m["name"].as_str().unwrap_or_default().into(),
        scale,
        at: (n(&m["x"]), n(&m["y"])),
        size: if turned { (h, w) } else { (w, h) },
        windows: all.into_iter().map(|c| (spot(c), c["title"].as_str().unwrap_or_default().to_string())).collect(),
    })
}

fn freeze(output: &str, cursor: bool) -> Option<String> {
    let mut args = vec!["shot", "freeze", output];
    args.extend(cursor.then_some("--cursor"));
    cli::ask(&args, None).map(|p| p.trim().to_string()).filter(|p| !p.is_empty())
}
pub fn prepare(still: bool, cursor: bool, news: News) {
    std::thread::spawn(move || {
        let Some(s) = scene() else { return };
        let picture = if still { freeze(&s.output, cursor) } else { None };
        news.send(Act::Capture(Do::Ready(s.into(), picture)));
    });
}

fn flags(s: &Shot) -> Vec<String> {
    let mut f: Vec<String> = [(!s.copy, "--no-copy"), (!s.save, "--no-save"), (s.edit, "--edit")].iter().filter(|p| p.0).map(|p| p.1.into()).collect();
    if !s.dir.is_empty() {
        f.extend(["--dir".into(), s.dir.clone()]);
    }
    f.extend(["--format".into(), s.format.clone(), "--quality".into(), s.quality.to_string()]);
    f
}
/// By then our own windows are off the screen, also where the compositor moves them out slowly
const GONE: std::time::Duration = std::time::Duration::from_millis(500);

/// Of a part of the screen, or of all of it
pub fn shoot(s: Shot, output: String, part: Option<(Spot, f32)>, frozen: bool) {
    std::thread::spawn(move || {
        let mut args: Vec<String> = match part {
            Some((p, scale)) => {
                if !frozen {
                    std::thread::sleep(GONE);
                    if freeze(&output, s.cursor).is_none() {
                        return;
                    }
                }
                let numbers = [p.x, p.y, p.w, p.h, scale].map(|v| v.to_string());
                ["shot", "crop"].map(String::from).into_iter().chain(numbers).collect()
            }
            None => {
                if s.delay > 0 {
                    std::thread::sleep(GONE);
                }
                ["shot", "full", &output].into_iter().chain(s.cursor.then_some("--cursor")).map(String::from).collect()
            }
        };
        args.extend(flags(&s));
        cli::ask(&args.iter().map(String::as_str).collect::<Vec<_>>(), None);
    });
}

fn arguments(r: &Record) -> Vec<String> {
    let mut a: Vec<String> = ["-v", "no", "-c", &r.container, "-k", &r.codec, "-ac", if r.container == "mp4" { "aac" } else { "opus" }, "-f", &r.fps.to_string(), "-q", &r.quality].map(String::from).into();
    a.extend(["-cursor".into(), if r.cursor { "yes" } else { "no" }.into()]);
    let sound: Vec<&str> = [(r.desktop, "default_output"), (r.mic, "default_input")].iter().filter(|s| s.0).map(|s| s.1).collect();
    if !sound.is_empty() {
        a.extend(["-a".into(), sound.join("|")]);
    }
    a
}
/// `target` is an output, or "640x480+10+20"
pub fn record(r: Record, target: String, news: News) {
    std::thread::spawn(move || {
        std::thread::sleep(GONE);
        let mut name = vec!["rec", "path", "--container", &r.container];
        if !r.dir.is_empty() {
            name.extend(["--dir", &r.dir]);
        }
        let Some(file) = cli::ask(&name, None).map(|p| p.trim().to_string()).filter(|p| !p.is_empty()) else {
            news.send(Act::Capture(Do::Ended));
            return;
        };
        let place = if target.contains('+') { vec!["-w", "region", "-region", &target] } else { vec!["-w", &target] };
        let child = Command::new("gpu-screen-recorder").args(place).args(arguments(&r)).args(["-o", &file]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn();
        let out = child.map(|c| {
            news.send(Act::Capture(Do::Started(c.id())));
            c.wait_with_output()
        });
        news.send(Act::Capture(Do::Ended));
        let failed = match out {
            Ok(Ok(o)) if o.status.success() || std::fs::metadata(&file).is_ok_and(|m| m.len() > 0) => None,
            Ok(Ok(o)) => {
                let said = String::from_utf8_lossy(&o.stderr);
                let rights = said.contains("cap_sys_admin") || said.contains("kms server died");
                Some(if rights { "gsr-kms-server needs its capability: programs.gpu-screen-recorder.enable = true; in NixOS".into() } else { said.trim().lines().last().unwrap_or("gpu-screen-recorder stopped").to_string() })
            }
            Ok(Err(e)) | Err(e) => Some(format!("gpu-screen-recorder: {e}")),
        };
        match failed {
            Some(why) => super::launch(&["notify-send", "-a", "najm", "-u", "critical", "--", "Recording failed", &why]),
            None if r.copy => cli::tell(&["rec", "done", &file, "--copy"]),
            None => cli::tell(&["rec", "done", &file]),
        }
    });
}
/// Films all the time and keeps only the last seconds, until somebody wants them
pub fn replay(r: &Record, output: &str) -> Option<Helper> {
    let dir = if r.dir.is_empty() { paths::home().join("Videos/Recordings") } else { r.dir.clone().into() }.join("Replays");
    std::fs::create_dir_all(&dir).ok()?;
    let seconds = r.replay_secs.max(5).to_string();
    let mut h = Helper::start(Command::new("gpu-screen-recorder").args(["-w", output, "-r", &seconds]).args(arguments(r)).arg("-o").arg(&dir).stdout(Stdio::piped()))?;
    h.lines(|line| {
        // it says where it put one
        if [".mp4", ".mkv", ".webm"].iter().any(|e| line.trim().ends_with(e)) {
            cli::tell(&["rec", "done", line.trim()]);
        }
        true
    });
    Some(h)
}

/// Stop it, or pause it and let it go on
pub fn signal(pid: u32, pause: bool) {
    // SAFETY: a plain system call; the process is our own child, which isn't gone before `Ended`
    unsafe { libc::kill(pid as i32, if pause { libc::SIGUSR2 } else { libc::SIGINT }) };
}
