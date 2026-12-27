use crate::paths::shell_dir;
use anyhow::{Context, Result};
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub fn rust_shell() -> PathBuf {
    shell_dir().join("crates/target/release/najm-shell")
}
/// The Rust shell, if that is the one that runs
fn rust() -> Option<PathBuf> {
    let shell = rust_shell();
    let on = Command::new(&shell).args(["ipc", "shell", "status"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
    on.is_ok_and(|s| s.success()).then_some(shell)
}

/// Something to tell whichever shell runs
pub fn call(target: &str, function: &str) -> Command {
    let mut c;
    if let Some(shell) = rust() {
        c = Command::new(shell);
        c.arg("ipc");
    } else {
        c = Command::new("qs");
        c.arg("-c").arg(shell_dir()).args(["ipc", "call"]);
    }
    c.args([target, function]);
    c
}
pub fn ipc(target: &str, function: &str, args: &[String]) -> Result<()> {
    let status = call(target, function).args(args).status()?;
    std::process::exit(status.code().unwrap_or(1))
}

pub fn running() -> bool {
    rust().is_some() || qml_running()
}
fn qml_running() -> bool {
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

/// Which one `najm run` starts is remembered here
fn choice() -> PathBuf {
    najm_core::paths::state().join("shell")
}
/// From now on it is the Rust shell, or the QML one. The other stops.
pub fn choose(new: bool) -> Result<()> {
    if new && !rust_shell().is_file() {
        anyhow::bail!("the Rust shell isn't built yet: cd {}/crates && nix-shell shell.nix --run \"cargo build --release\"", shell_dir().display());
    }
    std::fs::create_dir_all(najm_core::paths::state())?;
    std::fs::write(choice(), if new { "rust\n" } else { "qml\n" })?;
    if running() && rust().is_some() != new {
        stop()?;
    }
    Ok(())
}

pub fn start() -> Result<()> {
    if running() {
        return Ok(());
    }
    // Before anything reads the settings: another shell, or a crash, may have left them damaged or reset
    let checked = najm_core::store::check()?;
    if checked.restored > 0 {
        println!("config.json was {:?}: put {} settings back", checked.status, checked.restored);
    }
    // the Rust one, unless the other was asked for
    let new = !std::fs::read_to_string(choice()).is_ok_and(|c| c.trim() == "qml");
    if new && rust_shell().is_file() {
        detached(Command::new("setsid").arg(rust_shell()))?;
        if soon(|| rust().is_some()) {
            return Ok(());
        }
        // Better the old one than none
        eprintln!("najm: the Rust shell didn't come up, starting the QML one");
        let _ = Command::new("pkill").args(["-x", "najm-shell"]).status();
    }
    detached(Command::new("setsid").args(["quickshell", "-c"]).arg(shell_dir())).context("starting quickshell")
}
fn detached(c: &mut Command) -> Result<()> {
    c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
    Ok(())
}
/// Whether it is so within a few seconds
fn soon(yes: impl Fn() -> bool) -> bool {
    (0..40).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(100));
        yes()
    })
}
fn stop() -> Result<()> {
    kill()?;
    soon(|| !running());
    Ok(())
}

pub fn restart() -> Result<()> {
    stop()?;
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
    if let Some(shell) = rust() {
        Command::new(shell).args(["ipc", "shell", "quit"]).stdout(Stdio::null()).status()?;
        return Ok(());
    }
    Command::new("qs").arg("-c").arg(shell_dir()).arg("kill").status()?;
    Ok(())
}
