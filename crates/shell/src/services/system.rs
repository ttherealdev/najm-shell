//! What the computer is doing, from `najm sys stream`. It runs only while somebody looks.

use super::{Helper, News, cli};
use crate::act::Act;
use crate::monitor::Do;
use serde::Deserialize;
use std::process::{Command, Stdio};
use std::sync::Arc;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Stats {
    pub cpu: Cpu,
    pub mem: Mem,
    pub gpu: Option<Gpu>,
    pub net: Net,
    pub io: Io,
    pub disks: Vec<Disk>,
    pub disk_temp: Option<f32>,
    pub load: Vec<f32>,
    pub host: String,
    pub os: String,
    pub kernel: String,
    pub uptime: f64,
    pub tasks: u32,
    pub threads: u32,
    pub procs: Vec<Proc>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Cpu {
    pub total: f32,
    pub cores: Vec<f32>,
    pub count: f32,
    /// MHz
    pub freq: f32,
    pub name: String,
    pub temp: Option<f32>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Mem {
    pub total: f64,
    pub used: f64,
    pub cached: f64,
    pub swap_total: f64,
    pub swap_used: f64,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Gpu {
    pub busy: f32,
    pub temp: Option<f32>,
    pub vram_total: Option<f64>,
    pub vram_used: Option<f64>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Net {
    pub iface: String,
    pub rx: f64,
    pub tx: f64,
    pub rx_total: f64,
    pub tx_total: f64,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Io {
    pub read: f64,
    pub write: f64,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Disk {
    pub mount: String,
    pub dev: String,
    pub used: f64,
    pub total: f64,
}
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Proc {
    pub pid: i64,
    pub ppid: i64,
    pub name: String,
    pub cmd: String,
    pub user: String,
    /// R, S, D, Z, T or I
    pub state: String,
    pub cpu: f32,
    pub mem: f64,
    pub mem_pct: f32,
    pub threads: u32,
    /// Seconds since 1970
    pub start: f64,
    /// How many of them, when they are shown as one
    #[serde(skip)]
    pub count: u32,
}

pub fn watch(every: u32, news: News) -> Option<Helper> {
    let args = ["sys", "stream", "--interval", &every.to_string(), "--procs", "400"];
    let mut h = Helper::start(Command::new(cli::program()).args(args).stdout(Stdio::piped()))?;
    h.lines(move |line| match serde_json::from_str::<Stats>(&line) {
        Ok(s) => news.send(Act::Monitor(Do::Now(Arc::new(s)))),
        Err(_) => true,
    });
    Some(h)
}

/// "5.3 GB"
pub fn bytes(b: f64) -> String {
    let (mut b, mut unit) = (b, 0);
    while b >= 1024.0 && unit < 4 {
        (b, unit) = (b / 1024.0, unit + 1);
    }
    let digits = if unit > 0 && b < 10.0 { 1 } else { 0 };
    format!("{b:.digits$} {}", ["B", "KB", "MB", "GB", "TB"][unit])
}
pub fn rate(b: f64) -> String {
    format!("{}/s", bytes(b))
}
/// "6h 5m"
pub fn duration(seconds: f64) -> String {
    let s = seconds as u64;
    match (s / 86_400, s % 86_400 / 3600, s % 3600 / 60) {
        (0, 0, m) => format!("{m}m"),
        (0, h, m) => format!("{h}h {m}m"),
        (d, h, _) => format!("{d}d {h}h"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_sizes_and_times_shortly() {
        assert_eq!([0.0, 1023.0, 1536.0, 5.3e9, 1.6e13].map(bytes), ["0 B", "1023 B", "1.5 KB", "4.9 GB", "15 TB"]);
        assert_eq!([59.0, 3660.0, 90_000.0].map(duration), ["0m", "1h 1m", "1d 1h"]);
    }

    #[test]
    fn reads_what_the_cli_says() {
        let s: Stats = serde_json::from_str(r#"{"cpu":{"cores":[0.0,2.0],"count":2.0,"freq":3297.0,"temp":36.5,"total":1.1},"gpu":null,"mem":{"swapTotal":8,"used":5},"procs":[{"memPct":1.9,"pid":7,"state":"S"}],"new":1}"#).unwrap();
        assert_eq!((s.cpu.cores.len(), s.mem.swap_total, s.procs[0].mem_pct, s.gpu.is_none()), (2, 8.0, 1.9, true));
    }
}
