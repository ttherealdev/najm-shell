//! What was copied. The CLI keeps it; a watcher hands it everything new.

use super::{Helper, News, cli};
use crate::act::Act;
use crate::clip::Do;
use serde::Deserialize;
use std::process::{Command, Stdio};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Kind {
    #[default]
    Text,
    Link,
    Image,
    Code,
    Colour,
    File,
}
impl Kind {
    fn named(s: &str) -> Self {
        match s {
            "link" => Self::Link,
            "image" => Self::Image,
            "code" => Self::Code,
            "color" => Self::Colour,
            "path" => Self::File,
            _ => Self::Text,
        }
    }
}
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Entry {
    pub id: i64,
    #[serde(rename = "type", deserialize_with = "kind")]
    pub kind: Kind,
    /// Its beginning, if it is long
    pub text: String,
    pub chars: usize,
    pub lines: usize,
    pub path: String,
    pub w: u32,
    pub h: u32,
    pub bytes: u64,
    pub time: i64,
    pub pinned: bool,
}
fn kind<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Kind, D::Error> {
    Ok(Kind::named(&String::deserialize(d)?))
}

/// The watcher that keeps what is copied
pub fn keep(most: u32) -> Option<Helper> {
    Helper::start(Command::new("wl-paste").arg("--watch").arg(cli::program()).args(["clip", "store", "--max", &most.to_string()]).stdout(Stdio::null()))
}

pub fn list(most: u32, news: News) {
    std::thread::spawn(move || {
        let limit = (most + 50).to_string();
        if let Some(all) = cli::ask(&["clip", "list", "--limit", &limit], None).and_then(|t| serde_json::from_str::<Vec<Entry>>(&t).ok()) {
            news.send(Act::Clip(Do::List(all.into())));
        }
    });
}
/// All of a long one
pub fn whole(id: i64, news: News) {
    std::thread::spawn(move || {
        if let Some(t) = cli::ask(&["clip", "get", &id.to_string()], None) {
            news.send(Act::Clip(Do::Whole(id, t)));
        }
    });
}
/// Do something to it, then look what there is now
pub fn change(args: Vec<String>, news: News) {
    std::thread::spawn(move || {
        cli::ask(&args.iter().map(String::as_str).collect::<Vec<_>>(), None);
        news.send(Act::Clip(Do::Again));
    });
}
