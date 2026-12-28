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
    pub speed: u32,
    pub gateway: String,
    pub names: Vec<String>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wifi {
    pub there: bool,
    pub on: bool,
    pub network: Option<Network>,
    pub around: Vec<Network>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Network {
    pub name: String,
    pub strength: u8,
    pub secured: bool,
    pub known: bool,
    pub connected: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bluetooth {
    pub there: bool,
    pub on: bool,
    // NOTE: On its way on or off, says BlueZ. That takes a second; when it stays, Linux has lost hold of it.
    pub turning: bool,
    pub blocked: bool,
    pub adapter: String,
    pub name: String,
    pub visible: bool,
    pub looking: bool,
    pub devices: Vec<Paired>,
    pub nearby: Vec<Paired>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Paired {
    pub path: String,
    pub address: String,
    pub name: String,
    pub icon: &'static str,
    pub connected: bool,
    pub battery: Option<u8>,
    pub trusted: bool,
    pub blocked: bool,
    // NOTE: From 0 to 4, and only while it is being looked for. The real number changes all the time.
    pub strength: u8,
}
// NOTE: What a device wants to know before it pairs.
#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub path: String,
    pub wants: Wants,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Wants {
    Same(String),
    Typed(String),
    Code { digits: bool },
    Yes,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Battery {
    pub percent: u32,
    pub charging: bool,
    pub left: Option<u32>,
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
const PROFILES: [(&str, &str); 2] = [
    ("org.freedesktop.UPower.PowerProfiles", "/org/freedesktop/UPower/PowerProfiles"),
    ("net.hadess.PowerProfiles", "/net/hadess/PowerProfiles"),
];
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

type Props = HashMap<String, OwnedValue>;
type Managed = HashMap<OwnedObjectPath, HashMap<String, Props>>;

#[derive(Clone, Debug)]
pub enum Do {
    WifiOn(bool),
    Scan(bool),
    Join(Network),
    LeaveWifi,
    Wired(bool),
    BluetoothOn(bool),
    Pair(String, bool),
    PairNew(String),
    Look(bool),
    Visible(bool),
    Rename(String, String),
    Trust(String, bool),
    Block(String, bool),
    Forget(String),
    Answer(Option<String>),
    Refuse(String),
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

async fn carry_out(bus: &Connection, news: &News, d: Do, links: &Links) {
    match d {
        Do::WifiOn(on) => set(bus, NM, NM_PATH, NM, "WirelessEnabled", on.into()).await,
        Do::Scan(on) => {
            if on {
                nmcli(&["device", "wifi", "rescan"]);
            }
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
            if on && links.bluetooth.blocked {
                unblock();
            }
            let body = (ADAPTER, "Powered", Value::from(on));
            let done = bus.call_method(Some(BLUEZ), links.bluetooth.adapter.as_str(), Some(PROPERTIES), "Set", &body).await;
            news.send(Act::Tried(String::new(), done.err().and_then(trouble)));
        }
        Do::Pair(path, connect) => patiently(bus, news, path, if connect { vec![Step::Call("Connect")] } else { vec![Step::Call("Disconnect")] }),
        // NOTE: Trusted, or it would have to ask each time it comes back.
        Do::PairNew(path) => {
            adapter(bus, links, "StopDiscovery").await;
            patiently(bus, news, path, vec![Step::Call("Pair"), Step::Trust, Step::Call("Connect")]);
        }
        Do::Look(on) => {
            if on {
                set(bus, BLUEZ, &links.bluetooth.adapter, ADAPTER, "Pairable", true.into()).await;
            }
            adapter(bus, links, if on { "StartDiscovery" } else { "StopDiscovery" }).await;
        }
        Do::Visible(on) => {
            let a = &links.bluetooth.adapter;
            if on {
                set(bus, BLUEZ, a, ADAPTER, "DiscoverableTimeout", 180u32.into()).await;
                set(bus, BLUEZ, a, ADAPTER, "Pairable", true.into()).await;
            }
            set(bus, BLUEZ, a, ADAPTER, "Discoverable", on.into()).await;
        }
        Do::Rename(path, name) => {
            let (path, of) = if path.is_empty() { (links.bluetooth.adapter.clone(), ADAPTER) } else { (path, DEVICE) };
            set(bus, BLUEZ, &path, of, "Alias", name.as_str().into()).await;
        }
        Do::Trust(path, on) => set(bus, BLUEZ, &path, DEVICE, "Trusted", on.into()).await,
        Do::Block(path, on) => set(bus, BLUEZ, &path, DEVICE, "Blocked", on.into()).await,
        Do::Forget(path) => {
            let Ok(path) = OwnedObjectPath::try_from(path) else { return };
            if let Err(e) = bus.call_method(Some(BLUEZ), links.bluetooth.adapter.as_str(), Some(ADAPTER), "RemoveDevice", &path).await {
                eprintln!("najm: bluetooth: {e}");
            }
        }
        Do::Answer(said) => agent::answer(said),
        Do::Refuse(path) => {
            agent::answer(None);
            let _ = bus.call_method(Some(BLUEZ), path.as_str(), Some(DEVICE), "CancelPairing", &()).await;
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

const ADAPTER: &str = "org.bluez.Adapter1";
const DEVICE: &str = "org.bluez.Device1";

async fn adapter(bus: &Connection, links: &Links, what: &str) {
    if let Err(e) = bus.call_method(Some(BLUEZ), links.bluetooth.adapter.as_str(), Some(ADAPTER), what, &()).await
        && what != "StopDiscovery"
    {
        eprintln!("najm: bluetooth: {e}");
    }
}
enum Step {
    Call(&'static str),
    Trust,
}
// NOTE: A device may take half a minute to answer, or wait for a code to be typed: never on the thread that
// tells everything else.
fn patiently(bus: &Connection, news: &News, path: String, steps: Vec<Step>) {
    let (bus, news) = (bus.clone(), news.clone());
    std::thread::spawn(move || {
        let done = zbus::block_on(async {
            for s in steps {
                match s {
                    Step::Trust => set(&bus, BLUEZ, &path, DEVICE, "Trusted", true.into()).await,
                    Step::Call(what) => drop(bus.call_method(Some(BLUEZ), path.as_str(), Some(DEVICE), what, &()).await?),
                }
            }
            zbus::Result::Ok(())
        });
        news.send(Act::Tried(path, done.err().and_then(trouble)));
    });
}
// NOTE: After airplane mode the kernel itself keeps it off, and BlueZ may not change that. The one who sits
// at the computer may: this is what `rfkill unblock bluetooth` does.
fn unblock() {
    use std::io::Write;
    const BLUETOOTH: u8 = 2;
    const ALL_OF_THEM: u8 = 3;
    let done = std::fs::OpenOptions::new().write(true).open("/dev/rfkill").and_then(|mut f| f.write_all(&[0, 0, 0, 0, BLUETOOTH, ALL_OF_THEM, 0, 0]));
    if let Err(e) = done {
        eprintln!("najm: /dev/rfkill: {e}");
    }
    std::thread::sleep(Duration::from_millis(300));
}
fn trouble(e: zbus::Error) -> Option<String> {
    eprintln!("najm: bluetooth: {e}");
    let zbus::Error::MethodError(name, about, _) = &e else { return Some("Bluetooth didn't answer".to_string()) };
    in_words(name, about.as_deref().unwrap_or_default())
}
pub const STUCK: &str = "The adapter is stuck: Linux lost hold of it. Restart the computer to free it";
fn in_words(name: &str, about: &str) -> Option<String> {
    let has = |words: &[&str]| words.iter().any(|w| name.contains(w) || about.contains(w));
    if has(&["AlreadyConnected", "NotConnected", "AlreadyExists", "InProgress"]) {
        return None;
    }
    Some(
        if has(&["AuthenticationCanceled", "AuthenticationRejected"]) {
            "Pairing was refused"
        } else if has(&["AuthenticationFailed"]) {
            "The code was wrong, or it forgot this computer: forget it here and pair again"
        } else if has(&["AuthenticationTimeout"]) {
            "Nobody confirmed the code in time"
        } else if has(&["page-timeout", "Host is down", "ConnectionAttemptFailed", "le-connection-abort"]) {
            "It didn't answer. Is it on, close by, and not connected to something else?"
        } else if has(&["profile-unavailable", "NotAvailable"]) {
            "It connected, but offers nothing this computer can use"
        } else if has(&["Error.Busy", "Timed out", "NoReply"]) {
            STUCK
        } else if has(&["Blocked"]) {
            "It is switched off by airplane mode or a key on the keyboard"
        } else if has(&["NotReady"]) {
            "Bluetooth is off"
        } else {
            return Some(format!("It didn't work: {}", if about.is_empty() { name } else { about }));
        }
        .into(),
    )
}

// NOTE: Asking a service that isn't running would start it, or wait for it.
async fn running(bus: &Connection, service: &str) -> bool {
    let m = bus.call_method(Some("org.freedesktop.DBus"), "/", Some("org.freedesktop.DBus"), "NameHasOwner", &service).await;
    m.is_ok_and(|m| m.body().deserialize::<bool>().unwrap_or(false))
}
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
    const OWE: u32 = 0x800 | 0x1000;
    let secured = flag("WpaFlags") != 0 || flag("RsnFlags") & !OWE != 0 && flag("RsnFlags") & OWE == 0 || flag("Flags") & 1 != 0 && flag("RsnFlags") & OWE == 0;
    Some(Network { name, strength: get(&p, "Strength").unwrap_or(0), secured, known: false, connected: false })
}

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
                gateway: text(&ip, "Gateway"),
                names: get::<Vec<Props>>(&ip, "NameserverData").unwrap_or_default().iter().map(|n| text(n, "address")).collect(),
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
    let mut all: Vec<_> = managed(bus).await.into_iter().collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    for (path, o) in all {
        let b = &mut to.bluetooth;
        // NOTE: Of two adapters the one that is on; the first when none is.
        if let Some(a) = o.get(ADAPTER).filter(|a| !b.there || !b.on && yes(a, "Powered")) {
            (b.there, b.on, b.adapter) = (true, yes(a, "Powered"), path.to_string());
            let power = text(a, "PowerState");
            (b.turning, b.blocked) = (power.ends_with("ing"), power == "off-blocked");
            (b.name, b.visible, b.looking) = (text(a, "Alias"), yes(a, "Discoverable"), yes(a, "Discovering"));
        }
        let Some(d) = o.get(DEVICE) else { continue };
        let ours = yes(d, "Paired") || yes(d, "Bonded");
        let name = text(d, "Alias");
        let address = text(d, "Address");
        // NOTE: Without a name BlueZ gives the address with dashes: some neighbour's sensor, nothing to pair.
        let nameless = name.is_empty() || name.replace('-', ":") == address;
        let strength = get::<i16>(d, "RSSI").map_or(0, |v| match v {
            -60.. => 4,
            -70.. => 3,
            -80.. => 2,
            _ => 1,
        });
        if !ours && (nameless || strength == 0) {
            continue;
        }
        let one = Paired {
            path: path.to_string(),
            name: if nameless { address.clone() } else { name },
            address,
            icon: icon_of(&text(d, "Icon"), get(d, "Class").unwrap_or(0)),
            connected: yes(d, "Connected"),
            battery: o.get("org.bluez.Battery1").and_then(|b| get(b, "Percentage")),
            trusted: yes(d, "Trusted"),
            blocked: yes(d, "Blocked"),
            strength,
        };
        if ours { b.devices.push(one) } else { b.nearby.push(one) }
    }
    let by_name = |a: &Paired, b: &Paired| a.name.to_lowercase().cmp(&b.name.to_lowercase());
    to.bluetooth.devices.sort_by(|a, b| b.connected.cmp(&a.connected).then_with(|| by_name(a, b)));
    to.bluetooth.nearby.sort_by(|a, b| b.strength.cmp(&a.strength).then_with(|| by_name(a, b)));
}
fn icon_of(about: &str, class: u32) -> &'static str {
    let kinds = [
        ("headset", "headphones"),
        ("headphones", "headphones"),
        ("audio", "speaker"),
        ("keyboard", "keyboard"),
        ("mouse", "mouse"),
        ("tablet", "draw"),
        ("gaming", "sports_esports"),
        ("phone", "smartphone"),
        ("computer", "computer"),
        ("printer", "print"),
        ("camera", "photo_camera"),
        ("video-display", "tv"),
    ];
    let by_class = || match (class >> 8) & 0x1f {
        1 => "computer",
        2 => "smartphone",
        4 => "headphones",
        5 => "keyboard",
        6 => "print",
        7 => "watch",
        _ => "bluetooth",
    };
    kinds.iter().find(|k| about.contains(k.0)).map_or_else(by_class, |k| k.1)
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
        // NOTE: In steps of five minutes: it changes all the time, and each change draws the bar again.
        let left = get::<i64>(&p, "TimeToEmpty").filter(|s| *s > 0).map(|s| (s as u32).div_ceil(300) * 5);
        to.battery = percent.map(|v| Battery { percent: v.round() as u32, charging: state == CHARGING || state == FULL, left });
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

// NOTE: By where it comes from. Every stream hears every signal, whatever sender it was made for: the bus
// knows them by numbers, not by these names.
fn whose(path: &str) -> &'static str {
    if path == "/" || path.starts_with("/org/bluez") {
        BLUEZ
    } else if path.contains("UPower") || path.starts_with("/net/hadess") {
        UPOWER
    } else {
        NM
    }
}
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
        streams.push(heard.filter_map(|m| ready(m.ok().filter(matters).and_then(|m| Some(whose(m.header().path()?.as_str()))))));
    }
    let mut links = Links::default();
    if let Err(e) = bus.object_server().at(agent::PATH, agent::Agent(news.clone())).await {
        eprintln!("najm: bluetooth: {e}");
    }
    let mut known = String::new();
    let mut dirty = vec![NM, BLUEZ, UPOWER];
    let mut told = None;
    let mut scan = false;
    loop {
        // NOTE: Told after each, the network first: nothing waits for a slower one behind it.
        dirty.sort_by_key(|s| (*s != NM, *s == BLUEZ));
        for service in dirty.drain(..) {
            match service {
                NM => network(&bus, &mut links, scan).await,
                BLUEZ => bluetooth(&bus, &mut links).await,
                _ => power(&bus, &mut links).await,
            }
            if told.as_ref() != Some(&links) {
                told = Some(links.clone());
                if !news.send(Act::Links(Arc::new(links.clone()))) {
                    return Ok(());
                }
            }
        }
        // NOTE: BlueZ forgets who answers for the user when it starts again.
        if known != links.bluetooth.adapter {
            known = links.bluetooth.adapter.clone();
            if !known.is_empty() {
                agent::register(&bus).await;
            }
        }
        match select(inbox.next(), streams.next()).await {
            Either::Right((Some(service), _)) => dirty.push(service),
            Either::Right((None, _)) => return Ok(()),
            Either::Left((order, _)) => {
                let Some(d) = order else { continue };
                if let Do::Scan(on) = d {
                    dirty.push(NM);
                    if on == std::mem::replace(&mut scan, on) {
                        continue;
                    }
                }
                // NOTE: Each on its own: a Bluetooth adapter that hangs must not keep Wi-Fi waiting.
                let (bus, news, links) = (bus.clone(), news.clone(), links.clone());
                std::thread::spawn(move || zbus::block_on(carry_out(&bus, &news, d, &links)));
                continue;
            }
        }
        std::thread::sleep(Duration::from_millis(if links.bluetooth.looking { 400 } else { 150 }));
        while let Some(Some(more)) = streams.next().now_or_never() {
            if !dirty.contains(&more) {
                dirty.push(more);
            }
        }
    }
}

// NOTE: The one BlueZ asks while pairing: whether two codes are the same, or for a code. Without it only
// devices that ask nothing can be paired.
mod agent {
    use super::*;
    use futures_channel::oneshot::{Sender, channel};
    use std::sync::Mutex;
    use zbus::fdo::{Error, Result};

    pub const PATH: &str = "/org/najm/agent";
    static WAITING: Mutex<Option<Sender<Option<String>>>> = Mutex::new(None);

    pub fn answer(said: Option<String>) {
        if let Some(to) = WAITING.lock().ok().and_then(|mut w| w.take()) {
            let _ = to.send(said);
        }
    }
    pub async fn register(bus: &Connection) {
        let Ok(path) = ObjectPath::try_from(PATH) else { return };
        for (what, body) in [("RegisterAgent", true), ("RequestDefaultAgent", false)] {
            let (to, manager) = ("/org/bluez", Some("org.bluez.AgentManager1"));
            let done = if body { bus.call_method(Some(BLUEZ), to, manager, what, &(&path, "KeyboardDisplay")).await } else { bus.call_method(Some(BLUEZ), to, manager, what, &(&path)).await };
            if let Err(e) = done {
                eprintln!("najm: bluetooth: {what}: {e}");
            }
        }
    }

    pub struct Agent(pub News);
    impl Agent {
        fn tell(&self, path: &str, wants: Wants) {
            self.0.send(Act::Asked(Some(Question { path: path.into(), wants })));
        }
        async fn ask(&self, path: &str, wants: Wants) -> Result<String> {
            let (to, said) = channel();
            if let Ok(mut w) = WAITING.lock() {
                *w = Some(to);
            }
            self.tell(path, wants);
            let said = said.await.ok().flatten();
            self.0.send(Act::Asked(None));
            said.ok_or_else(|| Error::AccessDenied("the user said no".into()))
        }
    }
    #[zbus::interface(name = "org.bluez.Agent1")]
    impl Agent {
        async fn request_confirmation(&self, device: OwnedObjectPath, passkey: u32) -> Result<()> {
            self.ask(&device, Wants::Same(format!("{passkey:06}"))).await.map(drop)
        }
        async fn request_authorization(&self, device: OwnedObjectPath) -> Result<()> {
            self.ask(&device, Wants::Yes).await.map(drop)
        }
        // NOTE: Only a device that is paired already gets this far.
        async fn authorize_service(&self, _device: OwnedObjectPath, _uuid: String) -> Result<()> {
            Ok(())
        }
        async fn request_pin_code(&self, device: OwnedObjectPath) -> Result<String> {
            self.ask(&device, Wants::Code { digits: false }).await
        }
        async fn request_passkey(&self, device: OwnedObjectPath) -> Result<u32> {
            let said = self.ask(&device, Wants::Code { digits: true }).await?;
            said.trim().parse().map_err(|_| Error::InvalidArgs("not a number".into()))
        }
        async fn display_passkey(&self, device: OwnedObjectPath, passkey: u32, _entered: u16) {
            self.tell(&device, Wants::Typed(format!("{passkey:06}")));
        }
        async fn display_pin_code(&self, device: OwnedObjectPath, pincode: String) -> Result<()> {
            self.tell(&device, Wants::Typed(pincode));
            Ok(())
        }
        async fn cancel(&self) {
            answer(None);
            self.0.send(Act::Asked(None));
        }
        async fn release(&self) {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_went_wrong() {
        let say = |name: &str, about: &str| in_words(name, about).unwrap_or_default();
        assert!(say("org.bluez.Error.Failed", "br-connection-page-timeout").starts_with("It didn't answer"));
        assert!(say("org.bluez.Error.AuthenticationFailed", "Authentication Failed").contains("pair again"));
        assert!(say("org.bluez.Error.Failed", "odd thing").ends_with("odd thing"));
        assert_eq!(in_words("org.bluez.Error.AlreadyConnected", ""), None);
        assert_eq!(in_words("org.bluez.Error.Busy", "").as_deref(), Some(STUCK));
    }

    #[test]
    fn knows_whose_signal_it_is() {
        assert_eq!((whose("/"), whose("/org/bluez/hci0/dev_1")), (BLUEZ, BLUEZ));
        assert_eq!((whose("/org/freedesktop/UPower/PowerProfiles"), whose("/net/hadess/PowerProfiles")), (UPOWER, UPOWER));
        assert_eq!((whose("/org/freedesktop/NetworkManager/Devices/3"), whose("/org/freedesktop")), (NM, NM));
    }

    #[test]
    fn knows_a_device_by_its_class_too() {
        assert_eq!((icon_of("audio-headset", 0), icon_of("", 0x5a020c), icon_of("", 0)), ("headphones", "smartphone", "bluetooth"));
    }
}
