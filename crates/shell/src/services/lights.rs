use super::{Helper, cli};
use std::io::Write;
use std::process::{ChildStdin, Command, Stdio};

pub fn serve() -> Option<(Helper, ChildStdin)> {
    Helper::fed(Command::new(cli::program()).args(["rgb", "serve"]).stdout(Stdio::null()).stderr(Stdio::null()))
}
pub fn say(to: &mut ChildStdin, line: &str) {
    let _ = writeln!(to, "{line}");
}
