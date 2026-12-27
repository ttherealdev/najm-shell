//! The system monitor: a window of its own with an overview, every process, and graphs

mod view;

pub use view::view;

use crate::act::Act;
use crate::services::system::{Proc, Stats};
use najm_ui::input::{Key, Sym};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub enum Do {
    Open,
    Close,
    Toggle,
    Page(usize),
    /// Milliseconds between two looks
    Every(u32),
    Now(Arc<Stats>),
    Query(String),
    /// Type in the search
    Search,
    Sort(Sort),
    Group,
    /// The pointer is on the list: nothing moves away under it
    Hold(bool),
    Select(i64),
    /// From the overview to one of them
    Inspect(i64),
    /// Pause it, or let it go on
    Pause,
    End,
    /// Asks once more before it does
    Kill,
}
/// Run the CLI with these
pub struct Effect(pub Vec<String>);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Sort {
    #[default]
    Cpu,
    Memory,
    Name,
    Pid,
}

const KEEP: usize = 120;
/// The last two minutes of one number
#[derive(Clone, Default)]
pub struct Past(VecDeque<f32>);
impl Past {
    fn push(&mut self, v: f32) {
        if self.0.len() == KEEP {
            self.0.pop_front();
        }
        self.0.push_back(v);
    }
    fn all(&self) -> Vec<f32> {
        self.0.iter().copied().collect()
    }
}
#[derive(Default)]
struct History {
    cpu: Past,
    cores: Vec<Past>,
    mem: Past,
    swap: Past,
    gpu: Past,
    down: Past,
    up: Past,
    read: Past,
    write: Past,
    temp: Past,
    /// The hottest the processor, the graphics and the disk were
    most: [f32; 3],
}

pub struct Monitor {
    pub open: bool,
    pub every: u32,
    page: usize,
    now: Option<Arc<Stats>>,
    past: History,
    query: String,
    sort: Sort,
    grouped: bool,
    hold: bool,
    /// What is listed, in its order
    rows: Vec<Proc>,
    selected: Option<i64>,
    armed: bool,
    searching: bool,
}
impl Default for Monitor {
    fn default() -> Self {
        let (every, past) = (1000, History::default());
        Self { open: false, every, page: 0, now: None, past, query: String::new(), sort: Sort::Cpu, grouped: false, hold: false, rows: vec![], selected: None, armed: false, searching: false }
    }
}

fn percent(part: f64, all: f64) -> f32 {
    if all > 0.0 { (100.0 * part / all) as f32 } else { 0.0 }
}

/// Something worth saying. `bad` is worse than worth saying.
#[derive(Debug, PartialEq)]
pub struct Remark {
    pub bad: bool,
    pub icon: &'static str,
    pub text: String,
}
fn remarks(s: &Stats) -> Vec<Remark> {
    let mut out = vec![];
    let mut say = |bad, icon, text| out.push(Remark { bad, icon, text });
    let (cpu, gpu) = (s.cpu.temp.unwrap_or(0.0), s.gpu.as_ref().and_then(|g| g.temp).unwrap_or(0.0));
    match cpu {
        85.0.. => say(true, "local_fire_department", format!("CPU is hot · {cpu:.0} °C")),
        75.0.. => say(false, "thermostat", format!("CPU warm · {cpu:.0} °C")),
        _ => {}
    }
    if gpu >= 85.0 {
        say(true, "local_fire_department", format!("GPU is hot · {gpu:.0} °C"));
    }
    let mem = percent(s.mem.used, s.mem.total);
    match mem {
        90.0.. => say(true, "memory_alt", format!("Memory almost full · {mem:.0}%")),
        80.0.. => say(false, "memory_alt", format!("Memory getting full · {mem:.0}%")),
        _ => {}
    }
    let swap = percent(s.mem.swap_used, s.mem.swap_total);
    if swap >= 10.0 {
        say(swap >= 50.0, "swap_horiz", format!("Using swap · {swap:.0}%"));
    }
    for d in &s.disks {
        let full = percent(d.used, d.total);
        if full >= 90.0 {
            say(full >= 95.0, "hard_drive", format!("{} almost full · {full:.0}%", d.mount));
        }
    }
    let load = s.load.first().copied().unwrap_or(0.0);
    if load > s.cpu.count.max(1.0) {
        say(false, "speed", format!("More work than cores · load {load:.1}"));
    }
    out
}

impl Monitor {
    fn chosen(&self) -> Option<&Proc> {
        self.now.as_ref()?.procs.iter().find(|p| Some(p.pid) == self.selected)
    }

    fn take(&mut self, s: Arc<Stats>) {
        let (p, temp) = (&mut self.past, s.cpu.temp.unwrap_or(0.0));
        for (most, now) in p.most.iter_mut().zip([temp, s.gpu.as_ref().and_then(|g| g.temp).unwrap_or(0.0), s.disk_temp.unwrap_or(0.0)]) {
            *most = most.max(now);
        }
        p.cores.resize_with(s.cpu.cores.len(), Past::default);
        p.cores.iter_mut().zip(&s.cpu.cores).for_each(|(p, v)| p.push(*v));
        p.cpu.push(s.cpu.total);
        p.mem.push(percent(s.mem.used, s.mem.total));
        p.swap.push(percent(s.mem.swap_used, s.mem.swap_total));
        p.gpu.push(s.gpu.as_ref().map_or(0.0, |g| g.busy));
        p.down.push(s.net.rx as f32);
        p.up.push(s.net.tx as f32);
        p.read.push(s.io.read as f32);
        p.write.push(s.io.write as f32);
        p.temp.push(temp);
        self.now = Some(s);
        self.list(self.hold);
    }

    /// What is listed; `hold` keeps those that were there where they are
    fn list(&mut self, hold: bool) {
        let Some(s) = &self.now else { return };
        let q = self.query.trim().to_lowercase();
        let fits = |p: &&Proc| q.is_empty() || p.name.to_lowercase().contains(&q) || p.cmd.to_lowercase().contains(&q) || p.pid.to_string().starts_with(&q) || p.user.contains(&q);
        let found = s.procs.iter().filter(fits).map(|p| Proc { count: 1, ..p.clone() });
        let mut rows: Vec<Proc> = if self.grouped {
            let mut by: HashMap<String, Proc> = HashMap::new();
            for p in found {
                match by.get_mut(&p.name) {
                    Some(g) => {
                        g.cpu += p.cpu;
                        g.mem += p.mem;
                        g.mem_pct += p.mem_pct;
                        g.threads += p.threads;
                        g.count += 1;
                    }
                    None => drop(by.insert(p.name.clone(), p)),
                }
            }
            by.into_values().collect()
        } else {
            found.collect()
        };
        rows.sort_by(|a, b| {
            let by = match self.sort {
                Sort::Cpu => b.cpu.total_cmp(&a.cpu).then(b.mem.total_cmp(&a.mem)),
                Sort::Memory => b.mem.total_cmp(&a.mem),
                Sort::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                Sort::Pid => a.pid.cmp(&b.pid),
            };
            by.then(a.pid.cmp(&b.pid))
        });
        if hold {
            let grouped = self.grouped;
            let was: HashMap<_, _> = self.rows.iter().enumerate().map(|(i, p)| (if grouped { (0, p.name.clone()) } else { (p.pid, String::new()) }, i)).collect();
            rows.sort_by_key(|p| was.get(&if grouped { (0, p.name.clone()) } else { (p.pid, String::new()) }).copied().unwrap_or(usize::MAX));
        }
        self.rows = rows;
    }

    fn signal(&mut self, with: &[&str]) -> Option<Effect> {
        let pid = self.chosen()?.pid.to_string();
        Some(Effect(["sys", "kill", &pid].iter().chain(with).map(|s| s.to_string()).collect()))
    }

    pub fn act(&mut self, d: Do) -> Option<Effect> {
        let armed = std::mem::take(&mut self.armed);
        let searching = std::mem::take(&mut self.searching);
        match d {
            Do::Open => self.open = true,
            Do::Toggle if !self.open => self.open = true,
            // it starts afresh the next time
            Do::Close | Do::Toggle => *self = Self { every: self.every, page: self.page, ..Self::default() },
            Do::Page(n) => self.page = n.min(2),
            Do::Every(ms) => self.every = ms,
            Do::Now(s) => {
                (self.armed, self.searching) = (armed, searching);
                if self.open {
                    self.take(s);
                }
            }
            Do::Query(q) => {
                self.query = q;
                self.list(false);
            }
            Do::Search => (self.page, self.searching) = (1, true),
            Do::Sort(s) => {
                self.sort = s;
                self.list(false);
            }
            Do::Group => {
                (self.grouped, self.selected) = (!self.grouped, None);
                self.list(false);
            }
            Do::Hold(h) => {
                (self.hold, self.armed) = (h, armed);
                if !h {
                    self.list(false);
                }
            }
            Do::Select(pid) => self.selected = (!self.grouped).then_some(pid),
            Do::Inspect(pid) => (self.page, self.grouped, self.selected) = (1, false, Some(pid)),
            Do::Pause => {
                let how = if self.chosen()?.state == "T" { "cont" } else { "stop" };
                return self.signal(&["--signal", how]);
            }
            Do::End => {
                let e = self.signal(&[]);
                self.selected = None;
                return e;
            }
            Do::Kill if armed => {
                let e = self.signal(&["--force"]);
                self.selected = None;
                return e;
            }
            Do::Kill => self.armed = true,
        }
        None
    }

    pub fn key(&self, k: &Key) -> Option<Do> {
        Some(match k.sym {
            Sym::Escape if self.page == 1 && !self.query.is_empty() => Do::Query(String::new()),
            Sym::Escape => Do::Close,
            Sym::Delete if self.page == 1 => Do::End,
            Sym::slash => Do::Search,
            _ if k.ctrl => return None,
            _ => Do::Page(k.text.as_deref()?.parse::<usize>().ok().filter(|n| (1..=3).contains(n))? - 1),
        })
    }
}

fn act(d: Do) -> Act {
    Act::Monitor(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats(all: &[(i64, &str, f32, f64)]) -> Arc<Stats> {
        let proc = |&(pid, name, cpu, mem): &(i64, &str, f32, f64)| Proc { pid, name: name.into(), cpu, mem, user: "me".into(), ..Proc::default() };
        Arc::new(Stats { procs: all.iter().map(proc).collect(), ..Stats::default() })
    }
    fn some() -> Monitor {
        let mut m = Monitor::default();
        m.act(Do::Open);
        m.act(Do::Now(stats(&[(1, "init", 0.0, 5.0), (20, "Firefox", 9.0, 50.0), (21, "Firefox", 1.0, 30.0), (7, "cat", 2.0, 1.0)])));
        m
    }
    fn pids(m: &Monitor) -> Vec<i64> {
        m.rows.iter().map(|p| p.pid).collect()
    }

    #[test]
    fn sorts_groups_and_finds() {
        let mut m = some();
        assert_eq!(pids(&m), [20, 7, 21, 1]);
        m.act(Do::Sort(Sort::Name));
        assert_eq!(pids(&m), [7, 20, 21, 1]);
        m.act(Do::Group);
        assert_eq!((m.rows.len(), m.rows[1].count, m.rows[1].mem, m.rows[1].cpu), (3, 2, 80.0, 10.0));
        m.act(Do::Group);
        m.act(Do::Query("fire".into()));
        assert_eq!(pids(&m), [20, 21]);
        m.act(Do::Query("2".into()));
        assert_eq!(pids(&m), [20, 21]);
    }

    #[test]
    fn nothing_moves_under_the_pointer() {
        let mut m = some();
        m.act(Do::Hold(true));
        m.act(Do::Now(stats(&[(7, "cat", 90.0, 1.0), (99, "new", 80.0, 1.0), (1, "init", 0.0, 5.0), (20, "Firefox", 0.0, 50.0)])));
        assert_eq!(pids(&m), [20, 7, 1, 99]);
        m.act(Do::Hold(false));
        assert_eq!(pids(&m), [7, 99, 20, 1]);
    }

    #[test]
    fn kills_only_when_asked_twice() {
        let mut m = some();
        assert!(m.act(Do::Kill).is_none(), "nobody is chosen");
        m.act(Do::Select(7));
        assert!(m.act(Do::Kill).is_none());
        m.act(Do::Now(stats(&[(7, "cat", 1.0, 1.0)])));
        assert_eq!(m.act(Do::Kill).unwrap().0, ["sys", "kill", "7", "--force"]);
        m.act(Do::Select(7));
        m.act(Do::Kill);
        m.act(Do::Select(7));
        assert!(m.act(Do::Kill).is_none(), "something else came between");
        assert_eq!(m.act(Do::End).unwrap().0, ["sys", "kill", "7"]);
        assert!(m.selected.is_none());
    }

    #[test]
    fn says_what_is_wrong() {
        let mut s = Stats::default();
        assert!(remarks(&s).is_empty());
        s.cpu = crate::services::system::Cpu { temp: Some(90.0), count: 4.0, ..Default::default() };
        (s.mem.total, s.mem.used, s.load) = (100.0, 84.0, vec![5.0]);
        s.disks = vec![crate::services::system::Disk { mount: "/".into(), used: 96.0, total: 100.0, ..Default::default() }];
        let all = remarks(&s);
        assert_eq!(all.iter().map(|r| r.bad).collect::<Vec<_>>(), [true, false, true, false]);
        assert_eq!(all[2].text, "/ almost full · 96%");
    }
}
