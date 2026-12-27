mod find;
mod view;

pub use find::{Face, Item, Mode, Run, rank};
pub use view::view;

use crate::act::Act;
use crate::machine::{Life, Machine, Next, Wait};
use crate::services::{apps::App, emoji::Emojis, search::Found};
use crate::services::walls::Preset;
use find::CATEGORIES;
use najm_core::config::Config;
use najm_ui::input::{Key, Sym};
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub enum Do {
    Edge(bool),
    Panel(bool),
    Waited(Wait),
    Pull(f32),
    Pin,
    Glance,
    Gone(u32),
    Toggle,
    Close,
    Search(String),

    Query(String),
    Category(usize),
    Cycle(i32),
    Step(i32),
    Row(i32),
    Point(usize),
    Wheel(f32),
    Launch(usize),
    LaunchCurrent,
    Files(String, Arc<[Found]>),
    Emojis(Arc<Emojis>),
    Recent(Vec<String>),
    Presets(Arc<[Preset]>),

    Settled(u32),
    Go,
    Disarm(u32),
    FindSoon(u32),
}
pub enum Effect {
    In(u64, Do),
    Refresh,
    Find(String),
    LoadEmojis,
    LoadPresets,
    Run(Run),
}

#[derive(Default)]
pub struct Launcher {
    machine: Machine,
    on_edge: bool,
    on_panel: bool,
    query: String,
    category: usize,
    mode: Mode,
    results: Rc<Vec<Item>>,
    turn: u32,
    current: usize,
    scroll: f32,
    settled: bool,
    openings: u32,
    by_itself: bool,
    armed: Option<String>,
    arms: u32,
    launching: Option<(usize, Item)>,
    finds: u32,

    apps: Vec<Arc<App>>,
    extra: Vec<Item>,
    recent: Vec<String>,
    files: Arc<[Found]>,
    emojis: Option<Arc<Emojis>>,
    presets: Option<Arc<[Preset]>>,
}

const LEAVE_MS: u64 = 350;
const GLANCE_MS: u64 = 9000;

impl Launcher {
    pub fn shown(&self) -> bool {
        self.machine.shown()
    }
    pub fn engaged(&self) -> bool {
        self.machine.pinned() || self.shown() && !self.query.is_empty()
    }
    // NOTE: It came because something was plugged in: it must not take the keys of whoever is typing.
    pub fn by_itself(&self) -> bool {
        self.by_itself
    }
    pub fn apps(&self) -> &[Arc<App>] {
        &self.apps
    }
    pub fn mode(&self) -> Mode {
        self.mode
    }
    pub fn wall_words(&self) -> String {
        find::command(&self.query).1.to_lowercase()
    }
    pub fn renew(&mut self, s: &Config, night: &str) {
        self.refresh(s, night, false);
    }
    pub fn set_apps(&mut self, apps: &[Arc<App>], s: &Config, night: &str) {
        self.apps = apps.to_vec();
        self.refresh(s, night, false);
    }

    pub fn set_extra(&mut self, extra: Vec<Item>, s: &Config, night: &str) {
        self.extra = extra;
        self.refresh(s, night, false);
    }

    fn columns(&self) -> usize {
        if self.mode.rows() { 1 } else { view::COLUMNS }
    }

    fn refresh(&mut self, s: &Config, night: &str, fresh: bool) {
        let q = find::search(&self.query);
        self.mode = Mode::of(&self.query, s);
        let results = match self.mode {
            Mode::Apps => find::apps(&q, &self.apps, &self.recent, self.category),
            Mode::Commands => find::commands(&q, s, night, &self.extra),
            Mode::Maths => find::maths(&self.query),
            Mode::Emoji => self.emojis.as_ref().map_or(vec![], |e| find::signs(&self.query, e, s.emoji.skin)),
            Mode::Files => find::files(&self.files),
            Mode::Schemes => find::schemes(&self.query, s, self.presets.as_deref().unwrap_or_default()),
            Mode::Walls | Mode::Clips => vec![],
        };
        let same = !fresh && results.len() == self.results.len() && results.iter().zip(self.results.iter()).all(|(a, b)| a.id == b.id);
        self.results = Rc::new(results);
        if !same {
            (self.current, self.scroll) = (0, 0.0);
            self.turn += 1;
        }
    }

    fn opened(&mut self, query: String, s: &Config, night: &str, out: &mut Vec<Effect>) {
        self.openings += 1;
        (self.query, self.category, self.settled) = (query, 0, false);
        (self.armed, self.launching) = (None, None);
        self.refresh(s, night, true);
        out.push(Effect::Refresh);
        out.push(Effect::In(600, Do::Settled(self.openings)));
        self.typed(out);
    }
    fn typed(&mut self, out: &mut Vec<Effect>) {
        match self.mode {
            Mode::Emoji if self.emojis.is_none() => out.push(Effect::LoadEmojis),
            Mode::Schemes if self.presets.is_none() => out.push(Effect::LoadPresets),
            Mode::Files => {
                self.finds += 1;
                out.push(Effect::In(160, Do::FindSoon(self.finds)));
            }
            _ => {}
        }
    }
    fn go(&mut self, to: Life, query: String, s: &Config, night: &str, out: &mut Vec<Effect>) {
        let was = self.shown();
        self.machine.go(to);
        if !was && self.shown() {
            self.opened(query, s, night, out);
        }
    }
    fn hover(&mut self, s: &Config, out: &mut Vec<Effect>) {
        let inside = self.on_edge || self.on_panel;
        match self.machine.pointer(inside) {
            Some(Next::ToOpen(w)) if s.launcher.hover_open => out.push(Effect::In(s.launcher.hover_delay as u64, Do::Waited(w))),
            Some(Next::ToClose(w)) => out.push(Effect::In(LEAVE_MS, Do::Waited(w))),
            _ => {}
        }
    }
    fn select(&mut self, i: usize) {
        if i >= self.results.len() {
            return;
        }
        self.current = i;
        let (cell, room) = (view::cell_height(self.mode), view::grid_height(self.mode));
        let top = (i / self.columns()) as f32 * cell;
        if top < self.scroll {
            self.scroll = top;
        } else if top + cell > self.scroll + room {
            self.scroll = top + cell - room;
        }
    }
    fn step(&mut self, by: i32) {
        if !self.results.is_empty() {
            self.select((self.current as i32 + by).clamp(0, self.results.len() as i32 - 1) as usize);
        }
    }

    pub fn act(&mut self, what: Do, s: &Config, night: &str) -> Vec<Effect> {
        let mut out = vec![];
        match what {
            Do::Edge(on) => {
                self.on_edge = on;
                self.hover(s, &mut out);
            }
            Do::Panel(on) => {
                self.on_panel = on;
                self.by_itself &= !on;
                self.hover(s, &mut out);
            }
            Do::Waited(w) => {
                let was = self.shown();
                if let Some(Next::ToClose(w)) = self.machine.waited(w, !self.query.is_empty()) {
                    out.push(Effect::In(LEAVE_MS, Do::Waited(w)));
                }
                if self.shown() && !was {
                    self.opened(String::new(), s, night, &mut out);
                }
            }
            Do::Pull(y) => {
                const FAR: f32 = 50.0;
                if y < -FAR && !self.machine.pinned() {
                    self.go(Life::Open, String::new(), s, night, &mut out);
                } else if y > FAR {
                    self.machine.go(Life::Hidden);
                }
            }
            Do::Pin => {
                self.by_itself = false;
                self.go(Life::Open, String::new(), s, night, &mut out);
            }
            Do::Glance if !self.shown() => {
                self.go(Life::Peek, String::new(), s, night, &mut out);
                self.by_itself = true;
                out.push(Effect::In(GLANCE_MS, Do::Gone(self.openings)));
            }
            Do::Glance => {}
            Do::Gone(n) => {
                if n == self.openings && self.by_itself {
                    self.machine.go(Life::Hidden);
                    self.by_itself = false;
                }
            }
            Do::Toggle if self.by_itself => return self.act(Do::Pin, s, night),
            Do::Toggle => {
                let to = if self.shown() { Life::Hidden } else { Life::Open };
                self.go(to, String::new(), s, night, &mut out);
            }
            Do::Close => {
                self.machine.go(Life::Hidden);
                self.by_itself = false;
            }
            Do::Search(q) => {
                if self.shown() {
                    return self.act(Do::Query(q), s, night);
                }
                self.go(Life::Open, q, s, night, &mut out);
            }

            Do::Query(q) => {
                let before = (self.mode, find::search(&self.query));
                self.query = q;
                self.refresh(s, night, false);
                if before != (self.mode, find::search(&self.query)) {
                    self.turn += 1;
                    self.typed(&mut out);
                }
            }
            Do::Category(i) => {
                self.category = i;
                self.refresh(s, night, true);
            }
            Do::Cycle(by) => return self.act(Do::Category((self.category as i32 + by).rem_euclid(CATEGORIES.len() as i32) as usize), s, night),
            Do::Step(by) => self.step(by),
            Do::Row(by) => self.step(by * self.columns() as i32),
            Do::Point(i) => self.select(i),
            Do::Wheel(steps) => {
                let (cell, rows) = (view::cell_height(self.mode), self.results.len().div_ceil(self.columns()));
                let most = (rows as f32 * cell - view::grid_height(self.mode)).max(0.0);
                self.scroll = (self.scroll - steps * cell).clamp(0.0, most);
            }
            Do::LaunchCurrent => return self.act(Do::Launch(self.current), s, night),
            Do::Launch(i) => {
                let Some(item) = self.results.get(i).filter(|_| self.launching.is_none()).cloned() else { return out };
                if item.confirm && self.armed.as_ref() != Some(&item.id) {
                    self.arms += 1;
                    self.armed = Some(item.id);
                    out.push(Effect::In(3000, Do::Disarm(self.arms)));
                } else {
                    (self.current, self.launching) = (i, Some((i, item)));
                    out.push(Effect::In(240, Do::Go));
                }
            }
            Do::Go => {
                let Some((_, item)) = self.launching.take() else { return out };
                if let Run::App(a) = &item.run {
                    self.recent.retain(|r| *r != a.id);
                    self.recent.insert(0, a.id.clone());
                }
                if let Run::Query(q) = item.run {
                    return self.act(Do::Query(q.into()), s, night);
                }
                if !item.keep {
                    self.machine.go(Life::Hidden);
                }
                out.push(Effect::Run(item.run));
            }

            Do::Files(query, found) => {
                if self.mode == Mode::Files && file_query(&self.query) == query {
                    self.files = found;
                    self.refresh(s, night, false);
                }
            }
            Do::FindSoon(n) => {
                if n == self.finds && self.mode == Mode::Files {
                    let q = file_query(&self.query);
                    if q.chars().count() < 2 {
                        self.files = [].into();
                        self.refresh(s, night, false);
                    } else {
                        out.push(Effect::Find(q));
                    }
                }
            }
            Do::Emojis(e) => {
                self.emojis = Some(e);
                self.refresh(s, night, false);
            }
            Do::Presets(p) => {
                self.presets = Some(p);
                self.refresh(s, night, false);
            }
            Do::Recent(r) => {
                self.recent = r;
                self.refresh(s, night, false);
            }
            Do::Settled(n) => self.settled |= n == self.openings,
            Do::Disarm(n) => {
                if n == self.arms {
                    self.armed = None;
                }
            }
        }
        out
    }
    pub fn terminal(&self) -> Option<Arc<App>> {
        self.apps.iter().find(|a| a.categories.iter().any(|c| c == "TerminalEmulator")).cloned()
    }

    pub fn key(&self, k: &Key) -> Option<Do> {
        Some(match k.sym {
            Sym::Right => Do::Step(1),
            Sym::Left => Do::Step(-1),
            Sym::Down => Do::Row(1),
            Sym::Up => Do::Row(-1),
            Sym::Page_Down => Do::Row(3),
            Sym::Page_Up => Do::Row(-3),
            Sym::ISO_Left_Tab => Do::Cycle(-1),
            Sym::Tab => Do::Cycle(if k.shift { -1 } else { 1 }),
            Sym::Return | Sym::KP_Enter => Do::LaunchCurrent,
            Sym::Escape if !self.query.is_empty() => Do::Query(String::new()),
            Sym::Escape => Do::Close,
            _ => return None,
        })
    }
}
fn file_query(q: &str) -> String {
    q.trim_start_matches('/').trim().into()
}

fn act(d: Do) -> Act {
    Act::Launcher(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_apps(n: usize) -> (Launcher, Config) {
        let s = Config::default();
        let mut l = Launcher::default();
        let apps: Vec<_> = (0..n).map(|i| Arc::new(App { id: format!("app{i}"), name: format!("App {i}"), ..Default::default() })).collect();
        l.set_apps(&apps, &s, "");
        l.act(Do::Pin, &s, "");
        (l, s)
    }
    fn shown(l: &Launcher) -> Vec<&str> {
        l.results.iter().map(|r| r.id.as_str()).collect()
    }

    #[test]
    fn typing_narrows_and_starts_again_at_the_top() {
        let (mut l, s) = with_apps(30);
        l.act(Do::Row(2), &s, "");
        assert_eq!(l.current, 2 * view::COLUMNS);
        l.act(Do::Query("app 1".into()), &s, "");
        assert_eq!((l.results.len(), l.current), (12, 0), "1, 10 to 19, and 21 has the letters too");
        let turn = l.turn;
        l.act(Do::Query("app 1 ".into()), &s, "");
        assert_eq!(l.turn, turn, "a space at the end changes nothing");
        l.act(Do::Query("> restart".into()), &s, "");
        assert_eq!(shown(&l)[0], "reboot");
    }

    #[test]
    fn the_list_follows_what_is_chosen() {
        let (mut l, s) = with_apps(80);
        l.act(Do::Row(9), &s, "");
        assert_eq!((l.current, l.scroll), (9 * view::COLUMNS, 10.0 * view::cell_height(Mode::Apps) - view::grid_height(Mode::Apps)));
        l.act(Do::Wheel(100.0), &s, "");
        assert_eq!(l.scroll, 0.0);
        l.act(Do::Step(-80), &s, "");
        assert_eq!((l.current, l.scroll), (0, 0.0));
    }

    #[test]
    fn launching_closes_it_and_is_remembered() {
        let (mut l, s) = with_apps(3);
        let wait = l.act(Do::Launch(2), &s, "");
        let Some(Effect::In(240, go @ Do::Go)) = wait.into_iter().next() else { panic!("it waits for the animation") };
        assert!(l.act(Do::Launch(1), &s, "").is_empty(), "one at a time");
        assert!(matches!(l.act(go, &s, "")[..], [Effect::Run(Run::App(_))]));
        assert!(!l.shown());
        l.act(Do::Pin, &s, "");
        assert_eq!(shown(&l)[0], "app2");
    }

    #[test]
    fn shutting_down_has_to_be_said_twice() {
        let (mut l, s) = with_apps(0);
        l.act(Do::Query(">shut down".into()), &s, "");
        l.act(Do::LaunchCurrent, &s, "");
        assert_eq!((l.armed.as_deref(), l.launching.is_some()), (Some("poweroff"), false));
        l.act(Do::LaunchCurrent, &s, "");
        assert!(l.launching.is_some());
    }

    #[test]
    fn a_glance_leaves_by_itself() {
        let (mut l, s) = with_apps(3);
        l.act(Do::Close, &s, "");
        l.act(Do::Glance, &s, "");
        assert!(l.shown() && l.by_itself() && !l.engaged());
        l.act(Do::Gone(l.openings), &s, "");
        assert!(!l.shown());
        l.act(Do::Glance, &s, "");
        l.act(Do::Panel(true), &s, "");
        l.act(Do::Gone(l.openings), &s, "");
        assert!(l.shown() && !l.by_itself(), "somebody is using it");
        l.act(Do::Close, &s, "");
        l.act(Do::Glance, &s, "");
        l.act(Do::Toggle, &s, "");
        assert!(l.engaged(), "the shortcut takes it over");
    }

    #[test]
    fn a_peek_with_words_in_it_stays() {
        let s = Config::default();
        let mut l = Launcher::default();
        let wait = |out: Vec<Effect>| out.into_iter().find_map(|e| if let Effect::In(_, d @ Do::Waited(_)) = e { Some(d) } else { None });
        let open = wait(l.act(Do::Edge(true), &s, "")).unwrap();
        l.act(open, &s, "");
        assert!(l.shown() && !l.engaged());
        l.act(Do::Query("x".into()), &s, "");
        assert!(l.engaged());
        let close = wait(l.act(Do::Edge(false), &s, "")).unwrap();
        let again = wait(l.act(close, &s, "")).unwrap();
        assert!(l.shown());
        l.act(Do::Query("".into()), &s, "");
        l.act(again, &s, "");
        assert!(!l.shown());
    }
}
