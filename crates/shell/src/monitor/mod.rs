mod chart;
mod view;
mod who;

pub use view::view;

use crate::act::Act;
use crate::services::apps::App;
use crate::services::system::{Stats, bytes, rate};
use najm_ui::input::{Key, Sym};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use who::Group;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Topic {
    #[default]
    Cpu,
    Memory,
    Graphics,
    Network,
    Disk,
}

#[derive(Clone, Debug)]
pub enum Do {
    Open,
    Close,
    Toggle,
    About(Topic),
    Now(Arc<Stats>),
    Query(String),
    Type(String),
    Clear,
    Hold(bool),
    Pick(Arc<str>),
    Unfold(Arc<str>),
    Pause(Arc<str>),
    End(Arc<str>),
    EndOne(i64),
}
pub struct Effect(pub Vec<String>);

pub const KEEP: f64 = 300.0;
const GAP: f64 = 15.0;
pub const BANDS: usize = 4;
const PATIENCE: u64 = 3;

#[derive(Clone, Copy, Debug, Default)]
pub struct Use {
    pub cpu: f32,
    pub mem: f64,
    pub io: f64,
    pub gpu: f32,
}
impl Use {
    fn of(&self, t: Topic) -> f64 {
        match t {
            Topic::Memory => self.mem,
            Topic::Disk => self.io,
            Topic::Graphics => self.gpu as f64,
            _ => self.cpu as f64,
        }
    }
}
#[derive(Default)]
pub struct Moment {
    pub at: f64,
    pub cpu: f32,
    pub used: f64,
    pub gpu: f32,
    pub down: f32,
    pub up: f32,
    pub read: f32,
    pub write: f32,
    pub apps: Vec<(Arc<str>, Use)>,
}
impl Moment {
    fn of(&self, key: &str) -> Use {
        self.apps.iter().find(|a| &*a.0 == key).map(|a| a.1).unwrap_or_default()
    }
    fn all_apps(&self) -> f64 {
        self.apps.iter().map(|a| a.1.mem).sum()
    }
    // NOTE: Whether an app uses enough of it to be worth a word.
    fn worth(t: Topic, u: &Use) -> bool {
        u.of(t) >= match t {
            Topic::Memory => 1e6,
            Topic::Disk => 1024.0,
            _ => 0.05,
        }
    }
    fn total(&self, t: Topic) -> f32 {
        match t {
            Topic::Cpu => self.cpu,
            Topic::Memory => self.used as f32,
            Topic::Graphics => self.gpu,
            Topic::Network => self.down.max(self.up),
            Topic::Disk => self.read + self.write,
        }
    }
}

#[derive(Default)]
pub struct Monitor {
    pub open: bool,
    topic: Topic,
    now: Option<Arc<Stats>>,
    ticks: u64,
    past: VecDeque<Moment>,
    groups: HashMap<Arc<str>, Group>,
    known: HashMap<Arc<str>, (String, Option<String>)>,
    order: Vec<Arc<str>>,
    bands: [Option<Arc<str>>; BANDS],
    most_heat: [f32; 3],
    query: String,
    hold: bool,
    picked: Option<Arc<str>>,
    unfolded: Option<Arc<str>>,
    ending: HashMap<Arc<str>, u64>,
    searching: bool,
    leaving_field: bool,
}

fn since_start() -> f64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64()
}
pub fn percent(part: f64, all: f64) -> f32 {
    if all > 0.0 { (100.0 * part / all) as f32 } else { 0.0 }
}
fn share(v: f32) -> String {
    if v < 9.95 { format!("{v:.1}%") } else { format!("{v:.0}%") }
}

impl Topic {
    pub fn all(s: &Stats) -> Vec<Self> {
        let all = [Self::Cpu, Self::Memory, Self::Graphics, Self::Network, Self::Disk];
        all.into_iter().filter(|t| *t != Self::Graphics || s.gpu.is_some()).collect()
    }
    pub fn name(self) -> &'static str {
        ["CPU", "Memory", "Graphics", "Network", "Disk"][self as usize]
    }
    pub fn has_apps(self) -> bool {
        self != Self::Network
    }
}

fn warning(s: &Stats, t: Topic) -> Option<String> {
    let hot = |v: Option<f32>| v.filter(|t| *t >= 85.0).map(|t| format!("Hot · {t:.0}°"));
    match t {
        Topic::Cpu => hot(s.cpu.temp),
        Topic::Graphics => hot(s.gpu.as_ref()?.temp),
        Topic::Memory if percent(s.mem.used, s.mem.total) >= 90.0 => Some("Almost full".into()),
        Topic::Memory if percent(s.mem.swap_used, s.mem.swap_total) >= 50.0 => Some("Leaning on swap".into()),
        Topic::Disk => s.disks.iter().find(|d| percent(d.used, d.total) >= 90.0).map(|d| format!("{} almost full", d.mount)),
        _ => None,
    }
}

impl Monitor {
    fn take(&mut self, s: Arc<Stats>, apps: &[Arc<App>]) {
        let gpu = s.gpu.as_ref();
        for (most, now) in self.most_heat.iter_mut().zip([s.cpu.temp, gpu.and_then(|g| g.temp), s.disk_temp]) {
            *most = most.max(now.unwrap_or(0.0));
        }
        let groups = who::gather(&s.procs, apps, s.cpu.count);
        // NOTE: After a pause the past is of no use: the chart would draw a line through what nobody saw.
        let at = since_start();
        if self.past.back().is_some_and(|m| at - m.at > GAP) {
            self.past.clear();
        }
        while self.past.front().is_some_and(|m| at - m.at > KEEP) {
            self.past.pop_front();
        }
        let past = &self.past;
        self.known.retain(|k, _| past.iter().any(|m| m.apps.iter().any(|a| a.0 == *k)));
        self.past.push_back(Moment {
            at,
            cpu: s.cpu.total,
            used: s.mem.used,
            gpu: gpu.map_or(0.0, |g| g.busy),
            down: s.net.rx as f32,
            up: s.net.tx as f32,
            read: s.io.read as f32,
            write: s.io.write as f32,
            apps: groups.iter().map(|g| (g.key.clone(), Use { cpu: g.cpu, mem: g.mem, io: g.io, gpu: g.gpu })).collect(),
        });
        for g in &groups {
            self.known.entry(g.key.clone()).or_insert_with(|| (g.name.clone(), g.icon.clone()));
        }
        self.groups = groups.into_iter().map(|g| (g.key.clone(), g)).collect();
        self.ending.retain(|k, _| self.groups.contains_key(k));
        (self.now, self.ticks) = (Some(s), self.ticks + 1);
        self.colour();
        self.list(self.hold);
    }

    // NOTE: An app keeps its colour in the chart until others have clearly used more.
    fn colour(&mut self) {
        let mut sums: HashMap<&Arc<str>, f64> = HashMap::new();
        for (key, u) in self.past.iter().flat_map(|m| &m.apps) {
            *sums.entry(key).or_default() += u.of(self.topic);
        }
        let mut top: Vec<_> = sums.into_iter().filter(|s| s.1 > 0.0).collect();
        top.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
        let top: Vec<(Arc<str>, f64)> = top.into_iter().map(|t| (t.0.clone(), t.1)).collect();
        let sum = |k: &Option<Arc<str>>| k.as_ref().and_then(|k| top.iter().find(|t| t.0 == *k)).map_or(0.0, |t| t.1);
        for (k, much) in top.iter().take(BANDS) {
            if self.bands.contains(&Some(k.clone())) {
                continue;
            }
            if let Some(least) = self.bands.iter_mut().min_by(|a, b| sum(a).total_cmp(&sum(b))).filter(|b| *much > sum(b) * 1.3) {
                *least = Some(k.clone());
            }
        }
    }

    fn fits(&self, key: &str) -> bool {
        let q = self.query.trim().to_lowercase();
        let Some(g) = self.groups.get(key).filter(|_| !q.is_empty()) else { return q.is_empty() };
        let has = |s: &str| s.to_lowercase().contains(&q);
        has(&g.name) || g.procs.iter().any(|p| has(&p.name) || p.pid.to_string() == q || p.cmd.split_whitespace().next().and_then(|c| c.rsplit('/').next()).is_some_and(has))
    }
    fn sorted(&self, m: &Moment) -> Vec<(Arc<str>, Use)> {
        let mut all: Vec<_> = m.apps.iter().filter(|a| self.fits(&a.0)).cloned().collect();
        all.sort_by(|a, b| b.1.of(self.topic).total_cmp(&a.1.of(self.topic)).then(b.1.mem.total_cmp(&a.1.mem)));
        all
    }
    fn list(&mut self, hold: bool) {
        let Some(m) = self.past.back() else { return };
        let mut order: Vec<_> = self.sorted(m).into_iter().map(|a| a.0).collect();
        if hold {
            let was: HashMap<_, _> = self.order.iter().enumerate().map(|(i, k)| (k.clone(), i)).collect();
            order.sort_by_key(|k| was.get(k).copied().unwrap_or(usize::MAX));
        }
        self.order = order;
    }

    fn headline(&self, s: &Stats) -> String {
        let name = |k: &Arc<str>| self.known.get(k).map_or(String::new(), |k| k.0.clone());
        let first = self.past.back().and_then(|m| m.apps.iter().max_by(|a, b| a.1.of(self.topic).total_cmp(&b.1.of(self.topic)))).cloned();
        match self.topic {
            Topic::Cpu => match first {
                _ if s.cpu.total < 8.0 => "Nothing much is running".into(),
                Some((k, u)) if u.cpu > s.cpu.total * 0.5 => format!("{} is keeping it busy", name(&k)),
                _ if s.cpu.total > 85.0 => "Many things at once are filling it up".into(),
                _ => "A few things are working".into(),
            },
            Topic::Memory => match (first, percent(s.mem.used, s.mem.total)) {
                (Some((k, u)), 85.0..) => format!("Closing {} would free {}", name(&k), bytes(u.mem)),
                (Some((k, _)), _) => format!("{} takes the most", name(&k)),
                _ => "Memory".into(),
            },
            Topic::Graphics => match s.gpu.as_ref().map_or(0.0, |g| g.busy) {
                b @ 20.0.. if first.as_ref().is_some_and(|(_, u)| u.gpu > b * 0.5) => format!("{} is drawing the most", first.map_or(String::new(), |f| name(&f.0))),
                70.0.. => "The graphics card is working hard".into(),
                20.0.. => "Drawing something".into(),
                _ => "The graphics card is resting".into(),
            },
            Topic::Network => match (s.net.rx, s.net.tx) {
                (d, u) if d < 50_000.0 && u < 50_000.0 => "The network is quiet".into(),
                (d, u) if d >= u => format!("Coming in at {}", rate(d)),
                (_, u) => format!("Going out at {}", rate(u)),
            },
            Topic::Disk => match first {
                _ if s.io.read + s.io.write < 500_000.0 => "The disks are quiet".into(),
                Some((k, u)) if u.io > (s.io.read + s.io.write) * 0.4 => format!("{} is using the disk", name(&k)),
                _ if s.io.read > s.io.write => format!("Reading {}", rate(s.io.read)),
                _ => format!("Writing {}", rate(s.io.write)),
            },
        }
    }

    fn signal(pids: Vec<i64>, how: &[&str]) -> Option<Effect> {
        let pids = pids.iter().filter(|p| **p > 1).map(i64::to_string).collect::<Vec<_>>();
        (!pids.is_empty()).then(|| Effect(["sys", "kill"].iter().chain(how).map(|s| s.to_string()).chain(pids).collect()))
    }
    fn can_end(&self, g: &Group) -> bool {
        let me = std::env::var("USER").unwrap_or_default();
        !g.is_core() && g.procs.iter().any(|p| p.user == me)
    }
    // NOTE: An app that was asked to end and is still there after a while may be forced.
    fn stuck(&self, key: &str) -> Option<bool> {
        self.ending.get(key).map(|since| self.ticks >= since + PATIENCE)
    }

    pub fn act(&mut self, d: Do, apps: &[Arc<App>]) -> Option<Effect> {
        if !matches!(d, Do::Now(_) | Do::Hold(_)) {
            self.leaving_field = false;
        }
        match d {
            Do::Open => self.open = true,
            Do::Toggle if !self.open => self.open = true,
            Do::Close | Do::Toggle => {
                let was = std::mem::take(self);
                *self = Self { topic: was.topic, now: was.now, ticks: was.ticks, past: was.past, groups: was.groups, known: was.known, bands: was.bands, most_heat: was.most_heat, ..Self::default() };
                self.list(false);
            }
            Do::About(t) => {
                (self.topic, self.bands) = (t, Default::default());
                self.colour();
                self.list(false);
            }
            Do::Now(s) => self.take(s, apps),
            Do::Query(q) => {
                (self.query, self.searching, self.picked) = (q, false, None);
                self.list(false);
            }
            Do::Type(t) => {
                (self.searching, self.picked) = (true, None);
                self.query += &t;
                self.list(false);
            }
            Do::Clear => {
                (self.query, self.searching, self.leaving_field) = (String::new(), false, true);
                self.list(false);
            }
            Do::Hold(h) => {
                self.hold = h;
                if !h {
                    self.list(false);
                }
            }
            Do::Pick(k) => self.picked = Some(k),
            Do::Unfold(k) => {
                let same = self.unfolded.as_ref() == Some(&k);
                (self.picked, self.unfolded) = (Some(k.clone()), (!same).then_some(k));
            }
            Do::Pause(k) => {
                let g = self.groups.get(&k).filter(|g| self.can_end(g))?;
                let how = if g.paused() { "cont" } else { "stop" };
                return Self::signal(g.procs.iter().map(|p| p.pid).collect(), &["--signal", how]);
            }
            Do::End(k) => {
                let g = self.groups.get(&k).filter(|g| self.can_end(g))?;
                let (all, roots) = (g.procs.iter().map(|p| p.pid).collect(), g.roots());
                return match self.stuck(&k) {
                    Some(true) => Self::signal(all, &["--force"]),
                    Some(false) => None,
                    None => {
                        self.ending.insert(k, self.ticks);
                        Self::signal(roots, &[])
                    }
                };
            }
            Do::EndOne(pid) => return Self::signal(vec![pid], &[]),
        }
        None
    }

    fn beside(&self, by: isize) -> Option<Do> {
        let at = self.picked.as_ref().and_then(|p| self.order.iter().position(|k| k == p));
        let to = at.map_or(0, |i| i.saturating_add_signed(by).min(self.order.len().saturating_sub(1)));
        self.order.get(to).cloned().map(Do::Pick)
    }
    fn topic_beside(&self, by: isize) -> Option<Do> {
        let all = Topic::all(self.now.as_ref()?);
        let at = all.iter().position(|t| *t == self.topic)? as isize;
        Some(Do::About(all[(at + by).rem_euclid(all.len() as isize) as usize]))
    }
    pub fn end_picked(&self) -> Option<Do> {
        self.picked.clone().map(Do::End)
    }
    pub fn key(&self, k: &Key) -> Option<Do> {
        let idle = self.query.is_empty();
        match k.sym {
            Sym::Escape if !idle => Some(Do::Clear),
            Sym::Escape => Some(self.unfolded.clone().map_or(Do::Close, Do::Unfold)),
            Sym::Up => self.beside(-1),
            Sym::Down => self.beside(1),
            Sym::Left if idle => self.topic_beside(-1),
            Sym::Right if idle => self.topic_beside(1),
            Sym::ISO_Left_Tab => self.topic_beside(-1),
            Sym::Tab => self.topic_beside(1),
            Sym::Return | Sym::KP_Enter => self.picked.clone().or_else(|| self.order.first().cloned()).map(Do::Unfold),
            _ if k.ctrl || k.alt || !(idle || self.searching) => None,
            _ => Some(Do::Type(k.text.clone().filter(|t| !t.trim().is_empty() && !t.chars().any(char::is_control))?)),
        }
    }
}

fn act(d: Do) -> Act {
    Act::Monitor(d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::system::{Cpu, Disk, Proc};

    fn stats(all: &[(i64, &str, f32, f64)]) -> Arc<Stats> {
        let user = std::env::var("USER").unwrap_or_default();
        let proc = |&(pid, name, cpu, own): &(i64, &str, f32, f64)| Proc { pid, name: name.into(), cpu, own, user: user.clone(), ..Proc::default() };
        Arc::new(Stats { procs: all.iter().map(proc).collect(), cpu: Cpu { count: 1.0, ..Cpu::default() }, ..Stats::default() })
    }
    fn some() -> Monitor {
        let mut m = Monitor::default();
        m.act(Do::Open, &[]);
        m.act(Do::Now(stats(&[(10, "init", 0.0, 5.0), (20, "Firefox", 9.0, 50.0), (21, "Firefox", 1.0, 30.0), (7, "cat", 2.0, 100.0)])), &[]);
        m
    }
    fn order(m: &Monitor) -> Vec<&str> {
        m.order.iter().map(|k| &**k).collect()
    }

    #[test]
    fn sorts_by_what_it_is_about() {
        let mut m = some();
        assert_eq!(order(&m), ["firefox", "cat", "init"]);
        m.act(Do::About(Topic::Memory), &[]);
        assert_eq!(order(&m), ["cat", "firefox", "init"]);
        m.act(Do::Type("f".into()), &[]);
        m.act(Do::Type("ire".into()), &[]);
        assert_eq!(order(&m), ["firefox"]);
        m.act(Do::Clear, &[]);
        assert_eq!(order(&m).len(), 3);
    }

    #[test]
    fn nothing_moves_under_the_pointer() {
        let mut m = some();
        m.act(Do::Hold(true), &[]);
        m.act(Do::Now(stats(&[(7, "cat", 90.0, 1.0), (99, "new", 80.0, 1.0), (20, "Firefox", 0.0, 50.0)])), &[]);
        assert_eq!(order(&m), ["firefox", "cat", "new"]);
        m.act(Do::Hold(false), &[]);
        assert_eq!(order(&m), ["cat", "new", "firefox"]);
    }

    #[test]
    fn asks_nicely_before_it_forces() {
        let mut m = some();
        let end = || Do::End("firefox".into());
        assert_eq!(m.act(end(), &[]).unwrap().0, ["sys", "kill", "20", "21"]);
        assert!(m.act(end(), &[]).is_none(), "it has a moment to do so");
        for _ in 0..PATIENCE {
            m.act(Do::Now(stats(&[(20, "Firefox", 1.0, 1.0)])), &[]);
        }
        assert_eq!(m.act(end(), &[]).unwrap().0, ["sys", "kill", "--force", "20"]);
        m.act(Do::Now(stats(&[(5, "Hyprland", 1.0, 1.0)])), &[]);
        assert!(m.ending.is_empty(), "it is gone");
        assert!(m.act(Do::End("hyprland".into()), &[]).is_none(), "the desktop itself");
    }

    #[test]
    fn colours_stay_with_their_app() {
        let mut m = some();
        assert_eq!(m.bands[0].as_deref(), Some("firefox"));
        m.act(Do::Now(stats(&[(20, "Firefox", 1.0, 50.0), (7, "cat", 90.0, 1.0), (30, "a", 5.0, 1.0), (31, "b", 6.0, 1.0)])), &[]);
        assert_eq!((m.bands[0].as_deref(), m.bands[1].as_deref()), (Some("firefox"), Some("cat")));
        m.act(Do::Now(stats(&[(40, "busy", 99.0, 1.0)])), &[]);
        assert!(m.bands.contains(&Some("busy".into())) && !m.bands.contains(&Some("a".into())), "the least of them makes room");
    }

    #[test]
    fn remembers_while_closed() {
        let mut m = some();
        m.act(Do::Unfold("cat".into()), &[]);
        m.act(Do::Close, &[]);
        m.act(Do::Now(stats(&[(7, "cat", 90.0, 1.0)])), &[]);
        assert!(!m.open && m.unfolded.is_none() && m.past.len() == 2);
        m.act(Do::Open, &[]);
        assert_eq!(order(&m), ["cat"]);
        m.past.iter_mut().for_each(|p| p.at -= 100.0);
        m.act(Do::Now(stats(&[(7, "cat", 1.0, 1.0)])), &[]);
        assert_eq!(m.past.len(), 1, "nobody looked for a while");
    }

    #[test]
    fn warns_where_it_belongs() {
        let mut s = Stats::default();
        assert!([Topic::Cpu, Topic::Memory, Topic::Graphics, Topic::Disk].iter().all(|t| warning(&s, *t).is_none()));
        s.cpu.temp = Some(90.0);
        (s.mem.total, s.mem.used) = (100.0, 95.0);
        s.disks = vec![Disk { mount: "/".into(), used: 96.0, total: 100.0, ..Disk::default() }];
        assert_eq!(warning(&s, Topic::Cpu).unwrap(), "Hot · 90°");
        assert_eq!(warning(&s, Topic::Memory).unwrap(), "Almost full");
        assert_eq!(warning(&s, Topic::Disk).unwrap(), "/ almost full");
    }
}
