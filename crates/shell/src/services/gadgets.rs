use super::{Helper, News, cli};
use crate::act::Act;
use crate::gadgets::{Do, Pad};
use najm_core::devices::Details;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub fn watch(args: &[&str], news: News) -> Option<Helper> {
    let mut h = Helper::start(Command::new(cli::program()).args(["devices", "watch", "--shell"]).args(args).stdout(Stdio::piped()))?;
    h.lines(move |line| match line.split_once(' ') {
        Some(("added", port)) => news.send(Act::Gadgets(Do::Plugged(port.into()))),
        Some(("changed", _)) => news.send(Act::Gadgets(Do::Changed)),
        Some(("show", port)) => news.send(Act::Gadgets(Do::Show(port.into()))),
        _ => true,
    });
    Some(h)
}

pub fn list(news: News) {
    std::thread::spawn(move || {
        let all: Vec<Details> = cli::ask(&["devices", "info"], None).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        news.send(Act::Gadgets(Do::List(all.into())));
    });
}

pub fn run(what: &'static str, port: String, news: News) {
    std::thread::spawn(move || {
        let said = Command::new(cli::program()).args(["devices", what, &port]).stdin(Stdio::null()).output();
        let answer = match said {
            Ok(o) if o.status.success() => Ok(()),
            Ok(o) => {
                let text = String::from_utf8_lossy(&o.stderr);
                Err(text.lines().next().unwrap_or("That didn't work").trim_start_matches("Error: ").to_string())
            }
            Err(e) => Err(e.to_string()),
        };
        news.send(Act::Gadgets(Do::Done(what, answer)));
    });
}

// NOTE: A controller without a cable isn't among the USB devices: 5 is the kernel's number for Bluetooth.
pub fn wireless_pad() -> Option<PathBuf> {
    let all = std::fs::read_dir("/sys/class/input").ok()?.flatten();
    let is_it = |p: &Path| std::fs::read_to_string(p.join("device/id/bustype")).is_ok_and(|b| b.trim() == "0005");
    let one = all.map(|e| e.path()).find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("js")) && is_it(p))?;
    Some(Path::new("/dev/input").join(one.file_name()?))
}

pub struct Ear(Arc<AtomicBool>);
impl Drop for Ear {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}
pub fn listen(at: &Path, sony: bool, news: News) -> Option<Ear> {
    let mut file = std::fs::File::open(at).inspect_err(|e| eprintln!("najm: {}: {e}", at.display())).ok()?;
    let on = Arc::new(AtomicBool::new(true));
    let going = on.clone();
    std::thread::spawn(move || {
        let (mut pad, mut told) = (Pad::default(), Instant::now());
        let wait = Timespec::try_from(Duration::from_millis(200)).ok();
        while going.load(Ordering::Acquire) {
            match poll(&mut [PollFd::new(&file, PollFlags::IN)], wait.as_ref()) {
                Ok(0) | Err(rustix::io::Errno::INTR) => continue,
                Ok(_) => {}
                Err(_) => return,
            }
            let mut b = [0u8; 8 * 32];
            let Ok(n @ 8..) = file.read(&mut b) else { return };
            b[..n].as_chunks::<8>().0.iter().for_each(|e| pad.hear(e, sony));
            // NOTE: A stick speaks a thousand times a second; the picture needs sixty.
            let pause = Duration::from_millis(15).saturating_sub(told.elapsed());
            std::thread::sleep(pause);
            told = Instant::now();
            if !news.send(Act::Gadgets(Do::Pad(pad.clone()))) {
                return;
            }
        }
    });
    Some(Ear(on))
}
