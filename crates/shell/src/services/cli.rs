//! The `najm` command does the heavy and the stored things; this runs it

use najm_core::paths;
use std::io::Write;
use std::process::{Command, Stdio};

pub fn program() -> std::path::PathBuf {
    let own = paths::shell_dir().join("cli/target/release/najm");
    if own.is_file() { own } else { "najm".into() }
}

/// Run it and wait. What it printed, or nothing if it failed.
pub fn ask(args: &[&str], input: Option<&str>) -> Option<String> {
    let mut child = Command::new(program())
        .args(args)
        .stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .ok()?;
    if let (Some(text), Some(mut pipe)) = (input, child.stdin.take()) {
        let _ = pipe.write_all(text.as_bytes());
    }
    let out = child.wait_with_output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Run it in the background
pub fn tell(args: &[&str]) {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    std::thread::spawn(move || ask(&args.iter().map(String::as_str).collect::<Vec<_>>(), None));
}
