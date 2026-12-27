//! Plugins are programs of their own. They hear and say JSON, a line each: see docs/plugins.md.

use super::{Helper, News, cli};
use crate::act::Act;
use crate::plugins::Do;
use najm_core::files::read_json;
use najm_core::paths;
use najm_core::plugins::{self, Program};
use serde_json::{Value, json};
use std::fs::File;
use std::io::{ErrorKind, Write};
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::process::{ChildStdin, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub fn list(news: News) {
    std::thread::spawn(move || news.send(Act::Plugin(Do::List(plugins::programs().into()))));
}
pub fn keep(id: String, key: String, value: Value) {
    std::thread::spawn(move || {
        if let Err(e) = plugins::set(&id, &key, value) {
            eprintln!("najm: {id}: {e:#}");
        }
    });
}

fn log(id: &str) -> PathBuf {
    paths::state().join("plugins").join(format!("{id}.log"))
}
/// The last thing it complained about
pub fn last_words(id: &str) -> String {
    let all = std::fs::read(log(id)).unwrap_or_default();
    let end = String::from_utf8_lossy(&all[all.len().saturating_sub(2000)..]).into_owned();
    end.trim().lines().last().unwrap_or_default().chars().take(200).collect()
}
pub fn colours() -> Value {
    read_json(&paths::state().join("scheme.json")).map_or(Value::Null, |s| s["colors"].clone())
}

pub struct Line {
    program: Option<Helper>,
    to: ChildStdin,
}
impl Line {
    /// Start it. `run` comes back with everything it says, to tell it from one before.
    pub fn open(p: &Program, run: u32, news: News) -> Result<Self, String> {
        let _ = std::fs::create_dir_all(&p.data);
        let heard = File::create(log(&p.id)).map_or(Stdio::null(), Stdio::from);
        let own = p.dir.join(&p.command[0]);
        let mut c = Command::new(if own.is_file() { own } else { p.command[0].clone().into() });
        c.args(&p.command[1..]).current_dir(&p.dir).stdout(Stdio::piped()).stderr(heard);
        c.env("NAJM", cli::program()).env("NAJM_PLUGIN", &p.id).env("NAJM_PLUGIN_DIR", &p.dir).env("NAJM_PLUGIN_DATA", &p.data);
        let (mut program, to) = Helper::fed(&mut c).ok_or_else(|| format!("{} can't be started", p.command[0]))?;
        let (id, end) = (p.id.clone(), (p.id.clone(), news.clone()));
        let pace = Mutex::new((Instant::now(), 0));
        let each = move |line: String| {
            // One that never stops talking has to wait: what it says piles up on its side, not on ours
            if let Ok(mut p) = pace.lock() {
                if p.0.elapsed() > Duration::from_secs(1) {
                    *p = (Instant::now(), 0);
                }
                p.1 += 1;
                if p.1 > 60 {
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
            match serde_json::from_str::<Value>(&line) {
                Ok(v) => news.send(Act::Plugin(Do::Said(id.clone(), run, v.into()))),
                Err(_) if line.trim().is_empty() => true,
                Err(e) => {
                    eprintln!("najm: {id} said something that isn't JSON: {e}");
                    true
                }
            }
        };
        program.lines_then(each, move || {
            end.1.send(Act::Plugin(Do::Gone(end.0, run)));
        });
        // SAFETY: plain calls on a pipe that is ours
        unsafe {
            let fd = to.as_raw_fd();
            libc::fcntl(fd, libc::F_SETFL, libc::fcntl(fd, libc::F_GETFL) | libc::O_NONBLOCK);
        }
        Ok(Self { program: Some(program), to })
    }
    pub fn say(&mut self, v: &Value) {
        // The shell never waits for a plugin. One whose pipe is full hasn't listened for a long time: it hangs.
        let deaf = self.to.write_all(format!("{v}\n").as_bytes()).is_err_and(|e| e.kind() == ErrorKind::WouldBlock);
        if let Some(p) = self.program.as_ref().filter(|_| deaf) {
            p.signal(libc::SIGKILL);
        }
        // if it is gone, we hear of that soon
    }
    /// How it ended: whether it was all right. It has a moment to do so, its output closed already.
    pub fn ended_well(mut self) -> bool {
        self.program.take().is_some_and(Helper::ended_well)
    }
}
impl Drop for Line {
    fn drop(&mut self) {
        if let Some(p) = self.program.take() {
            let _ = writeln!(self.to, "{}", json!({ "type": "bye" }));
            p.end_gently();
        }
    }
}
