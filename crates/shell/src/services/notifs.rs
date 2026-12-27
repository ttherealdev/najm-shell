//! The notification server: `org.freedesktop.Notifications` on the session bus

use super::News;
use crate::act::Act;
use najm_ui::images::{Pixels, Source};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use zbus::blocking::{Connection, connection};
use zbus::fdo::RequestNameReply;
use zbus::zvariant::{OwnedValue, Structure, Value};

const NAME: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

/// A notification as it arrives
#[derive(Debug, PartialEq)]
pub struct Incoming {
    pub id: u32,
    pub app: String,
    /// A name, a path or an address
    pub icon: String,
    pub picture: Option<Source>,
    pub summary: String,
    pub body: String,
    /// 0 low, 1 normal, 2 critical
    pub urgency: u8,
    /// What it can do: an id and what to call it
    pub actions: Vec<(String, String)>,
    /// It can be answered in place; this is what the empty field says
    pub reply: Option<String>,
    /// Milliseconds, 0 for never, -1 for "you decide"
    pub timeout: i32,
    pub transient: bool,
    /// Stays after something is done with it
    pub resident: bool,
}

/// Why one is gone, as the protocol counts them
#[derive(Clone, Copy, Debug)]
pub enum Why {
    Dismissed = 2,
    Closed = 3,
}

static BUS: OnceLock<Connection> = OnceLock::new();

fn signal(name: &'static str, body: impl serde::Serialize + zbus::zvariant::DynamicType + Send + 'static) {
    std::thread::spawn(move || {
        if let Some(bus) = BUS.get() {
            let _ = bus.emit_signal(None::<&str>, PATH, NAME, name, &body);
        }
    });
}
pub fn closed(id: u32, why: Why) {
    signal("NotificationClosed", (id, why as u32));
}
pub fn invoke(id: u32, action: String) {
    signal("ActionInvoked", (id, action));
}
pub fn reply(id: u32, text: String) {
    signal("NotificationReplied", (id, text));
}

struct Server {
    news: News,
    next: AtomicU32,
}

#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Server {
    #[allow(clippy::too_many_arguments)] // the protocol has eight
    fn notify(
        &self,
        app_name: String,
        replaces_id: u32,
        app_icon: String,
        summary: String,
        body: String,
        actions: Vec<String>,
        hints: HashMap<String, OwnedValue>,
        expire_timeout: i32,
    ) -> u32 {
        let id = if replaces_id > 0 { replaces_id } else { self.next.fetch_add(1, Ordering::Relaxed) };
        let text = |k: &str| hints.get(k).and_then(|v| v.downcast_ref::<&str>().ok()).unwrap_or_default().to_string();
        let yes = |k: &str| hints.get(k).and_then(|v| v.downcast_ref::<bool>().ok()).unwrap_or(false);
        let entry = text("desktop-entry");
        let pixels = ["image-data", "image_data", "icon_data"].iter().find_map(|k| pixels(hints.get(*k)?));
        // `image-path` is a picture when it is a file; otherwise it is one more way to name the icon
        let at = [text("image-path"), text("image_path")].into_iter().find(|p| !p.is_empty()).unwrap_or_default();
        let file = Some(at.strip_prefix("file://").unwrap_or(&at)).filter(|p| p.starts_with('/')).map(|p| Source::File(p.into()));
        let icon = [app_icon, if file.is_none() { at.clone() } else { String::new() }, entry.clone()].into_iter().find(|i| !i.is_empty()).unwrap_or_default();
        let mut pairs: Vec<(String, String)> = actions.chunks_exact(2).map(|p| (p[0].clone(), p[1].clone())).collect();
        let reply = pairs.iter().position(|(id, _)| id == "inline-reply").map(|i| pairs.remove(i).1);
        let hint = text("x-kde-reply-placeholder-text");
        self.news.send(Act::Notif(crate::notifs::Do::Arrived(Arc::new(Incoming {
            id,
            app: [app_name, entry].into_iter().find(|a| !a.is_empty()).unwrap_or_else(|| "Unknown".into()),
            icon,
            picture: pixels.or(file),
            summary,
            body,
            urgency: hints.get("urgency").and_then(|v| v.downcast_ref::<u8>().ok()).unwrap_or(1).min(2),
            actions: pairs,
            reply: reply.map(|label| [hint, label, "Reply".into()].into_iter().find(|s| !s.is_empty()).unwrap_or_default()),
            timeout: expire_timeout,
            transient: yes("transient"),
            resident: yes("resident"),
        }))));
        id
    }

    fn close_notification(&self, id: u32) {
        self.news.send(Act::Notif(crate::notifs::Do::Closed(id)));
        closed(id, Why::Closed);
    }
    fn get_capabilities(&self) -> Vec<&'static str> {
        vec!["actions", "body", "body-hyperlinks", "body-markup", "icon-static", "image/svg+xml", "inline-reply", "persistence"]
    }
    fn get_server_information(&self) -> (&'static str, &'static str, &'static str, &'static str) {
        ("najm", "najm", env!("CARGO_PKG_VERSION"), "1.2")
    }
}

/// `(width, height, bytes per row, has alpha, bits per colour, colours, bytes)`
fn pixels(v: &OwnedValue) -> Option<Source> {
    static NUMBER: AtomicU64 = AtomicU64::new(1);
    let s = v.downcast_ref::<Structure>().ok()?;
    let [w, h, row, _, bits, colours, data] = s.fields() else { return None };
    let int = |v: &Value| v.downcast_ref::<i32>().ok().and_then(|v| usize::try_from(v).ok());
    let (w, h, row, bits, colours) = (int(w)?, int(h)?, int(row)?, int(bits)?, int(colours)?);
    let Value::Array(data) = data else { return None };
    let data: Vec<u8> = data.iter().filter_map(|b| b.downcast_ref::<u8>().ok()).collect();
    // The numbers come from another program: don't believe them
    let fine = bits == 8 && (3..=4).contains(&colours) && (1..=4096).contains(&w) && (1..=4096).contains(&h) && row >= w * colours;
    if !fine || data.len() < row * (h - 1) + w * colours {
        return None;
    }
    let mut out = Vec::with_capacity(w * h * 4);
    for line in data.chunks(row).take(h) {
        out.extend(line[..w * colours].chunks_exact(colours).flat_map(|p| [p[0], p[1], p[2], p.get(3).copied().unwrap_or(255)]));
    }
    Some(Source::Pixels(NUMBER.fetch_add(1, Ordering::Relaxed), Arc::new(Pixels { w: w as u32, h: h as u32, data: out })))
}

pub fn watch(news: News) {
    if let Some(old) = super::cli::ask(&["notif", "list", "--limit", "200"], None).and_then(|t| serde_json::from_str(&t).ok()) {
        news.send(Act::Notif(crate::notifs::Do::History(Arc::new(old))));
    }
    if let Err(e) = serve(news) {
        eprintln!("najm: notifications: {e}");
    }
}

fn serve(news: News) -> zbus::Result<()> {
    let bus = connection::Builder::session()?.serve_at(PATH, Server { news, next: AtomicU32::new(1) })?.build()?;
    // If another server has the name we wait in line, and get it when that one goes
    if bus.request_name_with_flags(NAME, Default::default())? == RequestNameReply::InQueue {
        eprintln!("najm: another notification server is running; najm takes over when it stops");
    }
    let _ = BUS.set(bus);
    loop {
        std::thread::park();
    }
}
