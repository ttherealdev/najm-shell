//! `najm devices`: a notification for every USB device that comes or goes, with Open and Eject for drives.

use anyhow::{Context, Result, bail};
use najm_core::devices::{self, Change, Device, Kind};
use serde_json::Value;
use std::process::Command;
use std::time::Duration;

pub fn list() -> Result<()> {
    println!("{}", serde_json::to_string_pretty(&devices::usb())?);
    Ok(())
}

pub fn watch(removed: bool, inputs: bool) -> Result<()> {
    // Never outlive the shell that started it
    rustix::process::set_parent_process_death_signal(Some(rustix::process::Signal::TERM))?;
    devices::watch(|change| match change {
        Change::Added(d) if inputs || !d.kind.is_input() => {
            // A drive's buttons are waited for; the next device shouldn't have to
            std::thread::spawn(move || added(&d));
        }
        Change::Removed(d) if removed && (inputs || !d.kind.is_input()) => {
            notify(&d.name, &format!("{} unplugged", d.kind.label()), d.kind.icon(), &[]);
        }
        _ => {}
    })
}

/// Show a notification; with buttons, wait and return the one that was pressed
fn notify(title: &str, body: &str, icon: &str, buttons: &[(&str, &str)]) -> Option<String> {
    let mut c = Command::new("notify-send");
    c.args(["-a", "USB", "-i", icon, "--transient"]);
    c.args(buttons.iter().map(|(id, text)| format!("--action={id}={text}")));
    let out = c.args(["--", title, body]).output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string()).filter(|s| !s.is_empty())
}

fn added(d: &Device) {
    let drive = (d.kind == Kind::Drive).then(|| wait_for_drive(&d.port)).flatten();
    let Some(drive) = drive else {
        notify(&d.name, &format!("{} connected", d.kind.label()), d.kind.icon(), &[]);
        return;
    };
    let title = drive.label.as_deref().unwrap_or(&d.name);
    let body = format!("{} · {}", if drive.label.is_some() { &d.name } else { d.kind.label() }, size(drive.bytes));
    let done = match notify(title, &body, d.kind.icon(), &[("open", "Open"), ("eject", "Eject")]).as_deref() {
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
    mounted: Option<String>,
}

/// A drive takes a moment to become a disk with readable partitions. A card reader without a card never does.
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
    let out = Command::new("lsblk").args(["-J", "-b", "-o", "PATH,SIZE,LABEL,FSTYPE,MOUNTPOINT", disk]).output().ok()?;
    let v: Value = serde_json::from_slice(&out.stdout).ok()?;
    parse_drive(disk, &v["blockdevices"][0])
}

fn parse_drive(disk: &str, v: &Value) -> Option<Drive> {
    let bytes = v["size"].as_u64().filter(|b| *b > 0)?;
    // the file system can be on the disk itself or on its partitions
    let parts = std::iter::once(v).chain(v["children"].as_array().into_iter().flatten()).filter(|p| p["fstype"].is_string());
    let text = |v: &Value| v.as_str().filter(|s| !s.is_empty()).map(String::from);
    let mut drive = Drive { disk: disk.into(), bytes, label: None, volumes: vec![] };
    for p in parts {
        drive.label = drive.label.or_else(|| text(&p["label"]));
        drive.volumes.extend(text(&p["path"]).map(|path| Volume { path, mounted: text(&p["mountpoint"]) }));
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
    // it may have been mounted by something else while the notification was up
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
    Command::new("xdg-open").arg(at).status()?;
    Ok(())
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
        let d = parse_drive("/dev/sdb", &v).unwrap();
        assert_eq!((d.label.as_deref(), d.volumes.len(), size(d.bytes).as_str()), (Some("PHOTOS"), 1, "62 GB"));
        assert_eq!(d.volumes[0].mounted.as_deref(), Some("/run/media/x/PHOTOS"));
        assert!(parse_drive("/dev/sdc", &json!({ "size": 0 })).is_none());
    }
}
