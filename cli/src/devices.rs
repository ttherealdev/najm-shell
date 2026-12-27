use anyhow::{Context, Result, bail};
use najm_core::devices::{self, Change, Device, Kind};
use serde_json::Value;
use std::process::Command;
use std::time::Duration;

// NOTE: Whether the shell listens: then it shows phones itself, and has a window for the rest.
static TOLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn list() -> Result<()> {
    println!("{}", serde_json::to_string_pretty(&devices::usb())?);
    Ok(())
}

// NOTE: Every device with all that is known about it, for the shell's window.
pub fn info() -> Result<()> {
    let all: Vec<_> = devices::usb().iter().map(|d| {
        let mut all = devices::details(d);
        if d.kind == Kind::Drive {
            all.drive = devices::disk_of(&d.port).and_then(|disk| read_drive(&format!("/dev/{disk}"))).map(|d| d.told());
        }
        all
    }).collect();
    println!("{}", serde_json::to_string(&all)?);
    Ok(())
}
fn at(port: &str) -> Result<Drive> {
    let disk = devices::disk_of(port).context("It isn't there any more")?;
    read_drive(&format!("/dev/{disk}")).context("There is nothing readable on it")
}
pub fn open_at(port: &str) -> Result<()> {
    let device = devices::usb().into_iter().find(|d| d.port == port).context("It isn't there any more")?;
    if device.kind == Kind::Phone { open_phone() } else { open(&at(port)?) }
}
pub fn eject_at(port: &str) -> Result<()> {
    eject(&at(port)?)
}

// NOTE: Phones speak MTP, which GNOME's file layer turns into a folder.
fn open_phone() -> Result<()> {
    let gio = |args: &[&str]| Command::new("gio").args(args).output().context("gio is needed to read phones (Arch: glib2, NixOS: glib)");
    let listed = gio(&["mount", "-li"])?;
    let listed = String::from_utf8_lossy(&listed.stdout).into_owned();
    let phone = listed.lines().find_map(|l| l.trim().strip_prefix("activation_root=").filter(|r| r.starts_with("mtp://") || r.starts_with("gphoto2://")));
    let phone = phone.context("Unlock the phone, and choose \"File transfer\" in its USB notification")?;
    let done = gio(&["mount", phone])?;
    let said = String::from_utf8_lossy(&done.stderr).into_owned();
    if !done.status.success() && !said.contains("already mounted") {
        bail!("The phone said no: unlock it and allow access");
    }
    let base = std::path::PathBuf::from(std::env::var("XDG_RUNTIME_DIR").unwrap_or_default()).join("gvfs");
    let folder = std::fs::read_dir(&base).into_iter().flatten().flatten().map(|e| e.path()).find(|p| {
        let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
        name.starts_with("mtp:") || name.starts_with("gphoto2:")
    });
    show(&folder.map_or(phone.to_string(), |f| f.to_string_lossy().into_owned()))
}

// NOTE: xdg-open may stay for as long as the file manager is open: nobody waits for it.
fn show(at: &str) -> Result<()> {
    use std::process::Stdio;
    Command::new("setsid").args(["-f", "xdg-open", at]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().context("xdg-open isn't installed")?;
    Ok(())
}

pub fn watch(removed: bool, inputs: bool, shell: bool) -> Result<()> {
    rustix::process::set_parent_process_death_signal(Some(rustix::process::Signal::TERM))?;
    if shell {
        TOLD.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    devices::watch(|change| {
        if shell {
            println!("changed -");
        }
        match change {
        Change::Added(d) if shell && d.kind == Kind::Phone => println!("added {}", d.port),
        Change::Added(d) if inputs || !d.kind.is_input() => {
            std::thread::spawn(move || added(&d));
        }
        Change::Removed(d) if removed && (inputs || !d.kind.is_input()) => {
            notify(&d.name, &format!("{} unplugged", d.kind.label()), d.kind.icon(), &[]);
        }
        _ => {}
        }
    })
}

fn notify(title: &str, body: &str, icon: &str, buttons: &[(&str, &str)]) -> Option<String> {
    let mut c = Command::new("notify-send");
    c.args(["-a", "USB", "-i", icon, "--transient"]);
    c.args(buttons.iter().map(|(id, text)| format!("--action={id}={text}")));
    let out = c.args(["--", title, body]).output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string()).filter(|s| !s.is_empty())
}

fn added(d: &Device) {
    let drive = (d.kind == Kind::Drive).then(|| wait_for_drive(&d.port)).flatten();
    let told = TOLD.load(std::sync::atomic::Ordering::Relaxed);
    let more: &[(&str, &str)] = if told { &[("more", "Show")] } else { &[] };
    let Some(drive) = drive else {
        let title = if d.kind == Kind::Gamepad { "Ready to play".into() } else { format!("{} connected", d.kind.label()) };
        if notify(&d.name, &title, d.kind.icon(), more).as_deref() == Some("more") {
            println!("show {}", d.port);
        }
        return;
    };
    let title = drive.label.as_deref().unwrap_or(&d.name);
    let body = format!("{} · {}", if drive.label.is_some() { &d.name } else { d.kind.label() }, size(drive.bytes));
    let done = match notify(title, &body, d.kind.icon(), &[&[("open", "Open"), ("eject", "Eject")], more].concat()).as_deref() {
        Some("more") => {
            println!("show {}", d.port);
            Ok(())
        }
        Some("open") => open(&drive),
        Some("eject") => eject(&drive).map(|()| {
            notify(title, "Safe to unplug", d.kind.icon(), &[]);
        }),
        _ => Ok(()),
    };
    if let Err(e) = done {
        notify(title, &format!("{e:#}"), "dialog-error", &[]);
    }
}

struct Drive {
    disk: String,
    bytes: u64,
    label: Option<String>,
    volumes: Vec<Volume>,
}
struct Volume {
    path: String,
    system: String,
    mounted: Option<String>,
    used: Option<u64>,
}
impl Drive {
    fn told(self) -> devices::Drive {
        let label = self.label.unwrap_or_default();
        let first = self.volumes.into_iter().next();
        let (volume, system, mounted, used) = first.map(|v| (v.path, v.system, v.mounted, v.used)).unwrap_or_default();
        devices::Drive { disk: self.disk, volume, label, system, bytes: self.bytes, used, mounted: mounted.map(Into::into) }
    }
}

fn wait_for_drive(port: &str) -> Option<Drive> {
    let mut last = None;
    for _ in 0..12 {
        last = devices::disk_of(port).and_then(|disk| read_drive(&format!("/dev/{disk}")));
        if last.as_ref().is_some_and(|d| !d.volumes.is_empty()) {
            break;
        }
        std::thread::sleep(Duration::from_millis(400));
    }
    last
}

fn read_drive(disk: &str) -> Option<Drive> {
    let out = Command::new("lsblk").args(["-J", "-b", "-o", "PATH,SIZE,LABEL,FSTYPE,MOUNTPOINT,FSUSED", disk]).output().ok()?;
    let v: Value = serde_json::from_slice(&out.stdout).ok()?;
    parse_drive(disk, v["blockdevices"].as_array()?)
}

// NOTE: lsblk puts the partitions inside the disk or beside it, depending on its version and the columns.
fn parse_drive(disk: &str, all: &[Value]) -> Option<Drive> {
    let bytes = all.first()?["size"].as_u64().filter(|b| *b > 0)?;
    let parts = all.iter().flat_map(|v| std::iter::once(v).chain(v["children"].as_array().into_iter().flatten())).filter(|p| p["fstype"].is_string());
    let text = |v: &Value| v.as_str().filter(|s| !s.is_empty()).map(String::from);
    let mut drive = Drive { disk: disk.into(), bytes, label: None, volumes: vec![] };
    for p in parts {
        drive.label = drive.label.or_else(|| text(&p["label"]));
        drive.volumes.extend(text(&p["path"]).map(|path| {
            let used = p["fsused"].as_u64().or_else(|| p["fsused"].as_str()?.parse().ok());
            Volume { path, system: text(&p["fstype"]).unwrap_or_default(), mounted: text(&p["mountpoint"]), used }
        }));
    }
    Some(drive)
}

fn udisks(action: &str, device: &str) -> Result<String> {
    let out = Command::new("udisksctl").args([action, "--no-user-interaction", "-b", device]).output().context("udisks isn't installed")?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).trim().to_string());
    }
    let err = String::from_utf8_lossy(&out.stderr);
    if err.contains("busy") {
        bail!("Something is still using it");
    }
    bail!("{}", err.lines().last().unwrap_or("That didn't work").rsplit(": ").next().unwrap_or_default().trim())
}

fn open(d: &Drive) -> Result<()> {
    let now = read_drive(&d.disk).context("It isn't there any more")?;
    let volume = now.volumes.first().context("There is nothing readable on it")?;
    let at = match &volume.mounted {
        Some(at) => at.clone(),
        None => {
            udisks("mount", &volume.path)?;
            let again = read_drive(&d.disk).and_then(|d| d.volumes.into_iter().next()?.mounted);
            again.context("It was mounted, but not found")?
        }
    };
    show(&at)
}

fn eject(d: &Drive) -> Result<()> {
    let now = read_drive(&d.disk).context("It isn't there any more")?;
    for v in now.volumes.iter().filter(|v| v.mounted.is_some()) {
        udisks("unmount", &v.path)?;
    }
    udisks("power-off", &d.disk).map(drop)
}

fn size(bytes: u64) -> String {
    let gb = bytes as f64 / 1e9;
    match gb {
        g if g >= 1000.0 => format!("{:.1} TB", g / 1000.0),
        g if g >= 1.0 => format!("{g:.0} GB"),
        g => format!("{:.0} MB", g * 1000.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn finds_the_volumes_of_a_drive() {
        let v = json!({ "path": "/dev/sdb", "size": 61530439680u64, "label": null, "fstype": null, "mountpoint": null, "children": [
            { "path": "/dev/sdb1", "size": 1, "label": null, "fstype": null, "mountpoint": null },
            { "path": "/dev/sdb2", "size": 2, "label": "PHOTOS", "fstype": "exfat", "mountpoint": "/run/media/x/PHOTOS" },
        ]});
        let flat = [json!({ "path": "/dev/sdb", "size": 62914560000u64, "label": null, "fstype": null }), json!({ "path": "/dev/sdb1", "size": 1, "label": "STICK", "fstype": "vfat", "mountpoint": null, "fsused": null })];
        let told = parse_drive("/dev/sdb", &flat).unwrap().told();
        assert_eq!((told.label.as_str(), told.volume.as_str(), told.system.as_str(), told.mounted), ("STICK", "/dev/sdb1", "vfat", None));
        let d = parse_drive("/dev/sdb", &[v]).unwrap();
        assert_eq!((d.label.as_deref(), d.volumes.len(), size(d.bytes).as_str()), (Some("PHOTOS"), 1, "62 GB"));
        assert_eq!(d.volumes[0].mounted.as_deref(), Some("/run/media/x/PHOTOS"));
        assert!(parse_drive("/dev/sdc", &[json!({ "size": 0 })]).is_none());
    }
}
