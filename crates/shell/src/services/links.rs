//! What this computer is connected to and running on: NetworkManager, BlueZ, UPower and the power profiles,
//! over the system bus

use super::News;
use crate::act::Act;
use futures_channel::mpsc::{UnboundedSender, unbounded};
use futures_util::future::{Either, ready, select};
use futures_util::{FutureExt, StreamExt};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, MatchRule, MessageStream, message::Type};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Links {
    pub wired: Option<Wired>,
    pub wifi: Wifi,
    pub bluetooth: Bluetooth,
    pub battery: Option<Battery>,
    pub on_battery: bool,
    /// The power profiles there are, and the one in use
    pub profiles: Vec<String>,
    pub profile: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wired {
    pub interface: String,
    pub cable: bool,
    pub connected: bool,
    pub busy: bool,
    pub address: String,
    /// Megabits per second
    pub speed: u32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wifi {
    /// There is a card
    pub there: bool,
    pub on: bool,
    pub network: Option<Network>,
    /// What is in the air, the best first. Only looked for while somebody wants to see it.
    pub around: Vec<Network>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Network {
    pub name: String,
    /// 0 to 100
    pub strength: u8,
    pub secured: bool,
    pub known: bool,
    pub connected: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bluetooth {
    pub there: bool,
    pub on: bool,
    /// Paired ones, connected ones first
    pub devices: Vec<Paired>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Paired {
    pub path: String,
    pub name: String,
    pub icon: &'static str,
    pub connected: bool,
    pub battery: Option<u8>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Battery {
    pub percent: u32,
    pub charging: bool,
}

impl Links {
    pub fn wired_up(&self) -> bool {
        self.wired.as_ref().is_some_and(|w| w.connected)
    }
    pub fn icon(&self) -> &'static str {
        match &self.wifi {
            _ if self.wired_up() => "lan",
            w if !w.on => "wifi_off",
            Wifi { network: None, .. } => "wifi_find",
            Wifi { network: Some(n), .. } => ["wifi_1_bar", "wifi_2_bar", "wifi"][(n.strength as usize * 3).div_ceil(100).clamp(1, 3) - 1],
        }
    }
}
impl Network {
    pub fn icon(&self) -> &'static str {
        match self.strength {
            76.. => "signal_wifi_4_bar",
            51.. => "network_wifi_3_bar",
            26.. => "network_wifi_2_bar",
            _ => "network_wifi_1_bar",
        }
    }
}
impl Bluetooth {
    pub fn used(&self) -> impl Iterator<Item = &Paired> {
        self.devices.iter().filter(|d| d.connected)
    }
}
impl Battery {
    pub fn icon(&self) -> &'static str {
        const BARS: [&str; 7] =
            ["battery_0_bar", "battery_1_bar", "battery_2_bar", "battery_3_bar", "battery_4_bar", "battery_5_bar", "battery_6_bar"];
        match self.percent {
            _ if self.charging => "battery_charging_full",
            95.. => "battery_full",
            p => BARS[(p as f32 / 100.0 * 6.0).round() as usize],
        }
    }
}

const NM: &str = "org.freedesktop.NetworkManager";
const NM_PATH: &str = "/org/freedesktop/NetworkManager";
const BLUEZ: &str = "org.bluez";
const UPOWER: &str = "org.freedesktop.UPower";
/// Its new name and its old one
const PROFILES: [(&str, &str); 2] = [
    ("org.freedesktop.UPower.PowerProfiles", "/org/freedesktop/UPower/PowerProfiles"),
    ("net.hadess.PowerProfiles", "/net/hadess/PowerProfiles"),
];
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

type Props = HashMap<String, OwnedValue>;
type Managed = HashMap<OwnedObjectPath, HashMap<String, Props>>;

// ── Asking for things ───────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub enum Do {
    WifiOn(bool),
    /// Look for networks as long as this is true
    Scan(bool),
    Join(Network),
    LeaveWifi,
    Wired(bool),
    BluetoothOn(bool),
    Pair(String, bool),
    Profile(String),
}
static ORDERS: OnceLock<UnboundedSender<Do>> = OnceLock::new();
pub fn ask(d: Do) {
    if let Some(o) = ORDERS.get() {
        let _ = o.unbounded_send(d);
    }
}

fn nmcli(args: &[&str]) {
    super::launch(&[&["nmcli"], args].concat());
}
async fn set(bus: &Connection, service: &str, path: &str, interface: &str, name: &str, value: Value<'_>) {
    let Ok(path) = ObjectPath::try_from(path) else { return };
    if let Err(e) = bus.call_method(Some(service), path, Some(PROPERTIES), "Set", &(interface, name, value)).await {
        eprintln!("najm: {name}: {e}");
    }
}

async fn carry_out(bus: &Connection, news: &News, d: Do, links: &Links, scan: &mut bool) {
    match d {
        Do::WifiOn(on) => set(bus, NM, NM_PATH, NM, "WirelessEnabled", on.into()).await,
        Do::Scan(on) => {
            if on && !*scan {
                nmcli(&["device", "wifi", "rescan"]);
            }
            *scan = on;
        }
        Do::Join(n) if n.known => nmcli(&["connection", "up", "id", &n.name]),
        Do::Join(n) => nmcli(&["device", "wifi", "connect", &n.name]),
        Do::LeaveWifi => {
            if let Some(n) = &links.wifi.network {
                nmcli(&["connection", "down", "id", &n.name]);
            }
        }
        Do::Wired(on) => {
            if let Some(w) = &links.wired {
                nmcli(&["device", if on { "connect" } else { "disconnect" }, &w.interface]);
            }
        }
        Do::BluetoothOn(on) => {
            let adapters = managed(bus).await.into_iter().filter(|(_, o)| o.contains_key("org.bluez.Adapter1"));
            for (path, _) in adapters {
                set(bus, BLUEZ, &path, "org.bluez.Adapter1", "Powered", on.into()).await;
            }
        }
        Do::Pair(path, connect) => {
            // Connecting takes seconds; the news of it comes as a signal
            let (bus, news) = (bus.clone(), news.clone());
            let Ok(path) = OwnedObjectPath::try_from(path) else { return };
            std::thread::spawn(move || {
                let call = bus.call_method(Some(BLUEZ), &path, Some("org.bluez.Device1"), if connect { "Connect" } else { "Disconnect" }, &());
                if let Err(e) = zbus::block_on(call) {
                    eprintln!("najm: bluetooth: {e}");
                }
                news.send(Act::Unpair(path.to_string()));
            });
        }
        Do::Profile(p) => {
            for (service, path) in PROFILES {
                if running(bus, service).await {
                    return set(bus, service, path, service, "ActiveProfile", p.as_str().into()).await;
                }
            }
        }
    }
}

// ── Finding out ─────────────────────────────────────────────────────────

/// Asking a service that isn't running would start it, or wait for it
async fn running(bus: &Connection, service: &str) -> bool {
    let m = bus.call_method(Some("org.freedesktop.DBus"), "/", Some("org.freedesktop.DBus"), "NameHasOwner", &service).await;
    m.is_ok_and(|m| m.body().deserialize::<bool>().unwrap_or(false))
}
/// All properties of one interface of one object
async fn all(bus: &Connection, service: &str, path: &str, interface: &str) -> Props {
    let Ok(path) = ObjectPath::try_from(path) else { return Props::new() };
    let m = bus.call_method(Some(service), path, Some(PROPERTIES), "GetAll", &interface).await;
    m.ok().and_then(|m| m.body().deserialize().ok()).unwrap_or_default()
}
fn get<T: TryFrom<OwnedValue>>(p: &Props, name: &str) -> Option<T> {
    T::try_from(p.get(name)?.try_clone().ok()?).ok()
}
fn text(p: &Props, name: &str) -> String {
    get(p, name).unwrap_or_default()
}
fn yes(p: &Props, name: &str) -> bool {
    get(p, name).unwrap_or(false)
}
async fn managed(bus: &Connection) -> Managed {
    let m = bus.call_method(Some(BLUEZ), "/", Some("org.freedesktop.DBus.ObjectManager"), "GetManagedObjects", &()).await;
    m.ok().and_then(|m| m.body().deserialize().ok()).unwrap_or_default()
}

async fn access_point(bus: &Connection, path: &str) -> Option<Network> {
    let p = all(bus, NM, path, &format!("{NM}.AccessPoint")).await;
    let name = String::from_utf8(get(&p, "Ssid")?).ok().filter(|n| !n.is_empty())?;
    let flag = |k: &str| get::<u32>(&p, k).unwrap_or(0);
    // "enhanced open" encrypts without a password
    const OWE: u32 = 0x800 | 0x1000;
    let secured = flag("WpaFlags") != 0 || flag("RsnFlags") & !OWE != 0 && flag("RsnFlags") & OWE == 0 || flag("Flags") & 1 != 0 && flag("RsnFlags") & OWE == 0;
    Some(Network { name, strength: get(&p, "Strength").unwrap_or(0), secured, known: false, connected: false })
}

/// The names of the Wi-Fi networks there is a password for
async fn known(bus: &Connection) -> Vec<String> {
    let (path, interface) = (format!("{NM_PATH}/Settings"), format!("{NM}.Settings"));
    let paths: Vec<OwnedObjectPath> = get(&all(bus, NM, &path, &interface).await, "Connections").unwrap_or_default();
    let mut out = vec![];
    for p in paths {
        let m = bus.call_method(Some(NM), p, Some(format!("{interface}.Connection").as_str()), "GetSettings", &()).await;
        let settings: HashMap<String, Props> = m.ok().and_then(|m| m.body().deserialize().ok()).unwrap_or_default();
        out.extend(settings.get("802-11-wireless").and_then(|w| String::from_utf8(get(w, "ssid")?).ok()));
    }
    out
}

async fn network(bus: &Connection, to: &mut Links, scan: bool) {
    // NMDeviceType and NMDeviceState
    const ETHERNET: u32 = 1;
    const WIFI: u32 = 2;
    const UNAVAILABLE: u32 = 20;
    const DISCONNECTED: u32 = 30;
    const CONNECTED: u32 = 100;
    let nm = all(bus, NM, NM_PATH, NM).await;
    (to.wired, to.wifi) = (None, Wifi { on: yes(&nm, "WirelessEnabled"), ..Wifi::default() });
    for d in get::<Vec<OwnedObjectPath>>(&nm, "Devices").unwrap_or_default() {
        let p = all(bus, NM, &d, &format!("{NM}.Device")).await;
        let (kind, state): (u32, u32) = (get(&p, "DeviceType").unwrap_or(0), get(&p, "State").unwrap_or(0));
        if kind == ETHERNET && yes(&p, "Managed") && to.wired.as_ref().is_none_or(|w| !w.connected) {
            let w = all(bus, NM, &d, &format!("{NM}.Device.Wired")).await;
            let ip = all(bus, NM, &get::<OwnedObjectPath>(&p, "Ip4Config").map_or("/".into(), |o| o.to_string()), &format!("{NM}.IP4Config")).await;
            let first: Option<Props> = get::<Vec<Props>>(&ip, "AddressData").and_then(|a| a.into_iter().next());
            to.wired = Some(Wired {
                interface: text(&p, "Interface"),
                cable: yes(&w, "Carrier"),
                connected: state == CONNECTED,
                busy: state > DISCONNECTED && state < CONNECTED,
                address: first.map_or(String::new(), |a| text(&a, "address")),
                speed: get(&w, "Speed").unwrap_or(0),
            });
        } else if kind == WIFI {
            to.wifi.there = true;
            if state <= UNAVAILABLE {
                continue;
            }
            let w = all(bus, NM, &d, &format!("{NM}.Device.Wireless")).await;
            if state == CONNECTED
                && let Some(point) = get::<OwnedObjectPath>(&w, "ActiveAccessPoint")
            {
                to.wifi.network = access_point(bus, &point).await.map(|n| Network { connected: true, known: true, ..n });
            }
            if scan {
                let known = known(bus).await;
                let mut best: Vec<Network> = to.wifi.network.iter().cloned().collect();
                for point in get::<Vec<OwnedObjectPath>>(&w, "AccessPoints").unwrap_or_default() {
                    let Some(n) = access_point(bus, &point).await else { continue };
                    // One network can have many antennas: the strongest stands for all
                    match best.iter_mut().find(|b| b.name == n.name) {
                        Some(b) => b.strength = b.strength.max(n.strength),
                        None => best.push(Network { known: known.contains(&n.name), ..n }),
                    }
                }
                best.sort_by_key(|n| std::cmp::Reverse((n.connected, n.known, n.strength)));
                to.wifi.around = best;
            }
        }
    }
}

async fn bluetooth(bus: &Connection, to: &mut Links) {
    to.bluetooth = Bluetooth::default();
    if !running(bus, BLUEZ).await {
        return;
    }
    for (path, o) in managed(bus).await {
        if let Some(a) = o.get("org.bluez.Adapter1") {
            (to.bluetooth.there, to.bluetooth.on) = (true, to.bluetooth.on || yes(a, "Powered"));
        }
        let Some(d) = o.get("org.bluez.Device1").filter(|d| yes(d, "Paired") || yes(d, "Bonded")) else { continue };
        let about = text(d, "Icon");
        let kinds = [
            ("headset", "headphones"),
            ("headphones", "headphones"),
            ("audio", "speaker"),
            ("keyboard", "keyboard"),
            ("mouse", "mouse"),
            ("gaming", "sports_esports"),
            ("phone", "smartphone"),
            ("computer", "computer"),
        ];
        let name = [text(d, "Alias"), text(d, "Address")].into_iter().find(|n| !n.is_empty()).unwrap_or_default();
        to.bluetooth.devices.push(Paired {
            path: path.to_string(),
            name,
            icon: kinds.iter().find(|k| about.contains(k.0)).map_or("bluetooth", |k| k.1),
            connected: yes(d, "Connected"),
            battery: o.get("org.bluez.Battery1").and_then(|b| get(b, "Percentage")),
        });
    }
    to.bluetooth.devices.sort_by(|a, b| b.connected.cmp(&a.connected).then_with(|| a.name.cmp(&b.name)));
}

async fn power(bus: &Connection, to: &mut Links) {
    const CHARGING: u32 = 1;
    const FULL: u32 = 4;
    (to.battery, to.on_battery) = (None, false);
    if running(bus, UPOWER).await {
        to.on_battery = yes(&all(bus, UPOWER, "/org/freedesktop/UPower", UPOWER).await, "OnBattery");
        let p = all(bus, UPOWER, "/org/freedesktop/UPower/devices/DisplayDevice", "org.freedesktop.UPower.Device").await;
        let state: u32 = get(&p, "State").unwrap_or(0);
        let percent = get::<f64>(&p, "Percentage").filter(|_| yes(&p, "IsPresent"));
        to.battery = percent.map(|v| Battery { percent: v.round() as u32, charging: state == CHARGING || state == FULL });
    }
    for (service, path) in PROFILES {
        if running(bus, service).await {
            let p = all(bus, service, path, service).await;
            to.profile = text(&p, "ActiveProfile");
            to.profiles = get::<Vec<Props>>(&p, "Profiles").unwrap_or_default().iter().map(|x| text(x, "Profile")).collect();
            return;
        }
    }
}

pub fn watch(news: News) {
    if let Err(e) = zbus::block_on(follow(&news)) {
        eprintln!("najm: system bus: {e}");
    }
}

/// Signals that say something changed
fn matters(m: &zbus::Message) -> bool {
    let header = m.header();
    let name = header.member().map_or("", |n| n.as_str());
    name.starts_with("Interfaces") || ["Changed", "Added", "Removed"].iter().any(|e| name.ends_with(e))
}

async fn follow(news: &News) -> zbus::Result<()> {
    let (orders, mut inbox) = unbounded();
    let _ = ORDERS.set(orders);
    let bus = Connection::system().await?;
    let mut streams = futures_util::stream::SelectAll::new();
    for service in [NM, BLUEZ, UPOWER, PROFILES[0].0, PROFILES[1].0] {
        let rule = MatchRule::builder().msg_type(Type::Signal).sender(service)?.build();
        let heard = MessageStream::for_match_rule(rule, &bus, None).await?;
        streams.push(heard.filter_map(move |m| ready(m.is_ok_and(|m| matters(&m)).then_some(service))));
    }
    let mut links = Links::default();
    let mut dirty = vec![NM, BLUEZ, UPOWER];
    let mut told = None;
    let mut scan = false;
    loop {
        for service in dirty.drain(..) {
            match service {
                NM => network(&bus, &mut links, scan).await,
                BLUEZ => bluetooth(&bus, &mut links).await,
                _ => power(&bus, &mut links).await,
            }
        }
        if told.as_ref() != Some(&links) {
            told = Some(links.clone());
            if !news.send(Act::Links(Arc::new(links.clone()))) {
                return Ok(());
            }
        }
        // Somebody waiting for something to happen comes before news
        match select(inbox.next(), streams.next()).await {
            Either::Right((Some(service), _)) => dirty.push(service),
            Either::Right((None, _)) => return Ok(()),
            Either::Left((order, _)) => {
                let Some(d) = order else { continue };
                if matches!(d, Do::Scan(_)) {
                    dirty.push(NM);
                }
                carry_out(&bus, news, d, &links, &mut scan).await;
                continue;
            }
        }
        // These services talk a lot at once; let them finish, then ask once
        std::thread::sleep(Duration::from_millis(150));
        while let Some(Some(more)) = streams.next().now_or_never() {
            if !dirty.contains(&more) {
                dirty.push(more);
            }
        }
    }
}
