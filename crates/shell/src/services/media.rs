//! What plays: every player that speaks MPRIS, its picture and the colours in it

use super::{News, cli};
use crate::act::Act;
use crate::theme::Palette;
use futures_channel::mpsc::{UnboundedSender, unbounded};
use futures_util::StreamExt;
use futures_util::future::{Either, select};
use najm_core::{files::read_json, paths};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, OnceLock};
use std::time::Instant;
use zbus::zvariant::{OwnedValue, Value};
use zbus::{Connection, MatchRule, MessageStream, message::Type};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Loop {
    #[default]
    None,
    List,
    Track,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    /// Its name on the bus
    pub bus: String,
    pub identity: String,
    pub desktop: String,
    pub playing: bool,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub art: String,
    pub url: String,
    /// Seconds; 0 is unknown
    pub length: f64,
    track: String,
    pub can_seek: bool,
    pub can_next: bool,
    pub can_previous: bool,
    can_control: bool,
    pub shuffle: Option<bool>,
    pub repeat: Option<Loop>,
    pub volume: Option<f32>,
    /// Where it was, and when that was
    position: f64,
    at: Instant,
    rate: f64,
}

const BROWSERS: [&str; 12] = ["firefox", "zen", "librewolf", "floorp", "chromium", "chrome", "brave", "vivaldi", "edge", "opera", "thorium", "helium"];

impl Player {
    /// Where it is now
    pub fn position(&self) -> f64 {
        let gone = if self.playing { self.at.elapsed().as_secs_f64() * self.rate } else { 0.0 };
        let now = (self.position + gone).max(0.0);
        if self.length > 0.0 { now.min(self.length) } else { now }
    }
    pub fn progress(&self) -> f32 {
        if self.length > 0.0 { (self.position() / self.length).clamp(0.0, 1.0) as f32 } else { 0.0 }
    }
    pub fn is_browser(&self) -> bool {
        let who = format!("{} {} {}", self.desktop, self.identity, self.bus).to_lowercase();
        BROWSERS.iter().any(|b| who.contains(b))
    }
    pub fn is_youtube(&self) -> bool {
        let host = self.url.split("//").nth(1).unwrap_or("").split('/').next().unwrap_or("");
        ["youtube.com", "youtu.be"].iter().any(|y| host == *y || host.ends_with(&format!(".{y}")))
    }
    pub fn name(&self, apps: &[Arc<super::apps::App>]) -> String {
        if self.is_youtube() {
            return if self.url.contains("music.youtube.com") { "YouTube Music" } else { "YouTube" }.into();
        }
        let app = apps.iter().find(|a| a.id == self.desktop && !self.desktop.is_empty());
        app.map(|a| a.name.clone()).or(Some(self.identity.clone()).filter(|i| !i.is_empty())).unwrap_or_else(|| "Player".into())
    }
    pub fn glyph(&self) -> &'static str {
        if self.is_youtube() { "smart_display" } else if self.is_browser() { "web" } else { "music_note" }
    }
    /// Another track, or another player
    pub fn key(&self) -> String {
        format!("{}|{}|{}", self.bus, self.title, self.artist)
    }
    /// It is somewhere else now: until the player says so itself
    pub fn moved(&mut self, to: f64) {
        (self.position, self.at) = (to, Instant::now());
    }
}

/// "1:02:03" or "2:03"
pub fn time(s: f64) -> String {
    let s = if s.is_finite() { s.max(0.0) as u64 } else { 0 };
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

// ── The bus ─────────────────────────────────────────────────────────────

const PREFIX: &str = "org.mpris.MediaPlayer2.";
const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
type Props = HashMap<String, OwnedValue>;

#[derive(Clone, Debug)]
pub enum Do {
    Toggle,
    Next,
    Previous,
    /// Seconds from the start
    Seek(f64),
    Shuffle(bool),
    Repeat(Loop),
    Volume(f32),
    /// Ask where it is: some players only say so when asked
    Look,
}
static ORDERS: OnceLock<UnboundedSender<(Player, Do)>> = OnceLock::new();
pub fn ask(p: &Player, d: Do) {
    if let Some(o) = ORDERS.get() {
        let _ = o.unbounded_send((p.clone(), d));
    }
}

fn get<T: TryFrom<OwnedValue>>(p: &Props, name: &str) -> Option<T> {
    T::try_from(p.get(name)?.try_clone().ok()?).ok()
}
/// Players disagree about which kind of number a number is
fn number(p: &Props, name: &str) -> Option<f64> {
    match &**p.get(name)? {
        Value::F64(v) => Some(*v),
        Value::I64(v) => Some(*v as f64),
        Value::U64(v) => Some(*v as f64),
        Value::I32(v) => Some(*v as f64),
        Value::U32(v) => Some(*v as f64),
        _ => None,
    }
}

async fn look(bus: &Connection, name: &str) -> Option<Player> {
    let all = async |interface: &str| {
        let m = bus.call_method(Some(name), PATH, Some(PROPERTIES), "GetAll", &interface).await.ok()?;
        m.body().deserialize::<Props>().ok()
    };
    let (p, about) = (all(PLAYER).await?, all("org.mpris.MediaPlayer2").await.unwrap_or_default());
    let text = |p: &Props, k: &str| get::<String>(p, k).unwrap_or_default();
    let yes = |k: &str| get::<bool>(&p, k).unwrap_or(false);
    let meta: Props = get(&p, "Metadata").unwrap_or_default();
    let artists: Vec<String> = get(&meta, "xesam:artist").unwrap_or_default();
    let track = get::<zbus::zvariant::OwnedObjectPath>(&meta, "mpris:trackid").map(|t| t.to_string());
    Some(Player {
        bus: name.into(),
        identity: text(&about, "Identity"),
        desktop: text(&about, "DesktopEntry"),
        playing: text(&p, "PlaybackStatus") == "Playing",
        title: text(&meta, "xesam:title"),
        artist: artists.into_iter().filter(|a| !a.is_empty()).collect::<Vec<_>>().join(", "),
        album: text(&meta, "xesam:album"),
        art: text(&meta, "mpris:artUrl"),
        url: text(&meta, "xesam:url"),
        length: number(&meta, "mpris:length").unwrap_or(0.0).max(0.0) / 1e6,
        track: track.unwrap_or_else(|| text(&meta, "mpris:trackid")),
        can_seek: yes("CanSeek"),
        can_next: yes("CanGoNext"),
        can_previous: yes("CanGoPrevious"),
        can_control: yes("CanControl"),
        shuffle: get(&p, "Shuffle").filter(|_| yes("CanControl")),
        repeat: get::<String>(&p, "LoopStatus").filter(|_| yes("CanControl")).map(|l| match l.as_str() {
            "Playlist" => Loop::List,
            "Track" => Loop::Track,
            _ => Loop::None,
        }),
        volume: number(&p, "Volume").filter(|_| yes("CanControl")).map(|v| v as f32),
        position: number(&p, "Position").unwrap_or(0.0) / 1e6,
        at: Instant::now(),
        rate: number(&p, "Rate").filter(|r| *r > 0.0).unwrap_or(1.0),
    })
}

async fn carry_out(bus: &Connection, p: &Player, d: &Do) -> zbus::Result<()> {
    let call = |name: &'static str| bus.call_method(Some(p.bus.as_str()), PATH, Some(PLAYER), name, &());
    let set = async |name: &str, v: Value<'_>| bus.call_method(Some(p.bus.as_str()), PATH, Some(PROPERTIES), "Set", &(PLAYER, name, v)).await;
    match d {
        Do::Toggle => call("PlayPause").await?,
        Do::Next => call("Next").await?,
        Do::Previous => call("Previous").await?,
        Do::Seek(to) => {
            // A place needs the track's name; without one it can only go forwards and back
            let (now, to) = ((p.position() * 1e6) as i64, (to * 1e6) as i64);
            match zbus::zvariant::ObjectPath::try_from(p.track.as_str()) {
                Ok(track) => bus.call_method(Some(p.bus.as_str()), PATH, Some(PLAYER), "SetPosition", &(track, to)).await?,
                Err(_) => bus.call_method(Some(p.bus.as_str()), PATH, Some(PLAYER), "Seek", &(to - now)).await?,
            }
        }
        Do::Shuffle(on) => set("Shuffle", (*on).into()).await?,
        Do::Repeat(l) => {
            let l = match l {
                Loop::None => "None",
                Loop::List => "Playlist",
                Loop::Track => "Track",
            };
            set("LoopStatus", l.into()).await?
        }
        Do::Volume(v) => set("Volume", (*v as f64).into()).await?,
        Do::Look => return Ok(()),
    };
    Ok(())
}

pub fn watch(news: News) {
    if let Err(e) = zbus::block_on(follow(&news)) {
        eprintln!("najm: players: {e}");
    }
}

async fn follow(news: &News) -> zbus::Result<()> {
    let (orders, mut inbox) = unbounded();
    let _ = ORDERS.set(orders);
    let bus = Connection::session().await?;
    let names = MatchRule::builder().msg_type(Type::Signal).interface("org.freedesktop.DBus")?.member("NameOwnerChanged")?.arg0ns("org.mpris.MediaPlayer2")?.build();
    let said = MatchRule::builder().msg_type(Type::Signal).path(PATH)?.build();
    let mut signals = futures_util::stream::SelectAll::new();
    for rule in [names, said] {
        signals.push(MessageStream::for_match_rule(rule, &bus, None).await?);
    }

    // The names players sign with, and the ones they are called by. playerctld only repeats the others.
    let mut owners: HashMap<String, String> = HashMap::new();
    let mut players: Vec<Player> = vec![];
    let real = |n: &str| n.starts_with(PREFIX) && !n.starts_with("org.mpris.MediaPlayer2.playerctld");
    let list = bus.call_method(Some("org.freedesktop.DBus"), "/", Some("org.freedesktop.DBus"), "ListNames", &()).await?;
    for name in list.body().deserialize::<Vec<String>>()?.into_iter().filter(|n| real(n)) {
        let owner = bus.call_method(Some("org.freedesktop.DBus"), "/", Some("org.freedesktop.DBus"), "GetNameOwner", &name).await;
        if let Some(owner) = owner.ok().and_then(|m| m.body().deserialize::<String>().ok()) {
            owners.insert(owner, name.clone());
            players.extend(look(&bus, &name).await);
        }
    }
    let tell = |players: &[Player]| news.send(Act::Media(players.to_vec().into()));
    if !players.is_empty() {
        tell(&players);
    }
    loop {
        let again = match select(inbox.next(), signals.next()).await {
            Either::Left((Some((p, d)), _)) => {
                if let Err(e) = carry_out(&bus, &p, &d).await {
                    eprintln!("najm: {}: {e}", p.identity);
                }
                Some(p.bus)
            }
            Either::Right((Some(m), _)) => {
                let m = m?;
                let header = m.header();
                if header.member().is_some_and(|n| n.as_str() == "NameOwnerChanged") {
                    let (name, old, new): (String, String, String) = m.body().deserialize()?;
                    if !real(&name) {
                        continue;
                    }
                    owners.remove(&old);
                    if new.is_empty() {
                        players.retain(|p| p.bus != name);
                        tell(&players);
                        continue;
                    }
                    owners.insert(new, name.clone());
                    Some(name)
                } else {
                    header.sender().and_then(|s| owners.get(s.as_str()).cloned())
                }
            }
            _ => return Ok(()),
        };
        let Some(name) = again else { continue };
        let Some(now) = look(&bus, &name).await else { continue };
        match players.iter_mut().find(|p| p.bus == name) {
            Some(p) => *p = now,
            None => players.push(now),
        }
        if !tell(&players) {
            return Ok(());
        }
    }
}

// ── Pictures ────────────────────────────────────────────────────────────

fn number_of(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

/// The picture as a file (from the web it is fetched once), and the colours in it
pub fn picture(url: String, dark: bool, news: News) {
    std::thread::spawn(move || {
        let cache = paths::cache();
        let file = if let Some(path) = url.strip_prefix("file://") {
            PathBuf::from(plain(path))
        } else if url.starts_with("https://") || url.starts_with("http://") {
            let to = cache.join(format!("art/{:016x}", number_of(&url)));
            if !to.is_file() {
                let _ = std::fs::create_dir_all(cache.join("art"));
                let new = to.with_extension("part");
                let fine = Command::new("curl").args(["-sfL", "--max-time", "15", "--max-filesize", "20000000", "-o"]).arg(&new).args(["--", &url]).status();
                if !fine.is_ok_and(|s| s.success()) || std::fs::rename(&new, &to).is_err() {
                    return;
                }
            }
            to
        } else {
            return;
        };
        if !file.is_file() {
            return;
        }
        news.send(Act::Art(url.clone(), file.clone(), None));
        let mode = if dark { "dark" } else { "light" };
        let scheme = cache.join(format!("scheme/player-{:016x}.json", number_of(&format!("{url}|{mode}"))));
        if !scheme.is_file() {
            let _ = std::fs::create_dir_all(cache.join("scheme"));
            let (from, to) = (file.to_string_lossy(), scheme.to_string_lossy());
            cli::ask(&["scheme", &from, "--mode", mode, "--variant", "tonal-spot", "--out", &to], None);
        }
        if let Some(s) = read_json(&scheme) {
            news.send(Act::Art(url, file, Some(Arc::new(Palette::read(&s)))));
        }
    });
}
/// "%20" is a space
fn plain(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let code = (b[i] == b'%').then(|| s.get(i + 1..i + 3)).flatten().and_then(|h| u8::from_str_radix(h, 16).ok());
        out.push(code.unwrap_or(b[i]));
        i += if code.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn player(bus: &str, playing: bool) -> Player {
        Player {
            bus: bus.into(),
            identity: "Test".into(),
            desktop: String::new(),
            playing,
            title: "Song".into(),
            artist: "Somebody".into(),
            album: String::new(),
            art: String::new(),
            url: String::new(),
            length: 100.0,
            track: String::new(),
            can_seek: true,
            can_next: true,
            can_previous: true,
            can_control: true,
            shuffle: None,
            repeat: None,
            volume: None,
            position: 40.0,
            at: Instant::now() - std::time::Duration::from_secs(10),
            rate: 1.0,
        }
    }

    #[test]
    fn knows_where_it_is() {
        assert!((player("a", true).position() - 50.0).abs() < 0.1);
        assert_eq!(player("a", false).position(), 40.0);
        assert_eq!(Player { position: 99.0, ..player("a", true) }.position(), 100.0);
        assert_eq!([time(5.9), time(125.0), time(3723.0), time(f64::NAN)], ["0:05", "2:05", "1:02:03", "0:00"]);
    }
    #[test]
    fn knows_youtube_from_its_lookalikes() {
        let at = |url: &str| Player { url: url.into(), ..player("a", true) };
        assert!(at("https://www.youtube.com/watch?v=1").is_youtube() && at("https://youtu.be/1").is_youtube());
        assert!(!at("https://notyoutube.com/").is_youtube() && !at("").is_youtube());
        assert_eq!(at("https://music.youtube.com/watch").name(&[]), "YouTube Music");
        assert_eq!(plain("/tmp/a%20b%C3%A9%2"), "/tmp/a bé%2");
    }
}
