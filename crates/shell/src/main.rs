// NOTE: `services/` send changes as `Act`s, `app` holds the state and takes them one at a time, the rest
// turns state into elements.

mod act;
mod app;
mod bar;
mod battery;
mod calculator;
mod capture;
mod clip;
mod clock;
mod controls;
mod emoji;
mod frame;
mod gadgets;
mod icons;
mod launcher;
mod lock;
mod machine;
mod monitor;
mod notifs;
mod osd;
mod overview;
mod outside;
mod panel;
mod player;
mod plugins;
mod prefs;
mod quick;
mod services;
mod theme;
mod wallpaper;
mod widgets;
mod winmenu;

const INNER: &str = "NAJM_SHELL_INNER";

// NOTE: The outer process only watches the shell and starts it again if it dies, locked if it was locked.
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
        if deaths.len() >= 5 {
            // NOTE: Giving up while the screen is locked would leave nobody to open it again.
            anyhow::ensure!(lock::was_locked(), "the shell keeps dying ({end}); giving up");
            std::thread::sleep(std::time::Duration::from_secs(5));
        }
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
    // NOTE: Safe: nothing else runs yet that could read the environment.
    unsafe { std::env::remove_var(INNER) };
    unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) };
    // NOTE: A decoded wallpaper is tens of megabytes: freed memory goes back to the system, not to the
    // allocator.
    #[cfg(target_env = "gnu")]
    unsafe {
        libc::mallopt(libc::M_MMAP_THRESHOLD, 1 << 20);
    }
    // NOTE: A full disk or a file that can't be read is no reason to have no shell.
    let settings = najm_core::store::check().map(|c| c.value).unwrap_or_else(|e| {
        eprintln!("najm: checking the settings: {e:#}");
        najm_core::store::read().unwrap_or_else(|_| najm_core::config::defaults())
    });
    let app = app::Shell::new(&settings);
    najm_ui::window::run(app, services::start)
}
