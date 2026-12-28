pub mod apps;
pub mod audio;
pub mod awake;
pub mod capture;
pub mod cava;
pub mod cli;
pub mod clip;
pub mod emoji;
pub mod eq;
pub mod facts;
pub mod files;
pub mod gadgets;
pub mod gifs;
pub mod guard;
pub mod hypr;
pub mod ipc;
pub mod lights;
pub mod links;
pub mod logind;
pub mod lyrics;
pub mod media;
pub mod notifs;
pub mod pam;
pub mod plugins;
pub mod screen;
pub mod search;
pub mod stored;
pub mod system;
pub mod tablet;
pub mod walls;
pub mod tray;
pub mod weather;
pub mod zones;

use crate::act::Act;
use jiff::Zoned;
use najm_ui::window::Sender;
use std::io::{BufRead, BufReader, Read};
use std::os::unix::process::CommandExt;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::time::Duration;

#[derive(Clone)]
pub struct News(Sender<Act>);
impl News {
    pub fn send(&self, act: Act) -> bool {
        self.0.send(act).is_ok()
    }
}

pub fn start(to: Sender<Act>) {
    let news = News(to);
    news.send(Act::News(news.clone()));
    news.send(Act::Tick(0));
    for service in [files::watch, hypr::watch, links::watch, audio::watch, screen::watch, notifs::watch, media::watch, logind::watch, tray::watch, ipc::watch] {
        let news = news.clone();
        std::thread::spawn(move || service(news));
    }
}

pub fn until_next(now: &Zoned, seconds: bool) -> Duration {
    let within = now.subsec_nanosecond() as u64 / 1_000_000;
    let ms = if seconds { 1000 - within } else { 60_000 - (now.second() as u64 * 1000 + within) };
    Duration::from_millis(ms + 5)
}

// NOTE: Only start one from the main thread: the child ends when the thread that started it does.
pub struct Helper(Child);
impl Drop for Helper {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
impl Helper {
    pub fn start(c: &mut Command) -> Option<Self> {
        Self::spawn(c.stdin(Stdio::null()).stderr(Stdio::null()))
    }
    pub fn fed(c: &mut Command) -> Option<(Self, ChildStdin)> {
        let mut h = Self::spawn(c.stdin(Stdio::piped()))?;
        let to = h.0.stdin.take()?;
        Some((h, to))
    }
    fn spawn(c: &mut Command) -> Option<Self> {
        // NOTE: Safe: prctl may be called between fork and exec.
        unsafe {
            c.pre_exec(|| {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
                Ok(())
            });
        }
        c.spawn().inspect_err(|e| eprintln!("najm: {}: {e}", c.get_program().to_string_lossy())).ok().map(Self)
    }
    pub fn alive(&mut self) -> bool {
        matches!(self.0.try_wait(), Ok(None))
    }
    pub fn signal(&self, what: i32) {
        // NOTE: Safe: a plain system call; the process is ours and not waited for yet.
        unsafe { libc::kill(self.0.id() as i32, what) };
    }
    pub fn ended_well(mut self) -> bool {
        for _ in 0..20 {
            match self.0.try_wait() {
                Ok(None) => std::thread::sleep(Duration::from_millis(10)),
                Ok(Some(s)) => return s.success(),
                Err(_) => return false,
            }
        }
        false
    }
    pub fn end_gently(mut self) {
        self.signal(libc::SIGTERM);
        std::thread::spawn(move || {
            for _ in 0..20 {
                if !self.alive() {
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        });
    }
    pub fn lines(&mut self, each: impl Fn(String) -> bool + Send + 'static) {
        self.lines_then(each, || ());
    }
    pub fn lines_then(&mut self, each: impl Fn(String) -> bool + Send + 'static, end: impl FnOnce() + Send + 'static) {
        const LONGEST: u64 = 4 << 20;
        let Some(out) = self.0.stdout.take() else { return };
        std::thread::spawn(move || {
            let (mut out, mut line) = (BufReader::new(out), vec![]);
            while (&mut out).take(LONGEST).read_until(b'\n', &mut line).is_ok_and(|n| n > 0) && line.len() < LONGEST as usize {
                let text = String::from_utf8_lossy(&line).trim_end_matches(['\n', '\r']).to_string();
                if !each(text) {
                    break;
                }
                line.clear();
            }
            end();
        });
    }
}

pub fn launch(command: &[&str]) {
    if let Some((program, args)) = command.split_first() {
        let child = Command::new(program).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
        if let Ok(mut child) = child {
            std::thread::spawn(move || child.wait());
        }
    }
}
