// NOTE: Theme writers must give the same output for the same colours: `would_change` relies on it to see
// what others changed.

use anyhow::Result;
use najm_core::files::write_if_changed;
use std::cell::Cell;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Write,
    Look { changed: bool },
}
thread_local!(static MODE: Cell<Mode> = const { Cell::new(Mode::Write) });

pub fn looking(differs: impl FnOnce() -> bool) -> bool {
    let Mode::Look { changed } = MODE.get() else { return false };
    MODE.set(Mode::Look { changed: changed || differs() });
    true
}

pub fn would_change(writer: impl FnOnce() -> Result<()>) -> Result<bool> {
    MODE.set(Mode::Look { changed: false });
    let done = writer();
    let mode = MODE.replace(Mode::Write);
    done.map(|()| mode == Mode::Look { changed: true })
}

pub fn put(path: &Path, bytes: &[u8]) -> Result<()> {
    if looking(|| std::fs::read(path).map_or(true, |now| now != bytes)) {
        return Ok(());
    }
    write_if_changed(path, bytes).map(drop)
}

pub fn poke(program: &str, args: &[&str]) {
    if !looking(|| false) {
        let _ = Command::new(program).args(args).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
}

pub fn dconf(key: &str, value: &str) {
    let now = || Command::new("dconf").args(["read", key]).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    if !looking(|| now().is_ok_and(|v| v != value)) {
        poke("dconf", &["write", key, value]);
    }
}
