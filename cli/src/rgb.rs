use crate::paths::state;
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::time::Duration;

const PROTOCOL: u32 = 3;
const REQUEST_CONTROLLER_COUNT: u32 = 0;
const REQUEST_CONTROLLER_DATA: u32 = 1;
const REQUEST_PROTOCOL_VERSION: u32 = 40;
const SET_CLIENT_NAME: u32 = 50;
const UPDATE_ZONE_LEDS: u32 = 1051;
const SET_CUSTOM_MODE: u32 = 1100;

struct Conn {
    s: TcpStream,
    proto: u32,
}

impl Conn {
    fn open(addr: &str) -> Result<Self> {
        let sock = addr.parse().with_context(|| format!("bad address {addr}"))?;
        let s = TcpStream::connect_timeout(&sock, Duration::from_millis(800))
            .with_context(|| format!("no OpenRGB server at {addr} (turn on its SDK server)"))?;
        s.set_read_timeout(Some(Duration::from_secs(4)))?;
        let mut c = Conn { s, proto: 0 };
        c.send(0, REQUEST_PROTOCOL_VERSION, &PROTOCOL.to_le_bytes())?;
        let (_, id, body) = c.recv()?;
        c.proto = if id == REQUEST_PROTOCOL_VERSION && body.len() >= 4 { u32_at(&body, 0).min(PROTOCOL) } else { 0 };
        c.send(0, SET_CLIENT_NAME, b"najm\0")?;
        Ok(c)
    }
    fn send(&mut self, dev: u32, id: u32, data: &[u8]) -> Result<()> {
        let mut p = Vec::with_capacity(16 + data.len());
        p.extend_from_slice(b"ORGB");
        p.extend_from_slice(&dev.to_le_bytes());
        p.extend_from_slice(&id.to_le_bytes());
        p.extend_from_slice(&(data.len() as u32).to_le_bytes());
        p.extend_from_slice(data);
        self.s.write_all(&p)?;
        Ok(())
    }
    fn recv(&mut self) -> Result<(u32, u32, Vec<u8>)> {
        let mut h = [0u8; 16];
        self.s.read_exact(&mut h)?;
        if &h[0..4] != b"ORGB" {
            bail!("not an OpenRGB server");
        }
        let (dev, id, len) = (u32_at(&h, 4), u32_at(&h, 8), u32_at(&h, 12) as usize);
        let mut body = vec![0u8; len];
        self.s.read_exact(&mut body)?;
        Ok((dev, id, body))
    }
    fn ask(&mut self, dev: u32, id: u32, data: &[u8]) -> Result<Vec<u8>> {
        self.send(dev, id, data)?;
        loop {
            let (_, got, body) = self.recv()?;
            if got == id {
                return Ok(body);
            }
        }
    }
}

fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}
impl Reader<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8]> {
        if self.i + n > self.b.len() {
            bail!("short controller data");
        }
        let s = &self.b[self.i..self.i + n];
        self.i += n;
        Ok(s)
    }
    fn u16(&mut self) -> Result<u16> {
        let s = self.take(2)?;
        Ok(u16::from_le_bytes([s[0], s[1]]))
    }
    fn u32(&mut self) -> Result<u32> {
        let s = self.take(4)?;
        Ok(u32_at(s, 0))
    }
    fn string(&mut self) -> Result<String> {
        let n = self.u16()? as usize;
        let s = self.take(n)?;
        Ok(String::from_utf8_lossy(s).trim_end_matches('\0').to_string())
    }
}

#[derive(Clone)]
pub struct Zone {
    pub index: u32,
    pub name: String,
    pub leds: u32,
    pub kind: i32,
}
#[derive(Clone)]
pub struct Device {
    pub index: u32,
    pub name: String,
    pub location: String,
    pub zones: Vec<Zone>,
}

fn parse(body: &[u8], proto: u32) -> Result<(String, String, Vec<Zone>)> {
    let mut r = Reader { b: body, i: 0 };
    r.u32()?;
    r.u32()?;
    let name = r.string()?;
    if proto >= 1 {
        r.string()?;
    }
    r.string()?;
    r.string()?;
    r.string()?;
    let location = r.string()?;
    let modes = r.u16()?;
    r.u32()?;
    for _ in 0..modes {
        r.string()?;
        r.take(4 * 4)?;
        if proto >= 3 {
            r.take(8)?;
        }
        r.take(4 * 3)?;
        if proto >= 3 {
            r.take(4)?;
        }
        r.take(8)?;
        let n = r.u16()? as usize;
        r.take(n * 4)?;
    }
    let nz = r.u16()?;
    let mut zones = vec![];
    for zi in 0..nz {
        let zname = r.string()?;
        let kind = r.u32()? as i32;
        r.take(8)?;
        let leds = r.u32()?;
        let mlen = r.u16()? as usize;
        r.take(mlen)?;
        if proto >= 4 {
            let segs = r.u16()?;
            for _ in 0..segs {
                r.string()?;
                r.take(12)?;
            }
        }
        if proto >= 5 {
            r.take(4)?;
        }
        zones.push(Zone { index: zi as u32, name: zname, leds, kind });
    }
    Ok((name, location, zones))
}

fn addr() -> String {
    cfg()["address"].as_str().filter(|s| !s.is_empty()).unwrap_or("127.0.0.1:6742").to_string()
}

fn devices_of(c: &mut Conn) -> Result<Vec<Device>> {
    let count = c.ask(0, REQUEST_CONTROLLER_COUNT, &[])?;
    let n = if count.len() >= 4 { u32_at(&count, 0) } else { 0 };
    let mut out: Vec<Device> = vec![];
    for i in 0..n {
        let body = c.ask(i, REQUEST_CONTROLLER_DATA, &c.proto.to_le_bytes())?;
        let (name, location, zones) = parse(&body, c.proto)?;
        out.push(Device { index: i, name, location, zones });
    }
    Ok(out)
}

fn config_path() -> PathBuf {
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".config")).join("najm/config.json")
}
fn cfg() -> Value {
    std::fs::read_to_string(config_path())
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .map(|v| v["rgb"].clone())
        .unwrap_or(Value::Null)
}

fn key(d: &Device, z: &Zone) -> String {
    format!("{}|{}", d.name, z.name)
}

pub fn devices() -> Result<()> {
    let mut c = Conn::open(&addr())?;
    let list = devices_of(&mut c)?;
    let mut seen = std::collections::BTreeSet::new();
    let out: Vec<Value> = list
        .iter()
        .filter(|d| seen.insert(format!("{}|{}", d.name, d.location)))
        .map(|d| {
            json!({
                "index": d.index, "name": d.name, "location": d.location,
                "zones": d.zones.iter().map(|z| json!({ "index": z.index, "name": z.name, "leds": z.leds, "kind": z.kind, "key": key(d, z) })).collect::<Vec<_>>()
            })
        })
        .collect();
    println!("{}", json!({ "devices": out, "protocol": c.proto }));
    Ok(())
}

type Rgb = (f64, f64, f64);

fn hex(s: &str) -> Option<Rgb> {
    let h = s.trim().trim_start_matches('#');
    if h.len() < 6 {
        return None;
    }
    let p = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok().map(|v| v as f64 / 255.0);
    Some((p(0)?, p(2)?, p(4)?))
}
fn to_hex(c: Rgb) -> String {
    let b = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", b(c.0), b(c.1), b(c.2))
}

fn to_hsv(c: Rgb) -> (f64, f64, f64) {
    let (r, g, b) = c;
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let d = mx - mn;
    let h = if d == 0.0 {
        0.0
    } else if mx == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if mx == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    } / 6.0;
    (h, if mx == 0.0 { 0.0 } else { d / mx }, mx)
}
fn from_hsv(h: f64, s: f64, v: f64) -> Rgb {
    let i = (h * 6.0).floor();
    let f = h * 6.0 - i;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - f * s), v * (1.0 - (1.0 - f) * s));
    match (i as i64).rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
}

fn lin(v: f64) -> f64 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}
fn gam(v: f64) -> f64 {
    if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.max(0.0).powf(1.0 / 2.4) - 0.055 }
}
fn oklab(c: Rgb) -> Rgb {
    let (r, g, b) = (lin(c.0), lin(c.1), lin(c.2));
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    (
        0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
    )
}
fn from_oklab(c: Rgb) -> Rgb {
    let l = (c.0 + 0.3963377774 * c.1 + 0.2158037573 * c.2).powi(3);
    let m = (c.0 - 0.1055613458 * c.1 - 0.0638541728 * c.2).powi(3);
    let s = (c.0 - 0.0894841775 * c.1 - 1.2914855480 * c.2).powi(3);
    (
        gam(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
        gam(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
        gam(-0.0041960863 * l - 0.7034134083 * m + 1.7076285670 * s),
    )
}
fn mix(a: Rgb, b: Rgb, t: f64, forward: bool) -> Rgb {
    let (x, y) = (oklab(a), oklab(b));
    let (ca, cb) = (x.1.hypot(x.2), y.1.hypot(y.2));
    if ca < 0.03 || cb < 0.03 {
        return from_oklab((x.0 + (y.0 - x.0) * t, x.1 + (y.1 - x.1) * t, x.2 + (y.2 - x.2) * t));
    }
    let (ha, hb) = (x.2.atan2(x.1), y.2.atan2(y.1));
    let mut dh = hb - ha;
    if forward {
        if dh < 0.0 {
            dh += std::f64::consts::TAU;
        }
    } else if dh > std::f64::consts::PI {
        dh -= std::f64::consts::TAU;
    } else if dh < -std::f64::consts::PI {
        dh += std::f64::consts::TAU;
    }
    let (l, c, h) = (x.0 + (y.0 - x.0) * t, ca + (cb - ca) * t, ha + dh * t);
    let (r, g, b) = from_oklab((l, c * h.cos(), c * h.sin()));
    let (hh, ss, _) = to_hsv((r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0)));
    from_hsv(hh, ss, 1.0)
}

fn scheme() -> Value {
    std::fs::read_to_string(state().join("scheme.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)
}

fn stops(c: &Value) -> Vec<Rgb> {
    let s = scheme();
    let role = |k: &str| s["colors"][k].as_str().and_then(hex);
    let mut out: Vec<Rgb> = match c["source"].as_str().unwrap_or("wallpaper") {
        "custom" => c["custom"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().and_then(hex)).collect()).unwrap_or_default(),
        "scheme" => ["primary", "tertiary", "secondary"].iter().filter_map(|k| role(k)).collect(),
        "accent" => role("primary").into_iter().collect(),
        _ => {
            let mut v: Vec<Rgb> = s["candidates"]
                .as_array()
                .map(|a| a.iter().filter_map(|x| x["color"].as_str().and_then(hex)).take(4).collect())
                .unwrap_or_default();
            if v.len() < 2 {
                v.extend(["primary", "tertiary"].iter().filter_map(|k| role(k)));
            }
            v
        }
    };
    if out.is_empty() {
        out.push((0.4, 0.3, 1.0));
    }
    let vivid = c["vivid"].as_f64().unwrap_or(0.75).clamp(0.0, 1.0);
    let shift = c["hue"].as_f64().unwrap_or(0.0) / 360.0;
    out = out
        .into_iter()
        .map(|col| {
            let (h, s, _) = to_hsv(col);
            let s = if s < 0.06 { s } else { s.max(vivid) };
            from_hsv((h + shift).rem_euclid(1.0), s, 1.0)
        })
        .collect();
    if c["source"].as_str().unwrap_or("wallpaper") == "wallpaper" && c["sortHue"].as_bool().unwrap_or(true) && out.len() > 2 {
        let first = to_hsv(out[0]).0;
        out.sort_by(|a, b| ((to_hsv(*a).0 - first).rem_euclid(1.0)).total_cmp(&(to_hsv(*b).0 - first).rem_euclid(1.0)));
    }
    out
}

fn paint(n: usize, c: &Value, stops: &[Rgb]) -> Vec<Rgb> {
    if n == 0 {
        return vec![];
    }
    let style = c["style"].as_str().unwrap_or("gradient");
    let forward = c["source"].as_str().unwrap_or("wallpaper") == "wallpaper" && c["sortHue"].as_bool().unwrap_or(true);
    let k = stops.len();
    let along = |t: f64, list: &[Rgb]| -> Rgb {
        if list.len() == 1 {
            return list[0];
        }
        let x = t.clamp(0.0, 1.0) * (list.len() - 1) as f64;
        let i = (x.floor() as usize).min(list.len() - 2);
        mix(list[i], list[i + 1], x - i as f64, forward)
    };
    let mut out: Vec<Rgb> = match style {
        "solid" => vec![stops[0]; n],
        "stripes" => (0..n).map(|i| stops[i * k / n.max(1) % k]).collect(),
        "mirror" => {
            let mut l = stops.to_vec();
            l.extend(stops.iter().rev().skip(1));
            (0..n).map(|i| along(if n == 1 { 0.0 } else { i as f64 / (n - 1) as f64 }, &l)).collect()
        }
        _ => (0..n).map(|i| along(if n == 1 { 0.0 } else { i as f64 / (n - 1) as f64 }, stops)).collect(),
    };
    if c["reverse"].as_bool().unwrap_or(false) {
        out.reverse();
    }
    let bright = c["brightness"].as_f64().unwrap_or(1.0).clamp(0.0, 1.0);
    out.into_iter().map(|(r, g, b)| (r * bright, g * bright, b * bright)).collect()
}

fn wanted(c: &Value, d: &Device, z: &Zone) -> bool {
    match c["targets"].as_array() {
        Some(t) if !t.is_empty() => t.iter().any(|v| v.as_str() == Some(&key(d, z))),
        _ => z.leds > 0,
    }
}

fn zone_packet(zone: u32, cols: &[Rgb]) -> Vec<u8> {
    let mut data = Vec::with_capacity(10 + cols.len() * 4);
    data.extend_from_slice(&((10 + cols.len() * 4) as u32).to_le_bytes());
    data.extend_from_slice(&zone.to_le_bytes());
    data.extend_from_slice(&(cols.len() as u16).to_le_bytes());
    for (r, g, b) in cols {
        let q = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        data.extend_from_slice(&[q(*r), q(*g), q(*b), 0]);
    }
    data
}

struct Target {
    dev: u32,
    zone: u32,
    key: String,
    cols: Vec<Rgb>,
}

fn unique(list: &[Device]) -> Vec<&Device> {
    let mut seen = std::collections::BTreeSet::new();
    list.iter().filter(|d| seen.insert(format!("{}|{}", d.name, d.location))).collect()
}

fn plan(c: &Value, list: &[Device], on: bool) -> Vec<Target> {
    let st = stops(c);
    let mut out = vec![];
    for d in unique(list) {
        for z in &d.zones {
            if z.leds == 0 {
                continue;
            }
            let lit = on && wanted(c, d, z);
            let cols = if lit { paint(z.leds as usize, c, &st) } else { vec![(0.0, 0.0, 0.0); z.leds as usize] };
            if lit || c["targets"].as_array().is_some_and(|t| !t.is_empty()) || !on {
                out.push(Target { dev: d.index, zone: z.index, key: key(d, z), cols });
            }
        }
    }
    out
}

fn settings(arg: Option<String>) -> Value {
    arg.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(cfg)
}

fn addr_of(c: &Value) -> String {
    c["address"].as_str().filter(|s| !s.is_empty()).map(String::from).unwrap_or_else(addr)
}

pub fn apply(dry: bool, given: Option<String>) -> Result<()> {
    let c = settings(given);
    let st = stops(&c);
    let mut conn = if dry { Conn::open(&addr_of(&c)).ok() } else { Some(Conn::open(&addr_of(&c))?) };
    let list = match conn.as_mut() {
        Some(k) => devices_of(k)?,
        None => vec![],
    };
    let targets = plan(&c, &list, true);
    if !dry {
        let k = conn.as_mut().unwrap();
        let mut moded = std::collections::BTreeSet::new();
        for t in &targets {
            if moded.insert(t.dev) {
                k.send(t.dev, SET_CUSTOM_MODE, &[])?;
            }
            k.send(t.dev, UPDATE_ZONE_LEDS, &zone_packet(t.zone, &t.cols))?;
        }
        let _ = k.ask(0, REQUEST_CONTROLLER_COUNT, &[]);
    }
    let zones: Vec<Value> = targets
        .iter()
        .filter(|t| wanted_key(&c, &t.key))
        .map(|t| json!({ "key": t.key, "colors": t.cols.iter().map(|x| to_hex(*x)).collect::<Vec<_>>() }))
        .collect();
    println!(
        "{}",
        json!({ "stops": st.iter().map(|x| to_hex(*x)).collect::<Vec<_>>(), "sample": paint(24, &c, &st).iter().map(|x| to_hex(*x)).collect::<Vec<_>>(), "zones": zones })
    );
    Ok(())
}

fn wanted_key(c: &Value, k: &str) -> bool {
    match c["targets"].as_array() {
        Some(t) if !t.is_empty() => t.iter().any(|v| v.as_str() == Some(k)),
        _ => true,
    }
}

pub fn off() -> Result<()> {
    let c = cfg();
    let mut conn = Conn::open(&addr_of(&c))?;
    let list = devices_of(&mut conn)?;
    let mut moded = std::collections::BTreeSet::new();
    for t in plan(&c, &list, false) {
        if !wanted_key(&c, &t.key) {
            continue;
        }
        if moded.insert(t.dev) {
            conn.send(t.dev, SET_CUSTOM_MODE, &[])?;
        }
        conn.send(t.dev, UPDATE_ZONE_LEDS, &zone_packet(t.zone, &t.cols))?;
    }
    let _ = conn.ask(0, REQUEST_CONTROLLER_COUNT, &[]);
    println!("{}", json!({ "off": true }));
    Ok(())
}

fn lerp(a: Rgb, b: Rgb, t: f64) -> Rgb {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t)
}

pub fn serve() -> Result<()> {
    use std::collections::BTreeMap;
    use std::io::BufRead;
    use std::sync::mpsc;

    let (tx, rx) = mpsc::channel::<Value>();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if let Ok(v) = serde_json::from_str::<Value>(&line) {
                if tx.send(v).is_err() {
                    break;
                }
            }
        }
    });

    let mut conn: Option<Conn> = None;
    let mut list: Vec<Device> = vec![];
    let mut moded: std::collections::BTreeSet<u32> = Default::default();
    let mut shown: BTreeMap<String, Vec<Rgb>> = BTreeMap::new();
    let mut last: Option<Value> = None;
    let mut retry_at = std::time::Instant::now();
    let mut pending = false;
    let mut closing = false;
    let out = std::io::stdout();

    let say = |v: Value| {
        let mut o = out.lock();
        let _ = writeln!(o, "{v}");
        let _ = o.flush();
    };

    loop {
        let mut msg = if std::mem::take(&mut pending) {
            None
        } else {
            match rx.recv_timeout(Duration::from_millis(if conn.is_none() && last.is_some() { 1000 } else { 60_000 })) {
                Ok(v) => Some(v),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    if closing || last.is_none() {
                        return Ok(());
                    }
                    closing = true;
                    None
                }
            }
        };
        while let Ok(v) = rx.try_recv() {
            msg = Some(v);
        }
        if let Some(m) = msg {
            if m["rescan"].as_bool().unwrap_or(false) {
                conn = None;
            }
            last = Some(m);
        }
        let Some(m) = last.clone() else { continue };
        if closing && conn.is_none() && std::time::Instant::now() < retry_at {
            return Ok(());
        }
        let c = m["cfg"].clone();
        let on = m["on"].as_bool().unwrap_or(true);
        let fade = m["fade"].as_u64().unwrap_or(260).min(2000);

        if conn.is_none() {
            if std::time::Instant::now() < retry_at {
                continue;
            }
            match Conn::open(&addr_of(&c)).and_then(|mut k| devices_of(&mut k).map(|l| (k, l))) {
                Ok((k, l)) => {
                    conn = Some(k);
                    list = l;
                    moded.clear();
                    shown.clear();
                    say(json!({ "ok": true, "devices": unique(&list).len() }));
                }
                Err(e) => {
                    retry_at = std::time::Instant::now() + Duration::from_secs(2);
                    say(json!({ "ok": false, "error": format!("{e:#}") }));
                    continue;
                }
            }
        }

        let targets = plan(&c, &list, on);
        let from: Vec<Vec<Rgb>> =
            targets.iter().map(|t| shown.get(&t.key).cloned().unwrap_or_else(|| vec![(0.0, 0.0, 0.0); t.cols.len()])).collect();
        let changed = targets
            .iter()
            .zip(&from)
            .any(|(t, f)| f.iter().zip(&t.cols).any(|(a, b)| (a.0 - b.0).abs() + (a.1 - b.1).abs() + (a.2 - b.2).abs() > 0.004));
        if !changed {
            if closing {
                return Ok(());
            }
            continue;
        }
        let frames = if closing { 1 } else { (fade / 33).max(1) as usize };
        let mut broke = false;
        'fade: for f in 1..=frames {
            let t = f as f64 / frames as f64;
            let e = 1.0 - (1.0 - t).powi(3);
            let k = conn.as_mut().unwrap();
            for (tg, fr) in targets.iter().zip(&from) {
                if moded.insert(tg.dev) && k.send(tg.dev, SET_CUSTOM_MODE, &[]).is_err() {
                    broke = true;
                    break 'fade;
                }
                let cols: Vec<Rgb> = fr.iter().zip(&tg.cols).map(|(a, b)| lerp(*a, *b, e)).collect();
                if k.send(tg.dev, UPDATE_ZONE_LEDS, &zone_packet(tg.zone, &cols)).is_err() {
                    broke = true;
                    break 'fade;
                }
                shown.insert(tg.key.clone(), cols);
            }
            if f < frames && !closing {
                if let Ok(v) = rx.recv_timeout(Duration::from_millis(33)) {
                    let mut v = v;
                    while let Ok(n) = rx.try_recv() {
                        v = n;
                    }
                    if v["rescan"].as_bool().unwrap_or(false) {
                        conn = None;
                    }
                    last = Some(v);
                    pending = true;
                    break 'fade;
                }
            }
        }
        if closing && !broke {
            let _ = conn.as_mut().map(|k| k.ask(0, REQUEST_CONTROLLER_COUNT, &[]));
            return Ok(());
        }
        if broke {
            conn = None;
            pending = true;
            retry_at = std::time::Instant::now();
            say(json!({ "ok": false, "error": "lost OpenRGB, reconnecting" }));
        }
    }
}
