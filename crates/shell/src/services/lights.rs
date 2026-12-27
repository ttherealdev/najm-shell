//! The lights of the keyboard, the memory…: `najm rgb serve` keeps the line to OpenRGB open

use super::{Helper, cli};
use std::io::Write;
use std::process::{ChildStdin, Command, Stdio};

pub fn serve() -> Option<(Helper, ChildStdin)> {
    Helper::fed(Command::new(cli::program()).args(["rgb", "serve"]).stdout(Stdio::null()).stderr(Stdio::null()))
}
pub fn say(to: &mut ChildStdin, line: &str) {
    // if it is gone, it is started again the next time somebody looks
    let _ = writeln!(to, "{line}");
}
