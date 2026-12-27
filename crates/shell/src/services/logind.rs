//! What the system says about the session: "lock it", "we are about to sleep", "we are awake again"

use super::News;
use crate::act::Act;
use crate::lock::Do;
use futures_util::StreamExt;
use std::sync::Mutex;
use zbus::zvariant::{OwnedFd, OwnedObjectPath};
use zbus::{Connection, MatchRule, MessageStream, message::Type};

const LOGIN: &str = "org.freedesktop.login1";
const PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";

/// While we hold this the computer waits with sleeping (for a few seconds at most), so the lock screen is there first
static NOT_YET: Mutex<Option<OwnedFd>> = Mutex::new(None);

/// It may sleep now
pub fn ready_to_sleep() {
    if let Ok(mut n) = NOT_YET.lock() {
        n.take();
    }
}
async fn hold(bus: &Connection) {
    let what = ("sleep", "najm", "Locking the screen first", "delay");
    let fd = bus.call_method(Some(LOGIN), PATH, Some(MANAGER), "Inhibit", &what).await;
    if let (Ok(fd), Ok(mut n)) = (fd.and_then(|m| m.body().deserialize::<OwnedFd>()), NOT_YET.lock()) {
        *n = Some(fd);
    }
}
/// The session this shell belongs to, if that can be told
async fn session(bus: &Connection) -> Option<OwnedObjectPath> {
    let id = std::env::var("XDG_SESSION_ID").ok()?;
    bus.call_method(Some(LOGIN), PATH, Some(MANAGER), "GetSession", &id).await.ok()?.body().deserialize().ok()
}

pub fn watch(news: News) {
    loop {
        if let Err(e) = zbus::block_on(follow(&news)) {
            eprintln!("najm: logind: {e}");
        }
        std::thread::sleep(std::time::Duration::from_secs(5));
    }
}

async fn follow(news: &News) -> zbus::Result<()> {
    let bus = Connection::system().await?;
    let rule = MatchRule::builder().msg_type(Type::Signal).sender(LOGIN)?.build();
    let mut signals = MessageStream::for_match_rule(rule, &bus, None).await?;
    let own = session(&bus).await;
    hold(&bus).await;
    while let Some(m) = signals.next().await {
        let m = m?;
        let header = m.header();
        let ours = || own.as_ref().is_none_or(|o| header.path().is_some_and(|p| p.as_str() == o.as_str()));
        match header.member().map(|n| n.as_str()) {
            Some("Lock") if ours() => {
                news.send(Act::Lock(Do::Lock));
            }
            Some("PrepareForSleep") => {
                let sleeping: bool = m.body().deserialize().unwrap_or(false);
                news.send(Act::Lock(Do::Sleeping(sleeping)));
                if !sleeping {
                    hold(&bus).await;
                }
            }
            _ => {}
        }
    }
    Ok(())
}
