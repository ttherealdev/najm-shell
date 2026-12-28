mod apps;
mod capture;
mod cli;
mod color;
mod config;
mod db;
mod devices;
mod doctor;
mod fuzzy;
mod gif;
mod guard;
mod help;
mod hypr;
mod keyboard;
mod paths;
mod plugin;
mod put;
mod rgb;
mod setup;
mod shell;
mod store;
mod sys;
mod theme;
mod wall;
mod weather;

use anyhow::Result;
use clap::Parser;
use cli::{AppsCmd, ClipCmd, ConfigCmd, DevicesCmd, PluginCmd, HyprCmd, KeyboardCmd, NotifCmd, RgbCmd, SysCmd, ThemeCmd};
use cli::{Cli, Cmd, DbCmd, RecCmd, ShotCmd, ShotFlags, WallCmd};

fn shot_opts(f: &ShotFlags) -> capture::ShotOpts {
    capture::ShotOpts { copy: !f.no_copy, save: !f.no_save, edit: f.edit, dir: f.dir.clone(), format: f.format.clone(), quality: f.quality }
}

fn main() -> Result<()> {
    use clap::error::ErrorKind::{DisplayHelp, DisplayHelpOnMissingArgumentOrSubcommand};
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) if matches!(e.kind(), DisplayHelp | DisplayHelpOnMissingArgumentOrSubcommand) => {
            return help::show(&std::env::args().skip(1).collect::<Vec<_>>());
        }
        Err(e) => e.exit(),
    };
    match cli.cmd {
        Cmd::Scheme(args) => color::run(args),
        Cmd::Wall { cmd: WallCmd::List { dirs, size } } => wall::list(&dirs, size),
        Cmd::Db { cmd } => match cmd {
            DbCmd::RecentAdd { id } => db::recent_add(&id),
            DbCmd::RecentList { limit } => db::recent_list(limit),
            DbCmd::RecentForget { id } => db::recent_forget(&id),
            DbCmd::Get { key } => db::kv_get(&key),
            DbCmd::Set { key, value } => db::kv_set(&key, &value),
        },
        Cmd::Sys { cmd } => match cmd {
            SysCmd::Stream { interval, procs } => sys::stream(interval, procs),
            SysCmd::Kill { pids, force, signal } => sys::kill(&pids, force, signal),
        },
        Cmd::Rgb { cmd } => match cmd {
            RgbCmd::Devices => rgb::devices(),
            RgbCmd::Apply { dry, settings } => rgb::apply(dry, settings),
            RgbCmd::Serve => rgb::serve(),
            RgbCmd::Off => rgb::off(),
        },
        Cmd::Theme { cmd } => match cmd {
            ThemeCmd::Apply { only, skip } => theme::apply(only, skip),
            ThemeCmd::Remove { app } => theme::remove(&app),
            ThemeCmd::Status => theme::status(),
        },
        Cmd::Apps { cmd } => match cmd {
            AppsCmd::List => apps::list(),
            AppsCmd::Set { role, id } => apps::set(&role, &id),
        },
        Cmd::Setup { what } => setup::run(&what),
        Cmd::Overview => shell::ipc("overview", "toggle", &[]),
        Cmd::Calc { sum } if sum.is_empty() => shell::ipc("calculator", "toggle", &[]),
        Cmd::Calc { sum } => {
            use najm_core::calc::{convert, evaluate, format};
            let sum = sum.join(" ");
            let answer = convert(&sum).map(|(v, u)| format!("{} {u}", format(v, true))).or_else(|| evaluate(&sum).map(|v| format(v, true)));
            println!("{}", answer.ok_or_else(|| anyhow::anyhow!("that isn't a sum: {sum}"))?);
            Ok(())
        }
        Cmd::Monitor => shell::ipc("monitor", "toggle", &[]),
        Cmd::Doctor => doctor::run_doctor(),
        Cmd::Plugin { cmd } => match cmd {
            PluginCmd::List => plugin::list(),
            PluginCmd::Install { target } => plugin::install(&target),
            PluginCmd::Uninstall { id, keep_data } => plugin::uninstall(&id, keep_data),
            PluginCmd::Update { id } => plugin::update(id),
            PluginCmd::Check => plugin::check(),
            PluginCmd::Enable { id } => plugin::enable(&id, true),
            PluginCmd::Disable { id } => plugin::enable(&id, false),
            PluginCmd::Deps { id } => plugin::deps(&id),
        },
        Cmd::Config { cmd } => match cmd {
            ConfigCmd::Get { key } => config::get(key),
            ConfigCmd::Set { key, value } => config::set(&key, &value),
            ConfigCmd::Path => config::path(),
            ConfigCmd::Check => config::check(),
            ConfigCmd::History => config::history(),
            ConfigCmd::Restore { version } => config::restore(version),
            ConfigCmd::Snapshot => najm_core::store::snapshot(),
        },
        Cmd::Guard { dry_run } => guard::run(dry_run),
        Cmd::Devices { cmd } => match cmd {
            DevicesCmd::List => devices::list(),
            DevicesCmd::Info => devices::info(),
            DevicesCmd::Open { port } => devices::open_at(&port),
            DevicesCmd::Eject { port } => devices::eject_at(&port),
            DevicesCmd::Show => shell::ipc("launcher", "toggle", &[]),
            DevicesCmd::Watch { no_removed, no_inputs, shell } => devices::watch(!no_removed, !no_inputs, shell),
        },
        Cmd::Gif { how, url, id, mp4, title } => gif::run(&how, &url, id, mp4, title),
        Cmd::Weather { refresh, guess } => {
            if guess {
                weather::guess()
            } else {
                weather::run(refresh)
            }
        }
        Cmd::Keyboard { cmd } => match cmd {
            KeyboardCmd::List => keyboard::list(),
        },
        Cmd::Hypr { cmd } => match cmd {
            HyprCmd::Install { copy } => hypr::install(copy),
            HyprCmd::Uninstall => hypr::uninstall(),
            HyprCmd::Status => hypr::status(),
            HyprCmd::Check => hypr::check(),
            HyprCmd::Reload => hypr::reload(),
            HyprCmd::Binds { json } => hypr::binds(json),
            HyprCmd::Bind { id, keys, reset } => hypr::bind(&id, &keys, reset),
            HyprCmd::Edit => hypr::edit(),
            HyprCmd::Backup => hypr::backup().map(|p| println!("{}", p.display())),
            HyprCmd::Path => {
                println!("{}", hypr::project().display());
                Ok(())
            }
        },
        Cmd::Notif { cmd } => match cmd {
            NotifCmd::Add => store::notif_add(),
            NotifCmd::List { limit } => store::notif_list(limit),
            NotifCmd::Rm { id } => store::notif_rm(id),
            NotifCmd::Read { which } => store::notif_read(&which),
            NotifCmd::Clear { app } => store::notif_clear(app),
        },
        Cmd::Clip { cmd } => match cmd {
            ClipCmd::Store { max } => store::clip_store(max),
            ClipCmd::List { limit } => store::clip_list(limit),
            ClipCmd::Copy { id } => store::clip_copy(id),
            ClipCmd::Get { id } => store::clip_get(id),
            ClipCmd::Rm { id } => store::clip_rm(id),
            ClipCmd::Pin { id } => store::clip_pin(id),
            ClipCmd::Clear => store::clip_clear(),
        },
        Cmd::Fuzzy { query, limit, json } => fuzzy::run(&query, limit, json),
        Cmd::Ipc { target, function, args } => shell::ipc(&target, &function, &args),
        Cmd::Shot { cmd } => match cmd.unwrap_or(ShotCmd::Open) {
            ShotCmd::Open => shell::ipc("screenshot", "open", &[]),
            ShotCmd::Region => shell::ipc("screenshot", "region", &[]),
            ShotCmd::Window => shell::ipc("screenshot", "window", &[]),
            ShotCmd::Screen => shell::ipc("screenshot", "screen", &[]),
            ShotCmd::Now => shell::ipc("screenshot", "now", &[]),
            ShotCmd::Freeze { output, cursor } => capture::freeze(&output, cursor),
            ShotCmd::Crop { x, y, w, h, scale, flags } => capture::crop(x, y, w, h, scale, &shot_opts(&flags)),
            ShotCmd::Full { output, cursor, flags } => capture::full(&output, cursor, &shot_opts(&flags)),
        },
        Cmd::Rec { cmd } => match cmd {
            RecCmd::Path { dir, container } => capture::rec_path(&dir, &container),
            RecCmd::Done { path, copy } => capture::rec_done(&path, copy),
        },
        Cmd::Record { action } => {
            let a = action.unwrap_or_else(|| "toggle".into());
            let f = match a.as_str() {
                "quick" | "screen" => "screen",
                "region" | "window" | "open" => "open",
                other => other,
            };
            shell::ipc("record", f, &[])
        }
        Cmd::Shell { action, daemon: _ } => match action.as_deref().unwrap_or("start") {
            "start" => shell::start(),
            "restart" => shell::restart(),
            "kill" | "stop" => shell::kill(),
            "status" => shell::status(),
            other => anyhow::bail!("unknown: najm shell {other} (start, restart, kill, status)"),
        },
        Cmd::Volume { action, value } => match action.as_str() {
            "set" => shell::ipc("volume", "set", &[value.unwrap_or(50).to_string()]),
            a => shell::ipc("volume", a, &[]),
        },
        Cmd::Media { action } => shell::ipc(
            "media",
            match action.as_str() {
                "toggle" | "play" | "pause" => "playPause",
                "prev" | "previous" => "previous",
                a => a,
            },
            &[],
        ),
        Cmd::Eq { what } => match what.as_deref() {
            None | Some("toggle") => shell::ipc("eq", "toggle", &[]),
            Some(w @ ("on" | "off")) => shell::ipc("eq", w, &[]),
            Some(preset) => shell::ipc("eq", "preset", &[preset.to_string()]),
        },
        Cmd::Player { action } => shell::ipc("media", if action.as_deref() == Some("lyrics") { "lyrics" } else { "toggle" }, &[]),
        Cmd::Launcher { text } => {
            if text.is_empty() {
                shell::ipc("launcher", "toggle", &[])
            } else {
                shell::ipc("launcher", "search", &[text.join(" ")])
            }
        }
        Cmd::Settings { page } => match page {
            Some(p) => shell::ipc("settings", "open", &[p]),
            None => shell::ipc("settings", "toggle", &[]),
        },
        Cmd::Lock { preview } => shell::ipc("lock", if preview { "preview" } else { "lock" }, &[]),
        Cmd::Caffeine { action } => shell::ipc("caffeine", action.as_deref().unwrap_or("toggle"), &[]),
        Cmd::Game { action } => shell::ipc("game", action.as_deref().unwrap_or("toggle"), &[]),
        Cmd::Wallpaper { action, file } => match file {
            Some(f) => shell::ipc("wallpaper", &action, &[f]),
            None => shell::ipc("wallpaper", &action, &[]),
        },
        Cmd::Install => shell::install(),
        Cmd::Run { rust, qml } => {
            if rust || qml {
                shell::choose(rust)?;
            }
            shell::start()
        }
        Cmd::Kill => shell::kill(),
    }
}
