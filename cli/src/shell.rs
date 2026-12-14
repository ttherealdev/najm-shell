use crate::paths::shell_dir;
use anyhow::{Context, Result};
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub fn ipc(target: &str, function: &str, args: &[String]) -> Result<()> {
    let status = Command::new("qs").arg("-c").arg(shell_dir()).args(["ipc", "call", target, function]).args(args).status()?;
    std::process::exit(status.code().unwrap_or(1))
}

pub fn running() -> bool {
    Command::new("qs")
        .arg("-c")
        .arg(shell_dir())
        .args(["ipc", "show"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn start() -> Result<()> {
    if running() {
        return Ok(());
    }
    Command::new("setsid")
        .args(["quickshell", "-c"])
        .arg(shell_dir())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("starting quickshell")?;
    Ok(())
}

pub fn restart() -> Result<()> {
    kill()?;
    for _ in 0..30 {
        if !running() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    start()
}

pub fn status() -> Result<()> {
    let on = running();
    println!("{}", if on { "running" } else { "stopped" });
    std::process::exit(if on { 0 } else { 1 })
}

pub fn install() -> Result<()> {
    let me = std::env::current_exe()?.canonicalize()?;
    let bin = PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/bin");
    std::fs::create_dir_all(&bin)?;
    let link = bin.join("najm");
    if link.exists() || link.is_symlink() {
        std::fs::remove_file(&link)?;
    }
    std::os::unix::fs::symlink(&me, &link)?;
    println!("{} → {}", link.display(), me.display());
    Ok(())
}

pub fn kill() -> Result<()> {
    Command::new("qs").arg("-c").arg(shell_dir()).arg("kill").status()?;
    Ok(())
}
