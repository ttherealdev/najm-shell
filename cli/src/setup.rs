use crate::paths::shell_dir;
use anyhow::{Result, bail};
use std::path::{Path, PathBuf};
use std::process::Command;

fn config() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config"))
}
fn stamp() -> String {
    Command::new("date").arg("+%Y%m%d-%H%M%S").output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}

fn put(from: &Path, to: &Path) -> Result<()> {
    if std::fs::read_link(to).is_ok_and(|t| t.starts_with("/nix/store")) {
        println!("  · {} comes from your NixOS config: left as it is", to.display());
        return Ok(());
    }
    if let (Ok(a), Ok(b)) = (std::fs::read(from), std::fs::read(to)) {
        if a == b {
            return Ok(());
        }
        let bak = to.with_file_name(format!("{}.bak-{}", to.file_name().unwrap().to_string_lossy(), stamp()));
        std::fs::rename(to, &bak)?;
        println!("  kept your old {} as {}", to.display(), bak.display());
    }
    if let Some(d) = to.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::copy(from, to)?;
    println!("  ✓ {}", to.display());
    Ok(())
}
fn put_tree(from: &Path, to: &Path) -> Result<()> {
    for e in std::fs::read_dir(from)?.flatten() {
        let p = e.path();
        let t = to.join(e.file_name());
        if p.is_dir() {
            put_tree(&p, &t)?;
        } else {
            put(&p, &t)?;
        }
    }
    Ok(())
}

pub fn run(what: &str) -> Result<()> {
    let d = shell_dir().join("dotfiles");
    if !d.exists() {
        bail!("no dotfiles at {}", d.display());
    }
    let c = config();
    let terminal = || -> Result<()> {
        println!("Terminal");
        put(&d.join("kitty/kitty.conf"), &c.join("kitty/kitty.conf"))?;
        put(&d.join("fish/conf.d/najm.fish"), &c.join("fish/conf.d/najm.fish"))?;
        put(&d.join("starship.toml"), &c.join("starship.toml"))?;
        put(&d.join("fastfetch/config.jsonc"), &c.join("fastfetch/config.jsonc"))?;
        put(&d.join("fastfetch/logo.txt"), &c.join("fastfetch/logo.txt"))
    };
    let nvim = || -> Result<()> {
        println!("Neovim");
        put_tree(&d.join("nvim"), &c.join("nvim"))
    };
    let strata = || -> Result<()> {
        println!("Strata");
        put(&d.join("strata/overrides.toml"), &c.join("strata/overrides.toml"))
    };
    let yazi = || -> Result<()> {
        println!("Yazi");
        put_tree(&d.join("yazi"), &c.join("yazi"))
    };
    let mpv = || -> Result<()> {
        println!("mpv");
        let main = c.join("mpv/mpv.conf");
        if std::fs::read_to_string(&main).is_ok_and(|t| t.trim() == crate::theme::MPV_INCLUDE) {
            std::fs::remove_file(&main)?;
        }
        put_tree(&d.join("mpv"), &c.join("mpv"))
    };
    let telegram = || -> Result<()> {
        println!("Telegram");
        let f = crate::theme::telegram_file()?;
        println!("  ✓ {}", f.display());
        if crate::theme::telegram_open()? {
            println!("  Telegram is showing the najm theme now: press Apply, once.");
        } else {
            println!("  Telegram isn't installed. Later: open that file with Telegram and press Apply, once.");
        }
        println!("  From then on Telegram follows your wallpaper and dark / light by itself.");
        Ok(())
    };
    match what {
        "terminal" => terminal()?,
        "nvim" | "neovim" => nvim()?,
        "strata" => strata()?,
        "yazi" => yazi()?,
        "mpv" => mpv()?,
        "telegram" => telegram()?,
        "all" => {
            terminal()?;
            nvim()?;
            strata()?;
            yazi()?;
            mpv()?;
            if let Err(e) = telegram() {
                println!("  ! Telegram skipped: {e:#}");
            }
        }
        _ => bail!("najm setup terminal | nvim | strata | yazi | mpv | telegram | all"),
    }
    crate::theme::apply(None, None)
}
