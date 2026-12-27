use crate::paths::shell_dir;
use anyhow::{Context, Result};
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub fn rust_shell() -> PathBuf {
    shell_dir().join("crates/target/release/najm-shell")
}
fn rust() -> Option<PathBuf> {
    let shell = rust_shell();
    let on = Command::new(&shell).args(["ipc", "shell", "status"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
    on.is_ok_and(|s| s.success()).then_some(shell)
}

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
    let status = call(target, function).args(args).status().map_err(no_shell)?;
    std::process::exit(status.code().unwrap_or(1))
}

// NOTE: Neither shell answers, and there is no Quickshell to ask either.
fn no_shell(e: std::io::Error) -> anyhow::Error {
    if e.kind() == std::io::ErrorKind::NotFound { anyhow::anyhow!("najm isn't running. Start it with: najm run") } else { e.into() }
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

fn choice() -> PathBuf {
    najm_core::paths::state().join("shell")
}
pub fn choose(new: bool) -> Result<()> {
    if new && !rust_shell().is_file() {
        anyhow::bail!("the Rust shell isn't built yet: run {}/install.sh --update", shell_dir().display());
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
    // NOTE: Must run before anything reads the settings: another shell or a crash may have damaged them.
    match najm_core::store::check() {
        Ok(c) if c.restored > 0 => println!("config.json was {:?}: put {} settings back", c.status, c.restored),
        Ok(_) => {}
        Err(e) => eprintln!("najm: checking the settings: {e:#}"),
    }
    let new = !std::fs::read_to_string(choice()).is_ok_and(|c| c.trim() == "qml");
    if new && rust_shell().is_file() {
        detached(Command::new("setsid").arg(rust_shell()))?;
        if soon(|| rust().is_some()) {
            return Ok(());
        }
        eprintln!("najm: the Rust shell didn't come up, starting the QML one");
        let _ = Command::new("pkill").args(["-x", "najm-shell"]).status();
    }
    detached(Command::new("setsid").args(["quickshell", "-c"]).arg(shell_dir())).context("starting quickshell")
}
fn detached(c: &mut Command) -> Result<()> {
    c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
    Ok(())
}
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
    start()?;
    // NOTE: Hyprland doesn't see changes in najm's shortcuts by itself: they are data, not its config.
    if crate::hypr::installed() {
        crate::hypr::hyprctl(&["reload"]);
    }
    Ok(())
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
    // NOTE: When this file is itself the one in ~/.local/bin, replacing it by a link would delete it.
    if link.is_symlink() || link != me {
        if link.symlink_metadata().is_ok() {
            std::fs::remove_file(&link)?;
        }
        std::os::unix::fs::symlink(&me, &link)?;
    }
    println!("  \x1b[32m✓\x1b[0m {} is {}", link.display(), me.display());
    let on_path = std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d == bin));
    if on_path {
        println!("  \x1b[32m✓\x1b[0m try it: najm help");
    } else {
        println!("  \x1b[33m!\x1b[0m {} isn't on your PATH yet. For fish: fish_add_path ~/.local/bin", bin.display());
        println!("    For bash or zsh, in ~/.bashrc or ~/.zshrc: export PATH=\"$HOME/.local/bin:$PATH\"");
    }
    Ok(())
}

pub fn kill() -> Result<()> {
    if let Some(shell) = rust() {
        Command::new(shell).args(["ipc", "shell", "quit"]).stdout(Stdio::null()).status()?;
        return Ok(());
    }
    match Command::new("qs").arg("-c").arg(shell_dir()).arg("kill").status() {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}
