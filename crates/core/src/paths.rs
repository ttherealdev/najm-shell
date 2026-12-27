use std::path::{Path, PathBuf};

fn xdg(var: &str, fallback: &str) -> PathBuf {
    std::env::var_os(var).filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| home().join(fallback))
}

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}
/// `~/.config`
pub fn config_home() -> PathBuf {
    xdg("XDG_CONFIG_HOME", ".config")
}
/// `~/.config/najm`: files the user owns and may edit
pub fn config() -> PathBuf {
    config_home().join("najm")
}
/// `~/.local/state/najm`: what najm remembers by itself
pub fn state() -> PathBuf {
    xdg("XDG_STATE_HOME", ".local/state").join("najm")
}
/// `~/.local/share/najm`: things that were installed
pub fn data() -> PathBuf {
    xdg("XDG_DATA_HOME", ".local/share").join("najm")
}
pub fn cache() -> PathBuf {
    xdg("XDG_CACHE_HOME", ".cache").join("najm")
}

/// The folder najm itself lives in (the git checkout)
pub fn shell_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("NAJM_SHELL") {
        return PathBuf::from(d);
    }
    let here = std::env::current_exe().ok();
    here.iter().flat_map(|exe| exe.ancestors()).find(|d| d.join("plugins/catalog.json").is_file()).map_or_else(|| home().join("najm"), Path::to_path_buf)
}

/// `~/x` to a real path
pub fn expand(path: &str) -> PathBuf {
    path.strip_prefix("~/").map_or_else(|| PathBuf::from(path), |rest| home().join(rest))
}
