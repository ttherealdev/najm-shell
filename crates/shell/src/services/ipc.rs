//! How `najm …` commands and shortcuts reach the running shell: a socket that takes one line of JSON,
//! `["target", "function", "argument", …]`, and answers with text

use super::News;
use crate::act::Act;
use anyhow::{Context, Result, bail};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

fn path() -> Result<PathBuf> {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").context("no XDG_RUNTIME_DIR")?;
    // one shell per session: a second Hyprland on another terminal has its own
    let session = std::env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| "wayland-0".into());
    Ok(PathBuf::from(dir).join(format!("najm-{}.sock", session.replace('/', "_"))))
}

/// The other side: ask a running shell
pub fn call(args: &[String]) -> Result<String> {
    let mut s = UnixStream::connect(path()?).context("the shell isn't running")?;
    writeln!(s, "{}", serde_json::to_string(args)?)?;
    let mut answer = String::new();
    s.read_to_string(&mut answer)?;
    match answer.strip_prefix("error: ") {
        Some(e) => bail!("{}", e.trim()),
        None => Ok(answer),
    }
}

pub fn watch(news: News) {
    let Ok(at) = path() else { return };
    if UnixStream::connect(&at).is_err() {
        let _ = std::fs::remove_file(&at);
    }
    let listener = match UnixListener::bind(&at) {
        Ok(l) => l,
        Err(e) => return eprintln!("najm: commands can't reach the shell: {e}"),
    };
    for s in listener.incoming().flatten() {
        let _ = answer(s, &news);
    }
}

fn answer(mut s: UnixStream, news: &News) -> Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(1)))?;
    let mut line = String::new();
    BufReader::new(&s).read_line(&mut line)?;
    let words: Vec<String> = serde_json::from_str(&line)?;
    let (tx, rx) = mpsc::channel();
    news.send(Act::Ipc(words.into(), tx));
    let said = rx.recv_timeout(Duration::from_secs(2)).unwrap_or_else(|_| "error: the shell didn't answer".into());
    s.write_all(said.as_bytes())?;
    Ok(())
}
