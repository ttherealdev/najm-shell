use anyhow::Result;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::net::{
    AddressFamily, RecvFlags, SocketFlags, SocketType, bind, netlink, recv, socket_with,
};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

const SETTLED: Duration = Duration::from_millis(700);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Drive,
    Phone,
    Keyboard,
    Mouse,
    Gamepad,
    Audio,
    Camera,
    Printer,
    Bluetooth,
    Network,
    Other,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Drive => "USB drive",
            Self::Phone => "Phone or camera",
            Self::Keyboard => "Keyboard",
            Self::Mouse => "Mouse",
            Self::Gamepad => "Game controller",
            Self::Audio => "Audio device",
            Self::Camera => "Webcam",
            Self::Printer => "Printer",
            Self::Bluetooth => "Bluetooth adapter",
            Self::Network => "Network adapter",
            Self::Other => "USB device",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::Drive => "drive-removable-media-usb",
            Self::Phone => "phone",
            Self::Keyboard => "input-keyboard",
            Self::Mouse => "input-mouse",
            Self::Gamepad => "input-gaming",
            Self::Audio => "audio-headphones",
            Self::Camera => "camera-web",
            Self::Printer => "printer",
            Self::Bluetooth => "bluetooth",
            Self::Network => "network-wired",
            Self::Other => "drive-removable-media-usb",
        }
    }
    pub fn is_input(self) -> bool {
        matches!(self, Self::Keyboard | Self::Mouse)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Device {
    pub port: String,
    pub name: String,
    pub kind: Kind,
    pub id: String,
}

const SYSFS: &str = "/sys/bus/usb/devices";

pub fn usb() -> Vec<Device> {
    scan(Path::new(SYSFS))
}

fn scan(root: &Path) -> Vec<Device> {
    let mut found: Vec<Device> = fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let port = e.file_name().into_string().ok()?;
            (!port.starts_with("usb") && !port.contains(':')).then(|| read(&e.path(), port))?
        })
        .collect();
    found.sort_by(|a, b| a.port.cmp(&b.port));
    found
}

fn attr(dir: &Path, name: &str) -> Option<String> {
    let v = fs::read_to_string(dir.join(name)).ok()?;
    Some(v.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|v| !v.is_empty())
}

fn read(dir: &Path, port: String) -> Option<Device> {
    let id = format!("{}:{}", attr(dir, "idVendor")?, attr(dir, "idProduct")?);
    if attr(dir, "bDeviceClass")? == "09" {
        return None;
    }
    let product = attr(dir, "product");
    let kind = kind(dir, &port, product.as_deref().unwrap_or_default());
    let maker = attr(dir, "manufacturer").filter(|m| m.chars().any(char::is_alphabetic));
    let name = match (maker, product) {
        (Some(m), Some(p)) if p.to_lowercase().contains(&m.to_lowercase()) => p,
        (Some(m), Some(p)) => format!("{m} {p}"),
        (None, Some(p)) => p,
        (Some(m), None) => format!("{m} device"),
        (None, None) => kind.label().to_string(),
    };
    Some(Device {
        port,
        name,
        kind,
        id,
    })
}

fn kind(dir: &Path, port: &str, product: &str) -> Kind {
    let prefix = format!("{port}:");
    let mut interfaces: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(&prefix))
        .map(|e| e.path())
        .collect();
    interfaces.sort();
    let class = |i: &PathBuf| attr(i, "bInterfaceClass").unwrap_or_default();
    let has = |c: &str| interfaces.iter().any(|i| class(i) == c);
    let says = |words: &[&str]| words.iter().any(|w| product.to_lowercase().contains(w));

    if has("06")
        || interfaces
            .iter()
            .any(|i| attr(i, "interface").is_some_and(|n| n == "MTP"))
    {
        return Kind::Phone;
    }
    if has("08") {
        return Kind::Drive;
    }
    if says(&["gamepad", "dualshock", "dualsense", "joystick"])
        || interfaces.iter().any(|i| has_joystick(i, 4))
    {
        return Kind::Gamepad;
    }
    for (code, kind) in [
        ("0e", Kind::Camera),
        ("07", Kind::Printer),
        ("e0", Kind::Bluetooth),
        ("01", Kind::Audio),
        ("02", Kind::Network),
    ] {
        if has(code) {
            return kind;
        }
    }
    if interfaces.iter().any(|i| i.join("net").is_dir()) {
        return Kind::Network;
    }
    if has("03") {
        if says(&["keyboard"]) {
            return Kind::Keyboard;
        }
        if says(&["mouse"]) {
            return Kind::Mouse;
        }
        let first = interfaces
            .iter()
            .filter(|i| class(i) == "03")
            .find_map(|i| match attr(i, "bInterfaceProtocol")?.as_str() {
                "01" => Some(Kind::Keyboard),
                "02" => Some(Kind::Mouse),
                _ => None,
            });
        return first.unwrap_or(Kind::Other);
    }
    Kind::Other
}

fn has_joystick(dir: &Path, depth: u8) -> bool {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .any(|e| {
            let name = e.file_name();
            name.to_string_lossy()
                .strip_prefix("js")
                .is_some_and(|n| n.parse::<u8>().is_ok())
                || depth > 0 && has_joystick(&e.path(), depth - 1)
        })
}

pub fn disk_of(port: &str) -> Option<String> {
    let device = fs::canonicalize(Path::new(SYSFS).join(port)).ok()?;
    fs::read_dir("/sys/block").ok()?.flatten().find_map(|b| {
        let at = fs::canonicalize(b.path()).ok()?;
        at.starts_with(&device)
            .then(|| b.file_name().into_string().ok())?
    })
}

#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Added(Device),
    Removed(Device),
}

pub fn watch(mut on: impl FnMut(Change)) -> Result<()> {
    let sock = socket_with(
        AddressFamily::NETLINK,
        SocketType::DGRAM,
        SocketFlags::CLOEXEC,
        Some(netlink::KOBJECT_UEVENT),
    )?;
    bind(&sock, &netlink::SocketAddrNetlink::new(0, 1))?;
    let mut known = usb();
    let mut buf = vec![0u8; 16 * 1024];
    let mut pending = false;
    let settle = Timespec::try_from(SETTLED)?;
    loop {
        let ready = poll(
            &mut [PollFd::new(&sock, PollFlags::IN)],
            pending.then_some(&settle),
        );
        match ready {
            Ok(0) => {
                pending = false;
                let now = usb();
                for c in changes(&known, &now) {
                    on(c);
                }
                known = now;
            }
            // NOTE: Too many messages at once: some were dropped, so look for ourselves.
            Ok(_) => match recv(&sock, &mut buf[..], RecvFlags::empty()) {
                Ok((n, _)) => pending |= is_usb(&buf[..n]),
                Err(rustix::io::Errno::NOBUFS) => pending = true,
                Err(rustix::io::Errno::INTR) => {}
                Err(e) => return Err(e.into()),
            },
            Err(rustix::io::Errno::INTR) => {}
            Err(e) => return Err(e.into()),
        }
    }
}

fn is_usb(message: &[u8]) -> bool {
    message
        .split(|b| *b == 0)
        .any(|field| field == b"SUBSYSTEM=usb")
}

fn changes(before: &[Device], after: &[Device]) -> Vec<Change> {
    // NOTE: Not compared by port: moving a mouse to another port is not news, a second identical mouse is.
    let mut gone = before.to_vec();
    let mut new = vec![];
    for d in after {
        match gone
            .iter()
            .position(|g| (&g.id, &g.name) == (&d.id, &d.name))
        {
            Some(i) => drop(gone.remove(i)),
            None => new.push(d.clone()),
        }
    }
    gone.into_iter()
        .map(Change::Removed)
        .chain(new.into_iter().map(Change::Added))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::home;

    fn plug(root: &Path, port: &str, maker: &str, product: &str, interfaces: &[(&str, &str)]) {
        let dir = root.join(port);
        let mut files = vec![
            ("idVendor", "0951"),
            ("idProduct", "1666"),
            ("bDeviceClass", "00"),
        ];
        files.extend(
            [("manufacturer", maker), ("product", product)]
                .into_iter()
                .filter(|(_, v)| !v.is_empty()),
        );
        fs::create_dir_all(&dir).unwrap();
        for (k, v) in files {
            fs::write(dir.join(k), format!("{v}\n")).unwrap();
        }
        for (n, (class, protocol)) in interfaces.iter().enumerate() {
            let i = dir.join(format!("{port}:1.{n}"));
            fs::create_dir_all(&i).unwrap();
            fs::write(i.join("bInterfaceClass"), format!("{class}\n")).unwrap();
            fs::write(i.join("bInterfaceProtocol"), format!("{protocol}\n")).unwrap();
        }
    }

    #[test]
    fn knows_what_things_are() {
        let h = home();
        plug(
            &h.path,
            "1-1",
            "Kingston",
            "DataTraveler 3.0",
            &[("08", "50")],
        );
        plug(
            &h.path,
            "1-2",
            "Logitech",
            "Logitech G502 Mouse",
            &[("03", "02"), ("03", "01")],
        );
        plug(
            &h.path,
            "1-3",
            "Samsung",
            "Galaxy",
            &[("06", "01"), ("08", "50")],
        );
        plug(
            &h.path,
            "1-4",
            "Sony",
            "DualSense Wireless Controller",
            &[("01", "00"), ("03", "00")],
        );
        plug(&h.path, "1-5", "", "", &[("03", "01")]);
        plug(
            &h.path,
            "1-6",
            "AsusTek",
            "AURA LED Controller",
            &[("03", "00")],
        );
        plug(&h.path, "1-7", "8BitDo", "Pro 2", &[("03", "00")]);
        fs::create_dir_all(
            h.path
                .join("1-7/1-7:1.0/0003:2DC8:6006.0001/input/input9/js0"),
        )
        .unwrap();
        plug(&h.path, "usb1", "Linux", "xHCI", &[]);
        let seen: Vec<_> = scan(&h.path)
            .into_iter()
            .map(|d| (d.name, d.kind))
            .collect();
        let want = [
            ("Kingston DataTraveler 3.0", Kind::Drive),
            ("Logitech G502 Mouse", Kind::Mouse),
            ("Samsung Galaxy", Kind::Phone),
            ("Sony DualSense Wireless Controller", Kind::Gamepad),
            ("Keyboard", Kind::Keyboard),
            ("AsusTek AURA LED Controller", Kind::Other),
            ("8BitDo Pro 2", Kind::Gamepad),
        ];
        assert_eq!(seen, want.map(|(n, k)| (n.to_string(), k)));
    }

    #[test]
    fn tells_only_what_is_new() {
        let d = |port: &str, name: &str| Device {
            port: port.into(),
            name: name.into(),
            kind: Kind::Other,
            id: "1:2".into(),
        };
        let (a, b) = (d("1-1", "a"), d("1-2", "b"));
        assert_eq!(
            changes(std::slice::from_ref(&a), &[a.clone(), b.clone()]),
            [Change::Added(b.clone())]
        );
        assert_eq!(
            changes(&[a.clone(), b.clone()], std::slice::from_ref(&b)),
            [Change::Removed(a.clone())]
        );
        assert!(changes(std::slice::from_ref(&a), &[d("1-9", "a")]).is_empty());
        assert_eq!(
            changes(std::slice::from_ref(&a), &[a.clone(), a.clone()]),
            [Change::Added(a)]
        );
    }

    #[test]
    fn reads_the_kernels_messages() {
        assert!(is_usb(
            b"add@/devices/x\0ACTION=add\0SUBSYSTEM=usb\0DEVTYPE=usb_device\0"
        ));
        assert!(!is_usb(b"add@/devices/x\0ACTION=add\0SUBSYSTEM=usbmon\0"));
    }
}
