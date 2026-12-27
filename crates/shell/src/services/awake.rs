use std::process::{ChildStdin, Command, Stdio};

pub struct Awake(#[allow(dead_code)] ChildStdin);

// NOTE: Blocks idle only, so choosing Sleep still works. `cat` waits on our pipe, so the lock goes when
// the shell does.
pub fn hold() -> Option<Awake> {
    let args = ["--what=idle", "--who=najm", "--why=Caffeine", "--mode=block", "cat"];
    let mut child = Command::new("systemd-inhibit").args(args).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok()?;
    let pipe = child.stdin.take()?;
    std::thread::spawn(move || child.wait());
    Some(Awake(pipe))
}
