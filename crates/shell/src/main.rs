//! najm's shell.
//!
//! * `services/` each own one source of data and send what changes as an [`act::Act`];
//! * [`app`] is the state: it takes acts, one at a time, and says which windows there are;
//! * `bar/`, … turn the state into elements. They never talk to the outside.

mod act;
mod app;
mod bar;
mod capture;
mod clip;
mod clock;
mod controls;
mod emoji;
mod frame;
mod icons;
mod launcher;
mod lock;
mod machine;
mod monitor;
mod notifs;
mod osd;
mod outside;
mod panel;
mod player;
mod plugins;
mod prefs;
mod quick;
mod services;
mod theme;
mod wallpaper;
mod winmenu;
mod widgets;

/// Set for the process that is the shell; the one without it only watches over that one
const INNER: &str = "NAJM_SHELL_INNER";

/// Start the shell, and start it again if it dies. If that happens while the session is locked, the new one takes over
/// the lock, so a mistake in here never leaves somebody in front of a screen they can't unlock.
fn watch_over() -> anyhow::Result<()> {
    let mut deaths: Vec<std::time::Instant> = vec![];
    loop {
        let mut shell = std::process::Command::new(std::env::current_exe()?);
        shell.args(std::env::args_os().skip(1)).env(INNER, "1");
        let end = shell.status()?;
        if end.success() {
            return Ok(());
        }
        deaths.retain(|d| d.elapsed().as_secs() < 60);
        deaths.push(std::time::Instant::now());
        anyhow::ensure!(deaths.len() < 5, "the shell keeps dying ({end}); giving up");
        eprintln!("najm: the shell died ({end}); starting it again");
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "ipc") {
        print!("{}", services::ipc::call(&args[1..])?);
        return Ok(());
    }
    if args.first().is_some_and(|a| a == "password") {
        return services::pam::rehearse();
    }
    if std::env::var_os(INNER).is_none() {
        return watch_over();
    }
    // SAFETY: nothing else runs yet that could read the environment
    unsafe { std::env::remove_var(INNER) };
    // Go when the one that watches goes
    unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) };
    // A decoded wallpaper is tens of megabytes. Freed, it goes back to the system, not into the allocator's pockets.
    #[cfg(target_env = "gnu")]
    unsafe {
        libc::mallopt(libc::M_MMAP_THRESHOLD, 1 << 20);
    }
    let settings = najm_core::store::check()?;
    let app = app::Shell::new(&settings.value);
    najm_ui::window::run(app, services::start)
}
