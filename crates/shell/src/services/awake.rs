//! Caffeine: while this is held, the computer doesn't fall asleep by itself

use std::process::{ChildStdin, Command, Stdio};

/// Let go of it by dropping it
pub struct Awake(#[allow(dead_code)] ChildStdin);

/// Idle only, so a Sleep that somebody chooses still works. `cat` waits on our end of the pipe: when the shell goes,
/// however it goes, the lock goes too.
pub fn hold() -> Option<Awake> {
    let args = ["--what=idle", "--who=najm", "--why=Caffeine", "--mode=block", "cat"];
    let mut child = Command::new("systemd-inhibit").args(args).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok()?;
    let pipe = child.stdin.take()?;
    std::thread::spawn(move || child.wait());
    Some(Awake(pipe))
}
