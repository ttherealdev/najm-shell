use anyhow::{Result, bail};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::Write;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

fn read(p: impl AsRef<Path>) -> String {
    std::fs::read_to_string(p).unwrap_or_default()
}
fn num(p: impl AsRef<Path>) -> Option<f64> {
    read(p).trim().parse().ok()
}

fn cpu_times() -> Vec<(u64, u64)> {
    read("/proc/stat")
        .lines()
        .filter(|l| l.starts_with("cpu"))
        .map(|l| {
            let v: Vec<u64> = l.split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
            let idle = v.get(3).copied().unwrap_or(0) + v.get(4).copied().unwrap_or(0);
            (idle, v.iter().take(8).sum())
        })
        .collect()
}

fn meminfo() -> HashMap<String, u64> {
    read("/proc/meminfo")
        .lines()
        .filter_map(|l| {
            let (k, v) = l.split_once(':')?;
            Some((k.to_string(), v.split_whitespace().next()?.parse::<u64>().ok()? * 1024))
        })
        .collect()
}

fn hwmon(name: &str) -> Option<std::path::PathBuf> {
    std::fs::read_dir("/sys/class/hwmon").ok()?.flatten().map(|e| e.path()).find(|p| read(p.join("name")).trim() == name)
}

fn temp(name: &str, label: Option<&str>) -> Option<f64> {
    let dir = hwmon(name)?;
    for i in 1..10 {
        let input = dir.join(format!("temp{i}_input"));
        if !input.exists() {
            continue;
        }
        if let Some(l) = label {
            if read(dir.join(format!("temp{i}_label"))).trim() != l {
                continue;
            }
        }
        return num(input).map(|v| v / 1000.0);
    }
    None
}

fn cpu_name() -> String {
    read("/proc/cpuinfo")
        .lines()
        .find(|l| l.starts_with("model name"))
        .and_then(|l| l.split_once(':'))
        .map(|(_, v)| v.trim().replace("(R)", "").replace("(TM)", "").replace(" with Radeon Graphics", ""))
        .unwrap_or_default()
}
fn cpu_freq() -> f64 {
    let f: Vec<f64> = read("/proc/cpuinfo")
        .lines()
        .filter(|l| l.starts_with("cpu MHz"))
        .filter_map(|l| l.split(':').nth(1)?.trim().parse().ok())
        .collect();
    if f.is_empty() { 0.0 } else { f.iter().sum::<f64>() / f.len() as f64 }
}

fn gpu() -> Option<Value> {
    let card = std::fs::read_dir("/sys/class/drm")
        .ok()?
        .flatten()
        .map(|e| e.path().join("device"))
        .find(|d| d.join("gpu_busy_percent").exists())?;
    Some(json!({
        "busy": num(card.join("gpu_busy_percent")),
        "vramUsed": num(card.join("mem_info_vram_used")),
        "vramTotal": num(card.join("mem_info_vram_total")),
        "temp": temp("amdgpu", Some("edge")).or_else(|| temp("amdgpu", None)),
        "name": "AMD Radeon",
    }))
}

fn gtt() -> f64 {
    let cards = std::fs::read_dir("/sys/class/drm").into_iter().flatten().flatten();
    cards.filter_map(|e| num(e.path().join("device/mem_info_gtt_used")).filter(|_| !e.file_name().to_string_lossy().contains('-'))).fold(0.0, f64::max)
}

fn net_totals() -> Vec<(String, u64, u64)> {
    read("/proc/net/dev")
        .lines()
        .skip(2)
        .filter_map(|l| {
            let (name, rest) = l.split_once(':')?;
            let v: Vec<u64> = rest.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            Some((name.trim().to_string(), *v.first()?, *v.get(8)?))
        })
        .filter(|(n, _, _)| n != "lo" && !n.starts_with("veth") && !n.starts_with("docker") && !n.starts_with("br-"))
        .collect()
}

fn disk_io() -> (u64, u64) {
    let mut r = 0;
    let mut w = 0;
    for l in read("/proc/diskstats").lines() {
        let v: Vec<&str> = l.split_whitespace().collect();
        if v.len() < 10 {
            continue;
        }
        let name = v[2];
        let whole = (name.starts_with("nvme") && !name.contains('p'))
            || (name.starts_with("sd") && name.len() == 3)
            || (name.starts_with("vd") && name.len() == 3);
        if whole {
            r += v[5].parse::<u64>().unwrap_or(0);
            w += v[9].parse::<u64>().unwrap_or(0);
        }
    }
    (r * 512, w * 512)
}

fn disks() -> Vec<Value> {
    let out = Command::new("df")
        .args([
            "-B1",
            "--output=source,target,size,used",
            "-x",
            "tmpfs",
            "-x",
            "devtmpfs",
            "-x",
            "efivarfs",
            "-x",
            "overlay",
            "-x",
            "squashfs",
            "-x",
            "ramfs",
        ])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    let mut seen = std::collections::HashSet::new();
    out.lines()
        .skip(1)
        .filter_map(|l| {
            let v: Vec<&str> = l.split_whitespace().collect();
            if v.len() < 4 || !v[0].starts_with("/dev/") || v[1].starts_with("/nix/store") || v[1].starts_with("/boot") && v[1] != "/boot" {
                return None;
            }

            if !seen.insert(v[0].to_string()) {
                return None;
            }
            Some(json!({ "dev": v[0], "mount": v[1], "total": v[2].parse::<u64>().ok()?, "used": v[3].parse::<u64>().ok()? }))
        })
        .collect()
}

fn users() -> HashMap<u32, String> {
    read("/etc/passwd")
        .lines()
        .filter_map(|l| {
            let v: Vec<&str> = l.split(':').collect();
            Some((v.get(2)?.parse().ok()?, v.first()?.to_string()))
        })
        .collect()
}

// NOTE: What the graphics card did for each process, as the kernel tells it for every open card. Looking
// for those files is slow, so it is done only now and then.
#[derive(Default)]
struct Cards {
    open: HashMap<u32, Vec<std::path::PathBuf>>,
}
impl Cards {
    fn look(&mut self, pids: &[u32], all: bool) {
        if all {
            self.open.clear();
        }
        self.open.retain(|p, _| pids.contains(p));
        for pid in pids {
            self.open.entry(*pid).or_insert_with(|| {
                let fds = std::fs::read_dir(format!("/proc/{pid}/fd")).into_iter().flatten().flatten();
                let cards = fds.filter(|f| std::fs::read_link(f.path()).is_ok_and(|t| t.starts_with("/dev/dri")));
                cards.map(|f| Path::new("/proc").join(pid.to_string()).join("fdinfo").join(f.file_name())).collect()
            });
        }
    }
    fn busy(&self, pid: u32) -> u64 {
        let mut seen = std::collections::HashSet::new();
        let mut sum = 0;
        for text in self.open.get(&pid).into_iter().flatten().map(read) {
            let id = text.lines().find_map(|l| l.strip_prefix("drm-client-id:")).unwrap_or("").trim().to_string();
            if !seen.insert(id) {
                continue;
            }
            let engines = ["gfx", "compute", "render", "ccs", "rcs"].map(|e| format!("drm-engine-{e}:"));
            sum += text
                .lines()
                .filter(|l| engines.iter().any(|e| l.starts_with(e.as_str())))
                .filter_map(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())
                .sum::<u64>();
        }
        sum
    }
}

// NOTE: Memory in use that belongs to no app: the kernel's own, and swap that is kept compressed.
fn kernel_memory(m: &HashMap<String, u64>) -> u64 {
    ["SUnreclaim", "KernelStack", "PageTables", "SecPageTables", "Percpu"].iter().filter_map(|k| m.get(*k)).sum()
}
fn zram() -> u64 {
    let all = std::fs::read_dir("/sys/block").into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("zram"));
    all.filter_map(|e| read(e.path().join("mm_stat")).split_whitespace().nth(2)?.parse::<u64>().ok()).sum()
}

#[derive(Clone, Copy, Default)]
struct ProcSnap {
    gpu: u64,
    ticks: u64,
    read: u64,
    write: u64,
}
fn proc_io(pid: u32) -> (u64, u64) {
    let all = read(format!("/proc/{pid}/io"));
    let of = |k: &str| all.lines().find_map(|l| l.strip_prefix(k)?.trim().parse().ok()).unwrap_or(0);
    (of("read_bytes:"), of("write_bytes:"))
}
fn is_service(pid: u32) -> bool {
    let group = read(format!("/proc/{pid}/cgroup"));
    let last = group.trim().rsplit('/').next().unwrap_or("");
    last.ends_with(".service") && !last.starts_with("app-") || last == "init.scope"
}

fn clk_tck() -> f64 {
    100.0
}
fn page() -> u64 {
    4096
}

fn procs(users: &HashMap<u32, String>, boot: f64, cards: &Cards) -> Vec<(u32, ProcSnap, Value)> {
    let Ok(dir) = std::fs::read_dir("/proc") else { return vec![] };
    let mut out = vec![];
    for e in dir.flatten() {
        let Some(pid) = e.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
        let stat = read(format!("/proc/{pid}/stat"));
        let (Some(open), Some(close)) = (stat.find('('), stat.rfind(')')) else { continue };
        let comm = &stat[open + 1..close];
        let f: Vec<&str> = stat[close + 2..].split_whitespace().collect();
        if f.len() < 22 {
            continue;
        }

        let rss_pages: u64 = f[21].parse().unwrap_or(0);
        if rss_pages == 0 {
            continue;
        }
        let ticks = f[11].parse::<u64>().unwrap_or(0) + f[12].parse::<u64>().unwrap_or(0);
        let start = f[19].parse::<f64>().unwrap_or(0.0) / clk_tck();
        let uid = read(format!("/proc/{pid}/status"))
            .lines()
            .find(|l| l.starts_with("Uid:"))
            .and_then(|l| l.split_whitespace().nth(1)?.parse().ok())
            .unwrap_or(0);
        let cmd = read(format!("/proc/{pid}/cmdline")).replace('\0', " ").trim().to_string();

        let name = if comm.len() >= 15 {
            cmd.split_whitespace().next().and_then(|c| c.rsplit('/').next()).unwrap_or(comm).to_string()
        } else {
            comm.to_string()
        };
        // NOTE: Memory of its own: what is shared would be counted once for every process that shares it.
        let shared: u64 = read(format!("/proc/{pid}/statm")).split_whitespace().nth(2).and_then(|v| v.parse().ok()).unwrap_or(0);
        let (read, write) = proc_io(pid);
        out.push((
            pid,
            ProcSnap { gpu: cards.busy(pid), ticks, read, write },
            json!({
                "pid": pid, "ppid": f[1].parse::<u32>().unwrap_or(0), "name": name, "cmd": cmd.chars().take(300).collect::<String>(),
                "user": users.get(&uid).cloned().unwrap_or_else(|| uid.to_string()), "state": f[0],
                "mem": rss_pages * page(), "own": rss_pages.saturating_sub(shared) * page(), "service": is_service(pid), "threads": f[17].parse::<u32>().unwrap_or(1), "start": boot + start,
            }),
        ));
    }
    out
}

pub fn stream(interval: u64, limit: usize) -> Result<()> {
    let users = users();
    let now_s = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
    let uptime0 = read("/proc/uptime").split_whitespace().next().and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0);
    let boot = now_s() - uptime0;
    let name = cpu_name();
    let ncpu = cpu_times().len().saturating_sub(1).max(1) as f64;

    let mut last_cpu = cpu_times();
    let mut last_net = net_totals();
    let mut last_io = disk_io();
    let mut cards = Cards::default();
    let pids = || std::fs::read_dir("/proc").into_iter().flatten().flatten().filter_map(|e| e.file_name().to_str()?.parse().ok()).collect::<Vec<u32>>();
    cards.look(&pids(), true);
    let mut last_procs: HashMap<u32, ProcSnap> = procs(&users, boot, &cards).into_iter().map(|p| (p.0, p.1)).collect();
    let mut last_t = Instant::now();
    let mut disk_list = disks();
    let mut tick: u64 = 0;
    let stdout = std::io::stdout();

    let host = read("/proc/sys/kernel/hostname").trim().to_string();
    let kernel = read("/proc/sys/kernel/osrelease").trim().to_string();
    let os = read("/etc/os-release")
        .lines()
        .find_map(|l| l.strip_prefix("PRETTY_NAME=").map(|v| v.trim_matches('"').to_string()))
        .unwrap_or_default();
    loop {
        std::thread::sleep(Duration::from_millis(interval.max(250)));
        let dt = last_t.elapsed().as_secs_f64().max(0.001);
        last_t = Instant::now();
        tick += 1;

        let cpu = cpu_times();
        let pct = |i: usize| {
            let (i0, t0) = last_cpu.get(i).copied().unwrap_or((0, 0));
            let (i1, t1) = cpu.get(i).copied().unwrap_or((0, 0));
            let dt = t1.saturating_sub(t0) as f64;
            if dt <= 0.0 { 0.0 } else { (100.0 * (1.0 - (i1.saturating_sub(i0)) as f64 / dt) * 10.0).round() / 10.0 }
        };
        let cores: Vec<f64> = (1..cpu.len()).map(pct).collect();
        let total = pct(0);
        last_cpu = cpu;

        let m = meminfo();
        let g = |k: &str| m.get(k).copied().unwrap_or(0);
        let mem_total = g("MemTotal");

        let net = net_totals();
        let (mut iface, mut rx, mut tx, mut rx_t, mut tx_t) = (String::new(), 0.0, 0.0, 0, 0);
        for (n, r, t) in &net {
            if let Some((_, r0, t0)) = last_net.iter().find(|(m, _, _)| m == n) {
                let (dr, dtx) = (r.saturating_sub(*r0) as f64 / dt, t.saturating_sub(*t0) as f64 / dt);
                if iface.is_empty() || dr + dtx > rx + tx {
                    iface = n.clone();
                    rx = dr;
                    tx = dtx;
                    rx_t = *r;
                    tx_t = *t;
                }
            }
        }
        last_net = net;

        let io = disk_io();
        let (rd, wr) = (io.0.saturating_sub(last_io.0) as f64 / dt, io.1.saturating_sub(last_io.1) as f64 / dt);
        last_io = io;
        if tick % 10 == 1 {
            disk_list = disks();
        }

        cards.look(&pids(), tick % 15 == 0);
        let ps = procs(&users, boot, &cards);
        let threads: u64 = ps.iter().map(|(_, _, v)| v["threads"].as_u64().unwrap_or(1)).sum();
        let mut list: Vec<Value> = ps
            .iter()
            .map(|(pid, now, v)| {
                let prev = last_procs.get(pid).unwrap_or(now);
                let cpu = (now.ticks.saturating_sub(prev.ticks) as f64 / clk_tck() / dt * 100.0 * 10.0).round() / 10.0;
                let mut v = v.clone();
                v["cpu"] = json!(cpu);
                v["gpu"] = json!((now.gpu.saturating_sub(prev.gpu) as f64 / dt / 1e6).round() / 10.0);
                v["io"] = json!(((now.read.saturating_sub(prev.read) + now.write.saturating_sub(prev.write)) as f64 / dt).round());
                v["memPct"] = json!(((v["mem"].as_u64().unwrap_or(0) as f64 / mem_total.max(1) as f64) * 1000.0).round() / 10.0);
                v
            })
            .collect();
        last_procs = ps.iter().map(|(pid, now, _)| (*pid, *now)).collect();
        list.sort_by(|a, b| {
            b["cpu"].as_f64().unwrap_or(0.0).total_cmp(&a["cpu"].as_f64().unwrap_or(0.0)).then(b["mem"].as_u64().cmp(&a["mem"].as_u64()))
        });
        let tasks = list.len();
        list.truncate(limit);

        let load: Vec<f64> = read("/proc/loadavg").split_whitespace().take(3).filter_map(|x| x.parse().ok()).collect();
        let uptime = read("/proc/uptime").split_whitespace().next().and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0);
        let line = json!({
            "t": tick,
            "cpu": { "total": total, "cores": cores, "freq": cpu_freq().round(), "temp": temp("k10temp", Some("Tctl")).or_else(|| temp("coretemp", None)), "name": name, "count": ncpu },
            "mem": { "total": mem_total, "used": mem_total.saturating_sub(g("MemAvailable")), "avail": g("MemAvailable"),
                     "kernel": kernel_memory(&m), "zram": zram(), "graphics": gtt(),
                     "cached": g("Cached") + g("Buffers"), "swapTotal": g("SwapTotal"), "swapUsed": g("SwapTotal").saturating_sub(g("SwapFree")) },
            "gpu": gpu(),
            "net": { "iface": iface, "rx": rx.round(), "tx": tx.round(), "rxTotal": rx_t, "txTotal": tx_t },
            "io": { "read": rd.round(), "write": wr.round() },
            "disks": disk_list,
            "diskTemp": temp("nvme", None),
            "load": load, "uptime": uptime.round(), "tasks": tasks, "threads": threads,
            "host": host, "kernel": kernel, "os": os,
            "procs": list,
        });
        let mut out = stdout.lock();
        if writeln!(out, "{line}").is_err() || out.flush().is_err() {
            return Ok(());
        }
    }
}

pub fn kill(pids: &[u32], force: bool, signal: Option<String>) -> Result<()> {
    let sig = match signal.as_deref() {
        Some("stop") => "-STOP",
        Some("cont") => "-CONT",
        Some("hup") => "-HUP",
        _ if force => "-KILL",
        _ => "-TERM",
    };
    let st = Command::new("kill").arg(sig).args(pids.iter().map(u32::to_string)).status()?;
    if !st.success() {
        bail!("couldn't stop {pids:?}");
    }
    Ok(())
}
