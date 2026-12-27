//! The part of najm with no screen: where files live, how settings are kept safe, how plugins work.
//! Both the `najm` command and the shell use it, so a rule only has to be right once.

pub mod config;
pub mod devices;
pub mod files;
pub mod paths;
pub mod plugins;
pub mod store;

#[cfg(test)]
mod testing {
    use std::path::PathBuf;
    use std::sync::{Mutex, MutexGuard};

    static ONE: Mutex<()> = Mutex::new(());

    /// A home folder of its own. Paths come from the environment, so tests holding one run one at a time.
    pub struct Home {
        pub path: PathBuf,
        _turn: MutexGuard<'static, ()>,
    }
    pub fn home() -> Home {
        let turn = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let path = std::env::temp_dir().join(format!("najm-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        for (k, sub) in [("HOME", ""), ("XDG_CONFIG_HOME", "c"), ("XDG_STATE_HOME", "s"), ("XDG_DATA_HOME", "d"), ("NAJM_SHELL", "n")] {
            unsafe { std::env::set_var(k, path.join(sub)) };
        }
        Home { path, _turn: turn }
    }
    impl Drop for Home {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }
}
