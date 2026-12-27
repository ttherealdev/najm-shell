//! Notifications: what there is, what pops up, what sleeps. The views are in `card`, `popups` and `sheet`.

mod card;
pub mod popups;
pub mod sheet;

use crate::icons::Icons;
use crate::services::notifs::{self as server, Incoming, Why};
use crate::services::{News, cli};
use najm_core::config::Notifs as Settings;
use najm_ui::images::Source;
use najm_ui::text::plain;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

/// Something about notifications: from the server, or from the user
#[derive(Clone, Debug)]
pub enum Do {
    // ── The server ──
    Arrived(Arc<Incoming>),
    /// The app took it back
    Closed(u32),
    /// What was kept from before, from the database
    History(Arc<Vec<Value>>),
    /// The database's number for a new one
    Kept(u64, i64),

    // ── One card ──
    /// Its time on screen is over
    Expired(u64),
    View(u64),
    Invoke(u64, String),
    Copy(u64),
    Copied(u64),
    /// Show the choices of when to bring it back
    Later(u64),
    Reply(u64),
    ReplyText(u64, String),
    SendReply(u64),
    StopReply(u64),
    Pulled(u64, f32, bool),
    /// Start it on its way out, and what then
    Leave(u64, After),
    /// It is out
    Left(u64),

    // ── The centre ──
    Toggle,
    Close,
    Search,
    Query(String),
    QuietMenu,
    Quiet(Quiet),
    UnreadOnly,
    ReadAll,
    Filter(String),
    Mute(String),
    /// Asked for, then sure
    Clear,
    Unarm,
    Cleared,
    ClearRun(Arc<[u64]>),
    Unfold(u64),
    ShowSnoozed,
    Wake(u64),
    Step(i32),
    OpenLink(String),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum After {
    Dismiss,
    /// Bring it back at this second
    Snooze(i64),
    Answer,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Quiet {
    Off,
    Hour,
    Morning,
    Always,
}

/// The part of a notification that only works while its app still listens
#[derive(Clone, Debug)]
pub struct Live {
    pub id: u32,
    pub actions: Vec<(String, String)>,
    pub reply: Option<String>,
    resident: bool,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub key: u64,
    kept: Option<i64>,
    pub live: Option<Live>,
    pub app: String,
    pub icon: Option<Source>,
    /// najm's own ones (USB) have an icon from its font
    pub glyph: Option<&'static str>,
    pub picture: Option<Source>,
    pub summary: String,
    pub body: String,
    /// Seconds since 1970
    pub time: i64,
    pub urgency: u8,
    timeout: i32,
    pub read: bool,
}

/// What a card is doing
#[derive(Clone, Debug, Default)]
pub struct Card {
    later: bool,
    reply: Option<String>,
    copied: bool,
    leaving: Option<After>,
    /// Dragged this far to the right
    pull: f32,
    held: bool,
}

#[derive(Default)]
pub struct Notifs {
    pub list: Vec<Rc<Entry>>,
    popups: Vec<u64>,
    snoozed: Vec<(Rc<Entry>, i64)>,
    cards: HashMap<u64, Card>,
    next: u64,
    pub sheet: Sheet,
}

/// The state of the centre
#[derive(Default)]
pub struct Sheet {
    pub open: bool,
    searching: bool,
    query: String,
    quiet_menu: bool,
    unread_only: bool,
    filter: String,
    armed: bool,
    clearing: bool,
    unfolded: HashSet<u64>,
    show_snoozed: bool,
    cursor: Option<u64>,
}

pub fn now() -> i64 {
    najm_core::files::now() as i64
}
/// Today at `hour`, or tomorrow if that has passed
pub fn next_at(hour: i8, always_tomorrow: bool) -> i64 {
    let t = jiff::Zoned::now();
    let at = |d: jiff::civil::Date| d.at(hour, 0, 0, 0).to_zoned(t.time_zone().clone()).map_or(0, |z| z.timestamp().as_second());
    let today = at(t.date());
    if today > now() && !always_tomorrow { today } else { t.date().tomorrow().map_or(today, at) }
}

/// What has to happen outside this module
pub enum Effect {
    /// Change a setting
    Set(&'static str, Value),
    /// Look again after this many milliseconds
    In(u64, Do),
}

const GLYPHS: [(&str, &str); 10] = [
    ("drive-removable-media-usb", "usb"),
    ("phone", "smartphone"),
    ("input-keyboard", "keyboard"),
    ("input-mouse", "mouse"),
    ("input-gaming", "sports_esports"),
    ("audio-headphones", "headphones"),
    ("camera-web", "videocam"),
    ("printer", "print"),
    ("bluetooth", "bluetooth"),
    ("network-wired", "lan"),
];

impl Notifs {
    pub fn unread(&self) -> usize {
        self.list.iter().filter(|e| !e.read).count()
    }
    /// The card that is being answered
    pub fn replying(&self) -> Option<u64> {
        self.cards.iter().find(|(_, c)| c.reply.is_some() && c.leaving.is_none()).map(|(k, _)| *k)
    }
    fn find(&self, key: u64) -> Option<&Rc<Entry>> {
        self.list.iter().find(|e| e.key == key)
    }
    fn change(&mut self, key: u64, f: impl FnOnce(&mut Entry)) {
        if let Some(e) = self.list.iter_mut().find(|e| e.key == key) {
            f(Rc::make_mut(e));
        }
    }
    fn card(&self, key: u64) -> Card {
        self.cards.get(&key).cloned().unwrap_or_default()
    }
    fn unpop(&mut self, key: u64) {
        self.popups.retain(|k| *k != key);
    }
    /// Apps with how many each has, the busiest first
    fn apps(&self) -> Vec<(&str, usize)> {
        let mut all: Vec<(&str, usize)> = vec![];
        for e in &self.list {
            match all.iter_mut().find(|a| a.0 == e.app) {
                Some(a) => a.1 += 1,
                None => all.push((&e.app, 1)),
            }
        }
        all.sort_by_key(|a| std::cmp::Reverse(a.1));
        all
    }

    /// Forget one, here, in the database and at its app
    fn dismiss(&mut self, key: u64) {
        let Some(i) = self.list.iter().position(|e| e.key == key) else { return };
        let e = self.list.remove(i);
        self.unpop(key);
        self.cards.remove(&key);
        if let Some(id) = e.kept {
            cli::tell(&["notif", "rm", &id.to_string()]);
        }
        if let Some(l) = &e.live {
            server::closed(l.id, Why::Dismissed);
        }
    }
    fn mark_read(&mut self, key: u64) {
        let Some(e) = self.find(key).filter(|e| !e.read) else { return };
        if let Some(id) = e.kept {
            cli::tell(&["notif", "read", &id.to_string()]);
        }
        self.change(key, |e| e.read = true);
    }
    fn read_all(&mut self) {
        if self.unread() > 0 {
            self.list.iter_mut().filter(|e| !e.read).for_each(|e| Rc::make_mut(e).read = true);
            cli::tell(&["notif", "read", "all"]);
        }
    }
    fn invoke(&mut self, key: u64, action: String) {
        let Some(live) = self.find(key).and_then(|e| e.live.clone()) else { return };
        server::invoke(live.id, action);
        if !live.resident {
            self.dismiss(key);
        }
    }
    fn snooze(&mut self, key: u64, until: i64) {
        let Some(i) = self.list.iter().position(|e| e.key == key) else { return };
        let e = self.list.remove(i);
        self.unpop(key);
        self.cards.remove(&key);
        self.snoozed.push((e, until));
    }
    fn wake(&mut self, key: u64, s: &Settings) {
        let Some(i) = self.snoozed.iter().position(|(e, _)| e.key == key) else { return };
        let mut e = self.snoozed.remove(i).0;
        (Rc::make_mut(&mut e).read, Rc::make_mut(&mut e).time) = (false, now());
        self.list.insert(0, e);
        if !quiet(s) {
            self.pop(key, s);
        }
    }
    /// Bring back what has slept long enough. Called every minute.
    pub fn wake_due(&mut self, s: &Settings) {
        let due: Vec<u64> = self.snoozed.iter().filter(|(_, until)| *until <= now()).map(|(e, _)| e.key).collect();
        due.into_iter().for_each(|k| self.wake(k, s));
    }
    fn pop(&mut self, key: u64, s: &Settings) {
        self.unpop(key);
        self.popups.insert(0, key);
        self.popups.truncate(s.max_popups.max(1));
    }

    fn arrived(&mut self, n: &Incoming, s: &Settings, icons: &Icons, news: &News) {
        let own = n.app == "USB";
        let mut e = Entry {
            key: 0,
            kept: None,
            live: Some(Live { id: n.id, actions: n.actions.clone(), reply: n.reply.clone(), resident: n.resident }),
            app: n.app.clone(),
            glyph: own.then(|| GLYPHS.iter().find(|g| g.0 == n.icon).map_or("usb", |g| g.1)),
            icon: if own { None } else { app_icon(icons, &n.icon, &n.app) },
            picture: n.picture.clone(),
            summary: n.summary.clone(),
            body: n.body.clone(),
            time: now(),
            urgency: n.urgency,
            timeout: n.timeout,
            read: false,
        };
        // The same number from the same app is a new version of the one we have
        let old = self.list.iter().position(|x| x.app == e.app && x.live.as_ref().is_some_and(|l| l.id == n.id));
        match old.map(|i| self.list.remove(i)) {
            Some(old) => (e.key, e.kept) = (old.key, old.kept),
            None => {
                self.next += 1;
                e.key = self.next;
            }
        }
        let key = e.key;
        if s.history && !n.transient && e.kept.is_none() {
            let picture = if let Some(Source::File(p)) = &n.picture { p.to_string_lossy().into_owned() } else { String::new() };
            let row = serde_json::json!({ "app": n.app, "summary": n.summary, "body": n.body, "icon": n.icon, "image": picture, "urgency": n.urgency });
            let news = news.clone();
            std::thread::spawn(move || {
                if let Some(id) = cli::ask(&["notif", "add"], Some(&row.to_string())).and_then(|t| t.trim().parse().ok()) {
                    news.send(crate::act::Act::Notif(Do::Kept(key, id)));
                }
            });
        }
        self.cards.remove(&key);
        let pops = (!quiet(s) || e.urgency == 2) && !s.muted.contains(&e.app) && !self.sheet.open;
        self.list.insert(0, Rc::new(e));
        if pops {
            self.pop(key, s);
        }
    }

    pub fn act(&mut self, what: Do, s: &Settings, icons: &Icons, news: &News) -> Vec<Effect> {
        let mut out = vec![];
        let card = |all: &mut HashMap<u64, Card>, k: u64, f: &dyn Fn(&mut Card)| f(all.entry(k).or_default());
        match what {
            Do::Arrived(n) => self.arrived(&n, s, icons, news),
            Do::Closed(id) => {
                let Some(e) = self.list.iter().find(|e| e.live.as_ref().is_some_and(|l| l.id == id)).cloned() else { return out };
                self.unpop(e.key);
                // What is kept stays, only without its buttons
                if s.history && e.kept.is_some() {
                    self.change(e.key, |e| e.live = None);
                } else {
                    self.list.retain(|x| x.key != e.key);
                }
            }
            Do::History(rows) => {
                for r in rows.iter() {
                    let text = |k: &str| r[k].as_str().unwrap_or_default().to_string();
                    self.next += 1;
                    self.list.push(Rc::new(Entry {
                        key: self.next,
                        kept: r["hid"].as_i64(),
                        live: None,
                        glyph: None,
                        icon: app_icon(icons, &text("icon"), &text("app")),
                        picture: Some(text("image")).filter(|p| !p.is_empty()).map(|p| Source::File(p.into())),
                        app: text("app"),
                        summary: text("summary"),
                        body: text("body"),
                        time: r["time"].as_i64().unwrap_or(0),
                        urgency: r["urgency"].as_u64().unwrap_or(1) as u8,
                        timeout: -1,
                        read: r["read"] == true,
                    }));
                }
            }
            Do::Kept(key, id) => self.change(key, |e| e.kept = Some(id)),

            Do::Expired(key) => self.unpop(key),
            Do::View(key) => {
                let Some(e) = self.find(key).cloned() else { return out };
                if e.live.as_ref().is_some_and(|l| l.actions.iter().any(|a| a.0 == "default")) {
                    self.invoke(key, "default".into());
                } else {
                    crate::services::hypr::focus_app(&e.app);
                    self.mark_read(key);
                    self.unpop(key);
                }
            }
            Do::Invoke(key, action) => self.invoke(key, action),
            Do::Copy(key) => {
                if let Some(e) = self.find(key) {
                    let body = if e.body.is_empty() { String::new() } else { format!("\n{}", plain(&e.body)) };
                    najm_ui::window::copy(plain(&e.summary) + &body);
                    card(&mut self.cards, key, &|c| c.copied = true);
                    out.push(Effect::In(1400, Do::Copied(key)));
                }
            }
            Do::Copied(key) => card(&mut self.cards, key, &|c| c.copied = false),
            Do::Later(key) => card(&mut self.cards, key, &|c| c.later = !c.later),
            Do::Reply(key) => card(&mut self.cards, key, &|c| c.reply = Some(String::new())),
            Do::ReplyText(key, t) => card(&mut self.cards, key, &|c| c.reply = Some(t.clone())),
            Do::StopReply(key) => card(&mut self.cards, key, &|c| c.reply = None),
            Do::SendReply(key) => {
                if self.card(key).reply.is_some_and(|t| !t.trim().is_empty()) {
                    card(&mut self.cards, key, &|c| c.leaving = Some(After::Answer));
                }
            }
            Do::Pulled(key, x, false) => card(&mut self.cards, key, &|c| (c.pull, c.held) = (x.max(0.0), true)),
            Do::Pulled(key, x, true) => {
                card(&mut self.cards, key, &|c| {
                    c.held = false;
                    if x > card::LET_GO { c.leaving = Some(After::Dismiss) } else { c.pull = 0.0 }
                });
            }
            Do::Leave(key, then) => card(&mut self.cards, key, &|c| c.leaving = c.leaving.or(Some(then))),
            Do::Left(key) => {
                let c = self.card(key);
                match c.leaving {
                    Some(After::Snooze(until)) => self.snooze(key, until),
                    Some(After::Answer) => {
                        if let (Some(live), Some(text)) = (self.find(key).and_then(|e| e.live.clone()), c.reply) {
                            server::reply(live.id, text.trim().into());
                        }
                        self.dismiss(key);
                    }
                    _ => self.dismiss(key),
                }
            }

            Do::Toggle if self.sheet.open => return self.act(Do::Close, s, icons, news),
            Do::Toggle => {
                self.sheet = Sheet { open: true, ..Default::default() };
                self.popups.clear();
            }
            Do::Close => {
                if self.sheet.open {
                    self.sheet = Sheet::default();
                    self.read_all();
                }
            }
            Do::Search => (self.sheet.searching, self.sheet.query) = (!self.sheet.searching, String::new()),
            Do::Query(q) => (self.sheet.query, self.sheet.cursor) = (q, None),
            Do::QuietMenu => self.sheet.quiet_menu = !self.sheet.quiet_menu,
            Do::Quiet(q) => {
                let until = match q {
                    Quiet::Hour => (now() + 3600) * 1000,
                    Quiet::Morning => next_at(8, false) * 1000,
                    _ => 0,
                };
                out.push(Effect::Set("dndUntil", until.into()));
                out.push(Effect::Set("dnd", (q != Quiet::Off).into()));
                if self.sheet.quiet_menu {
                    out.push(Effect::In(700, Do::QuietMenu));
                }
            }
            Do::UnreadOnly => self.sheet.unread_only = !self.sheet.unread_only,
            Do::ReadAll => self.read_all(),
            Do::Filter(app) => self.sheet.filter = if self.sheet.filter == app { String::new() } else { app },
            Do::Mute(app) => {
                let mut muted = s.muted.clone();
                match muted.iter().position(|a| *a == app) {
                    Some(i) => drop(muted.remove(i)),
                    None => muted.push(app),
                }
                out.push(Effect::Set("muted", muted.into()));
            }
            Do::Clear if !self.sheet.armed => self.sheet.armed = true,
            Do::Clear => {
                (self.sheet.armed, self.sheet.clearing) = (false, true);
                let cards = self.list.len().min(12) as u64;
                out.push(Effect::In(cards * 45 + 520, Do::Cleared));
            }
            Do::Unarm => self.sheet.armed = false,
            Do::Cleared => {
                let app = std::mem::take(&mut self.sheet.filter);
                self.sheet.clearing = false;
                let (gone, stay): (Vec<_>, Vec<_>) = std::mem::take(&mut self.list).into_iter().partition(|e| app.is_empty() || e.app == app);
                self.list = stay;
                for e in &gone {
                    self.unpop(e.key);
                    self.cards.remove(&e.key);
                    if let Some(l) = &e.live {
                        server::closed(l.id, Why::Dismissed);
                    }
                }
                if app.is_empty() { cli::tell(&["notif", "clear"]) } else { cli::tell(&["notif", "clear", "--app", &app]) }
            }
            Do::ClearRun(keys) => keys.iter().for_each(|k| card(&mut self.cards, *k, &|c| c.leaving = Some(After::Dismiss))),
            Do::Unfold(key) => drop(self.sheet.unfolded.insert(key)),
            Do::ShowSnoozed => self.sheet.show_snoozed = !self.sheet.show_snoozed,
            Do::Wake(key) => self.wake(key, s),
            Do::Step(by) => {
                let cards = sheet::cards(self);
                let at = self.sheet.cursor.and_then(|c| cards.iter().position(|k| *k == c));
                let to = at.map_or(0, |i| (i as i32 + by).clamp(0, cards.len() as i32 - 1) as usize);
                self.sheet.cursor = cards.get(to).copied();
            }
            Do::OpenLink(url) => crate::services::launch(&["xdg-open", &url]),
        }
        if !self.sheet.filter.is_empty() && !self.list.iter().any(|e| e.app == self.sheet.filter) {
            self.sheet.filter.clear();
        }
        out
    }
}

/// Do not disturb is on right now
pub fn quiet(s: &Settings) -> bool {
    s.dnd && (s.dnd_until <= 0.0 || (now() * 1000) as f64 <= s.dnd_until)
}
fn quiet_label(s: &Settings) -> String {
    if s.dnd_until <= 0.0 {
        return "until you turn it off".into();
    }
    let at = jiff::Timestamp::from_millisecond(s.dnd_until as i64).unwrap_or_default().to_zoned(jiff::tz::TimeZone::system());
    format!("until {}", crate::clock::format(&at, "h:mm AP"))
}

fn app_icon(icons: &Icons, name: &str, app: &str) -> Option<Source> {
    icons.find(name).or_else(|| icons.find(&app.to_lowercase()))
}

pub fn ago(time: i64) -> String {
    match (now() - time).max(0) {
        0..60 => "now".into(),
        s @ 60..3600 => format!("{}m", s / 60),
        s @ 3600..86400 => format!("{}h", s / 3600),
        s => format!("{}d", s / 86400),
    }
}
