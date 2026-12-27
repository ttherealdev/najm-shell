//! Icons that apps put in the tray (StatusNotifierItem), and their menus (DBusMenu). najm keeps the list itself,
//! unless somebody else already does.

use super::News;
use crate::act::Act;
use futures_channel::mpsc::{UnboundedSender, unbounded};
use futures_util::StreamExt;
use futures_util::future::{Either, select};
use najm_ui::images::Pixels;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, OnceLock};
use zbus::message::{Header, Type};
use zbus::object_server::SignalEmitter;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, MatchRule, MessageStream, interface};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    /// Its service and its path on the bus
    pub key: (String, String),
    pub title: String,
    pub hint: String,
    pub passive: bool,
    /// It wants to be looked at
    pub attention: bool,
    /// Icon names, best first, and where else to look for them
    pub icons: Vec<String>,
    pub theme: String,
    /// A picture it sent itself, with a number that changes when the picture does
    pub picture: Option<(u64, Arc<Pixels>)>,
    menu: Option<String>,
    /// It has nothing but its menu
    pub only_menu: bool,
}
impl Item {
    pub fn has_menu(&self) -> bool {
        self.menu.is_some()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mark {
    #[default]
    None,
    Check(bool),
    Radio(bool),
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub id: i32,
    pub label: String,
    pub line: bool,
    pub enabled: bool,
    pub mark: Mark,
    pub kids: Vec<Entry>,
}

#[derive(Clone, Debug)]
pub enum Do {
    Activate(Item, i32, i32),
    Second(Item, i32, i32),
    Scroll(Item, i32),
    OpenMenu(Item),
    Choose(Item, i32),
    /// The list of items is another
    Listed,
}
static ORDERS: OnceLock<UnboundedSender<Do>> = OnceLock::new();
pub fn ask(d: Do) {
    if let Some(o) = ORDERS.get() {
        let _ = o.unbounded_send(d);
    }
}

const WATCHER: &str = "org.kde.StatusNotifierWatcher";
const WATCHER_PATH: &str = "/StatusNotifierWatcher";
const ITEM: &str = "org.kde.StatusNotifierItem";
const MENU: &str = "com.canonical.dbusmenu";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
type Props = HashMap<String, OwnedValue>;

/// The list apps sign up to
#[derive(Default)]
struct Watcher {
    items: Vec<String>,
}
#[interface(name = "org.kde.StatusNotifierWatcher")]
impl Watcher {
    async fn register_status_notifier_item(&mut self, service: &str, #[zbus(header)] header: Header<'_>, #[zbus(signal_emitter)] out: SignalEmitter<'_>) {
        let sender = header.sender().map(|s| s.to_string()).unwrap_or_default();
        // Some say where they are on the bus, some only which path they have there
        let name = if service.starts_with('/') { format!("{sender}{service}") } else { service.to_string() };
        if !self.items.contains(&name) {
            self.items.push(name.clone());
            let _ = Self::status_notifier_item_registered(&out, &name).await;
            let _ = self.registered_status_notifier_items_changed(&out).await;
            ask(Do::Listed);
        }
    }
    fn register_status_notifier_host(&self, _service: &str) {}
    #[zbus(property)]
    fn registered_status_notifier_items(&self) -> Vec<String> {
        self.items.clone()
    }
    #[zbus(property)]
    fn is_status_notifier_host_registered(&self) -> bool {
        true
    }
    #[zbus(property)]
    fn protocol_version(&self) -> i32 {
        0
    }
    #[zbus(signal)]
    async fn status_notifier_item_registered(out: &SignalEmitter<'_>, service: &str) -> zbus::Result<()>;
    #[zbus(signal)]
    async fn status_notifier_item_unregistered(out: &SignalEmitter<'_>, service: &str) -> zbus::Result<()>;
    #[zbus(signal)]
    async fn status_notifier_host_registered(out: &SignalEmitter<'_>) -> zbus::Result<()>;
}

/// ":1.42/StatusNotifierItem" is a service and a path; a service alone has the usual path
fn split(name: &str) -> (String, String) {
    match name.split_once('/') {
        Some((s, p)) => (s.into(), format!("/{p}")),
        None => (name.into(), "/StatusNotifierItem".into()),
    }
}

fn get<T: TryFrom<OwnedValue>>(p: &Props, name: &str) -> Option<T> {
    T::try_from(p.get(name)?.try_clone().ok()?).ok()
}
/// The biggest picture that isn't absurd. It comes as ARGB with the bytes the other way round.
fn picture(p: &Props, name: &str) -> Option<(u64, Arc<Pixels>)> {
    let all: Vec<(i32, i32, Vec<u8>)> = get(p, name)?;
    let fine = |x: &&(i32, i32, Vec<u8>)| (1..=512).contains(&x.0) && (1..=512).contains(&x.1) && x.2.len() == (x.0 * x.1 * 4) as usize;
    let (w, h, data) = all.iter().filter(fine).max_by_key(|x| x.0)?;
    let mut hasher = DefaultHasher::new();
    data.hash(&mut hasher);
    let rgba = data.chunks(4).flat_map(|c| [c[1], c[2], c[3], c[0]]).collect();
    Some((hasher.finish() | 1 << 63, Arc::new(Pixels { w: *w as u32, h: *h as u32, data: rgba })))
}

async fn look(bus: &Connection, name: &str) -> Option<Item> {
    let key = split(name);
    let m = bus.call_method(Some(key.0.as_str()), key.1.as_str(), Some(PROPERTIES), "GetAll", &ITEM).await.ok()?;
    let p: Props = m.body().deserialize().ok()?;
    let text = |k: &str| get::<String>(&p, k).unwrap_or_default();
    let status = text("Status");
    let attention = status == "NeedsAttention";
    let (id, title) = (text("Id"), text("Title"));
    let hint: Option<(String, Vec<(i32, i32, Vec<u8>)>, String, String)> = p.get("ToolTip").and_then(|v| v.try_clone().ok()?.try_into().ok());
    let hint = hint.map_or(String::new(), |h| h.2);
    let names = [attention.then(|| text("AttentionIconName")), Some(text("IconName")), Some(id.clone())];
    Some(Item {
        key,
        hint: [hint, title.clone(), id].into_iter().find(|t| !t.is_empty()).unwrap_or_default(),
        title,
        passive: status == "Passive",
        attention,
        icons: names.into_iter().flatten().filter(|n| !n.is_empty()).collect(),
        theme: text("IconThemePath"),
        picture: attention.then(|| picture(&p, "AttentionIconPixmap")).flatten().or_else(|| picture(&p, "IconPixmap")),
        menu: get::<OwnedObjectPath>(&p, "Menu").map(|m| m.to_string()).filter(|m| m.len() > 1 && m != "/NO_DBUSMENU"),
        only_menu: get(&p, "ItemIsMenu").unwrap_or(false),
    })
}

/// One line of a menu: a number, what is said about it, and what is under it
fn entry(v: &Value<'_>, deep: u32) -> Option<Entry> {
    let v = if let Value::Value(inner) = v { inner } else { v };
    let Value::Structure(s) = v else { return None };
    let [Value::I32(id), Value::Dict(about), Value::Array(kids)] = s.fields() else { return None };
    let p: Props = about.try_clone().ok()?.try_into().ok()?;
    let yes = |k: &str| get::<bool>(&p, k).unwrap_or(true);
    if !yes("visible") || deep > 8 {
        return None;
    }
    let on = get::<i32>(&p, "toggle-state") == Some(1);
    // "_File" has its F underlined; "__" is a real one
    let label = get::<String>(&p, "label").unwrap_or_default().replace("__", "\u{0}").replace('_', "").replace('\u{0}', "_");
    Some(Entry {
        id: *id,
        label,
        line: get::<String>(&p, "type").is_some_and(|t| t == "separator"),
        enabled: yes("enabled"),
        mark: match get::<String>(&p, "toggle-type").as_deref() {
            Some("checkmark") => Mark::Check(on),
            Some("radio") => Mark::Radio(on),
            _ => Mark::None,
        },
        kids: kids.iter().filter_map(|k| entry(k, deep + 1)).collect(),
    })
}

async fn menu(bus: &Connection, i: &Item) -> Option<Vec<Entry>> {
    let (service, path) = (i.key.0.as_str(), i.menu.as_deref()?);
    // Many fill it only when they are told that it opens
    let _ = bus.call_method(Some(service), path, Some(MENU), "AboutToShow", &0i32).await;
    let none: [&str; 0] = [];
    let m = bus.call_method(Some(service), path, Some(MENU), "GetLayout", &(0i32, -1i32, &none[..])).await.ok()?;
    let body = m.body();
    let (_, top): (u32, (i32, HashMap<String, Value<'_>>, Vec<Value<'_>>)) = body.deserialize().ok()?;
    Some(top.2.iter().filter_map(|k| entry(k, 0)).collect())
}

async fn carry_out(bus: &Connection, news: &News, d: &Do) -> zbus::Result<()> {
    let to = |i: &Item| (i.key.0.clone(), i.key.1.clone());
    match d {
        Do::Activate(i, x, y) | Do::Second(i, x, y) => {
            let (s, p) = to(i);
            let how = if matches!(d, Do::Activate(..)) { "Activate" } else { "SecondaryActivate" };
            bus.call_method(Some(s.as_str()), p.as_str(), Some(ITEM), how, &(*x, *y)).await?;
        }
        Do::Scroll(i, by) => {
            let (s, p) = to(i);
            bus.call_method(Some(s.as_str()), p.as_str(), Some(ITEM), "Scroll", &(*by, "vertical")).await?;
        }
        Do::OpenMenu(i) => {
            if let Some(m) = menu(bus, i).await {
                news.send(Act::TrayMenu(i.key.clone(), m.into()));
            }
        }
        Do::Choose(i, id) => {
            if let Some(path) = &i.menu {
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as u32);
                bus.call_method(Some(i.key.0.as_str()), path.as_str(), Some(MENU), "Event", &(*id, "clicked", Value::from(0i32), now)).await?;
            }
        }
        Do::Listed => {}
    }
    Ok(())
}

pub fn watch(news: News) {
    if let Err(e) = zbus::block_on(follow(&news)) {
        eprintln!("najm: tray: {e}");
    }
}

async fn follow(news: &News) -> zbus::Result<()> {
    let (orders, mut inbox) = unbounded();
    let _ = ORDERS.set(orders);
    let bus = Connection::session().await?;
    bus.object_server().at(WATCHER_PATH, Watcher::default()).await?;
    // Without the name somebody else keeps the list, and we only read it
    let flags = zbus::fdo::RequestNameFlags::DoNotQueue;
    let ours = matches!(bus.request_name_with_flags(WATCHER, flags.into()).await, Ok(zbus::fdo::RequestNameReply::PrimaryOwner));
    let me = format!("org.kde.StatusNotifierHost-{}", std::process::id());
    let _ = bus.request_name(me.as_str()).await;
    if ours {
        let list = bus.object_server().interface::<_, Watcher>(WATCHER_PATH).await?;
        Watcher::status_notifier_host_registered(list.signal_emitter()).await?;
    } else {
        let _ = bus.call_method(Some(WATCHER), WATCHER_PATH, Some(WATCHER), "RegisterStatusNotifierHost", &me).await;
    }

    let rules = [
        MatchRule::builder().msg_type(Type::Signal).interface(ITEM)?.build(),
        MatchRule::builder().msg_type(Type::Signal).interface(WATCHER)?.build(),
        MatchRule::builder().msg_type(Type::Signal).interface("org.freedesktop.DBus")?.member("NameOwnerChanged")?.build(),
    ];
    let mut signals = futures_util::stream::SelectAll::new();
    for r in rules {
        signals.push(MessageStream::for_match_rule(r, &bus, None).await?);
    }
    let names = async || -> Vec<String> {
        let m = bus.call_method(Some(WATCHER), WATCHER_PATH, Some(PROPERTIES), "Get", &(WATCHER, "RegisteredStatusNotifierItems")).await;
        m.ok().and_then(|m| Vec::try_from(m.body().deserialize::<OwnedValue>().ok()?).ok()).unwrap_or_default()
    };
    let mut items: Vec<Item> = vec![];
    let mut again = true;
    loop {
        if std::mem::take(&mut again) {
            let mut new = vec![];
            for n in names().await {
                new.extend(look(&bus, &n).await);
            }
            if new != items {
                items = new;
                if !news.send(Act::Tray(items.clone().into())) {
                    return Ok(());
                }
            }
        }
        match select(inbox.next(), signals.next()).await {
            Either::Left((Some(d), _)) => {
                again = matches!(d, Do::Listed);
                if let Err(e) = carry_out(&bus, news, &d).await {
                    eprintln!("najm: tray: {e}");
                }
            }
            Either::Right((Some(m), _)) => {
                let m = m?;
                let header = m.header();
                if header.member().is_none_or(|n| n.as_str() != "NameOwnerChanged") {
                    again = true;
                    continue;
                }
                // An app that is gone takes its icon with it, whether it says so or not
                let (name, _, new): (String, String, String) = m.body().deserialize()?;
                if new.is_empty() && items.iter().any(|i| i.key.0 == name) {
                    if ours {
                        let list = bus.object_server().interface::<_, Watcher>(WATCHER_PATH).await?;
                        let gone: Vec<String> = {
                            let mut w = list.get_mut().await;
                            let (gone, stay) = std::mem::take(&mut w.items).into_iter().partition(|i| split(i).0 == name);
                            w.items = stay;
                            gone
                        };
                        for g in gone {
                            Watcher::status_notifier_item_unregistered(list.signal_emitter(), &g).await?;
                        }
                    }
                    again = true;
                }
            }
            _ => return Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_its_way_on_the_bus() {
        assert_eq!(split(":1.42/org/ayatana/x"), (":1.42".into(), "/org/ayatana/x".into()));
        assert_eq!(split("org.kde.StatusNotifierItem-1-1"), ("org.kde.StatusNotifierItem-1-1".into(), "/StatusNotifierItem".into()));
    }

    #[test]
    fn reads_a_menu() {
        let about = |pairs: Vec<(&'static str, Value<'static>)>| pairs.into_iter().collect::<HashMap<&str, Value>>();
        let none: Vec<Value> = vec![];
        let line = |id: i32, a: Vec<(&'static str, Value<'static>)>, kids: Vec<Value<'static>>| Value::from((id, about(a), kids));
        let hidden = line(3, vec![("label", "No".into()), ("visible", false.into())], none.clone());
        let check = line(2, vec![("label", "_Mute __all".into()), ("toggle-type", "checkmark".into()), ("toggle-state", 1i32.into())], none.clone());
        let top = line(1, vec![("label", "More".into()), ("enabled", false.into())], vec![check, hidden, line(4, vec![("type", "separator".into())], none)]);
        let e = entry(&top, 0).unwrap();
        assert_eq!((e.id, e.label.as_str(), e.enabled, e.kids.len()), (1, "More", false, 2));
        assert_eq!((e.kids[0].label.as_str(), e.kids[0].mark, e.kids[1].line), ("Mute _all", Mark::Check(true), true));
    }
}
