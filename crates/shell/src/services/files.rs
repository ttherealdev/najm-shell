//! The settings and the colours, as files somebody else may write

use super::News;
use crate::act::Act;
use crate::theme::Palette;
use najm_core::{config::Config, files::read_json, paths, store};
use rustix::fs::inotify::{self, CreateFlags, WatchFlags};
use serde_json::Value;
use std::mem::MaybeUninit;
use std::sync::Arc;

fn scheme() -> std::path::PathBuf {
    paths::state().join("scheme.json")
}
pub fn palette() -> Palette {
    Palette::read(&read_json(&scheme()).unwrap_or(Value::Null))
}

/// What the colours were made from
pub fn scheme_tag() -> String {
    read_json(&scheme()).and_then(|s| Some(s["tag"].as_str()?.to_string())).unwrap_or_default()
}

pub fn watch(news: News) {
    if let Err(e) = follow(&news) {
        eprintln!("najm: watching the settings: {e}");
    }
}

fn follow(news: &News) -> rustix::io::Result<()> {
    let fd = inotify::init(CreateFlags::CLOEXEC)?;
    // The folders, not the files: a file that is replaced is a new one, and a watch on the old one hears nothing
    let done = WatchFlags::CLOSE_WRITE | WatchFlags::MOVED_TO;
    let settings = inotify::add_watch(&fd, paths::config(), done)?;
    let state = inotify::add_watch(&fd, paths::state(), done)?;
    // Plugins come, go and are replaced as folders
    let _ = std::fs::create_dir_all(najm_core::plugins::dir());
    let plugins = inotify::add_watch(&fd, najm_core::plugins::dir(), WatchFlags::MOVED_TO | WatchFlags::MOVED_FROM | WatchFlags::DELETE | WatchFlags::CREATE).ok();
    let mut buf = [MaybeUninit::uninit(); 4096];
    let mut events = inotify::Reader::new(&fd, &mut buf);
    let (mut last_settings, mut last_palette) = (None, Some(palette()));
    loop {
        let e = events.next()?;
        let name = e.file_name().and_then(|n| n.to_str().ok()).unwrap_or_default();
        if e.wd() == settings && name == "config.json" {
            // Halfway through being written it isn't JSON yet; there will be another event
            let Some(v) = read_json(&store::file()) else { continue };
            let new = Config::from_value(&v);
            if last_settings.as_ref() != Some(&new) {
                last_settings = Some(new.clone());
                news.send(Act::Settings(Arc::new(new)));
            }
        } else if Some(e.wd()) == plugins && !name.starts_with('.') || e.wd() == settings && matches!(name, "plugins.json" | "plugin-settings.json") {
            news.send(Act::Plugin(crate::plugins::Do::Refresh));
        } else if e.wd() == state && name == "scheme.json" && last_palette != Some(palette()) {
            last_palette = Some(palette());
            news.send(Act::Palette(Arc::new(palette())));
        }
    }
}
