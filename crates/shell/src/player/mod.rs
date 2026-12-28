pub mod eq;
mod view;

pub use view::{chip, view};

use crate::machine::{Life, Machine, Next, Wait};
use crate::services::audio::{Audio, Target};
use crate::services::cava::BARS;
use crate::services::lyrics::Lyrics;
use crate::services::media::{self, Loop, Player};
use crate::theme::Palette;
use eq::Equalizer;
use najm_core::config::{Config, Player as Settings};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tab {
    Words,
    Sound,
}

#[derive(Clone)]
pub enum Do {
    Tab(Tab),
    Words,
    Show(Tab),
    Eq(eq::Do),
    Edge(bool),
    Card(bool),
    Waited(Wait),
    Pin,
    Toggle,
    Close,

    Select(usize),
    NextPlayer,
    Shuffle,
    Repeat,
    Seeking(f32),
    Seek(f32),
    SeekDone(u32),
    Volume(f32),
    VolumeBy(f32),
    Mute,

    Levels(Arc<[f32]>),
    Fall,
    Lyrics(String, Lyrics),
    Nudge(f32),
    Back(u32),
}
pub enum Effect {
    In(u64, Do),
    Ask(Player, media::Do),
    Volume(Target, f32),
    Mute(Target, bool),
    Picture(String),
    Words(String, String, String, bool, f64),
    Eq(serde_json::Map<String, serde_json::Value>),
    Thock,
}

#[derive(Default)]
pub struct Music {
    machine: Machine,
    on_edge: bool,
    on_card: bool,
    pub players: Arc<[Player]>,
    chosen: String,
    pub art: Option<PathBuf>,
    art_url: String,
    pub palette: Option<Arc<Palette>>,

    lyrics: Lyrics,
    lyrics_key: String,
    known: HashMap<String, Lyrics>,
    nudge: f32,
    nudges: u32,

    pub tab: Option<Tab>,
    pub eq: Equalizer,
    // NOTE: The notes as they are heard, low to high; `levels` has the low ones in the middle.
    heard: Vec<f32>,
    levels: Vec<f32>,
    falling: bool,
    seeking: Option<f32>,
    sought: Option<f32>,
    seeks: u32,
    changes: u32,
    opened_at: u32,
}

const LEAVE_MS: u64 = 300;
const COUNT: usize = 36;

impl Music {
    pub fn player(&self) -> Option<&Player> {
        self.players.iter().find(|p| p.bus == self.chosen)
    }
    pub fn shown(&self) -> bool {
        self.machine.shown()
    }
    pub fn pinned(&self) -> bool {
        self.machine.pinned()
    }
    pub fn listens(&self) -> bool {
        self.shown() && self.player().is_some_and(|p| p.playing)
    }
    fn chosen_index(&self) -> usize {
        self.players.iter().position(|p| p.bus == self.chosen).unwrap_or(0)
    }

    fn stream<'a>(&self, a: &'a Audio) -> Option<&'a crate::services::audio::Playing> {
        let p = self.player()?;
        let keys: Vec<String> = [&p.desktop, &p.identity].into_iter().filter(|k| !k.is_empty()).map(|k| k.to_lowercase()).collect();
        let fits = |t: &str| !t.is_empty() && keys.iter().any(|k| k.contains(t) || t.contains(k.as_str()));
        a.apps.iter().find(|app| fits(&app.name.to_lowercase()) || app.icons.first().is_some_and(|b| fits(&b.to_lowercase())))
    }
    pub fn volume(&self, a: &Audio) -> Option<(f32, bool)> {
        match self.stream(a) {
            Some(s) => Some((s.level().volume, s.level().muted)),
            None => self.player()?.volume.map(|v| (v, false)),
        }
    }
    fn set_volume(&self, v: f32, a: &Audio, out: &mut Vec<Effect>) {
        let v = v.clamp(0.0, 1.0);
        match (self.stream(a), self.player()) {
            (Some(s), _) => out.push(Effect::Volume(Target::App(s.name.clone()), v)),
            (None, Some(p)) if p.volume.is_some() => out.push(Effect::Ask(p.clone(), media::Do::Volume(v))),
            _ => {}
        }
    }

    pub fn heard(&mut self, players: Arc<[Player]>) -> Vec<Effect> {
        let before = self.player().map(Player::key);
        let was = |bus: &str| self.players.iter().any(|p| p.bus == bus && p.playing);
        let started = players.iter().find(|p| p.playing && !was(&p.bus)).map(|p| p.bus.clone());
        let here = players.iter().find(|p| p.bus == self.chosen);
        let next = match (here, started) {
            (Some(p), Some(new)) if !p.playing => Some(new),
            (Some(_), _) => None,
            (None, _) => players.iter().find(|p| p.playing).or(players.first()).map(|p| p.bus.clone()),
        };
        self.players = players;
        self.chosen = next.unwrap_or_else(|| std::mem::take(&mut self.chosen));
        let mut out = vec![];
        self.changed(before, &mut out);
        out
    }
    fn changed(&mut self, before: Option<String>, out: &mut Vec<Effect>) {
        let now = self.player().cloned();
        if now.as_ref().map(Player::key) != before {
            self.changes += 1;
            (self.seeking, self.sought, self.nudge) = (None, None, 0.0);
        }
        let url = now.as_ref().map_or("", |p| p.art.as_str());
        if url != self.art_url {
            self.art_url = url.into();
            (self.art, self.palette) = (None, None);
            if !url.is_empty() {
                out.push(Effect::Picture(url.into()));
            }
        }
        if let (Some(p), Some(to)) = (&now, self.sought)
            && (p.progress() - to).abs() < 0.01
        {
            self.sought = None;
        }
        self.words(out);
    }
    fn words(&mut self, out: &mut Vec<Effect>) {
        let Some(p) = self.player().filter(|p| self.shown() && !p.title.is_empty()) else { return };
        let key = format!("{}\u{1}{}", p.title, p.artist);
        if key == self.lyrics_key {
            return;
        }
        let ask = Effect::Words(key.clone(), p.title.clone(), p.artist.clone(), p.is_browser(), p.length);
        self.lyrics = self.known.get(&key).cloned().unwrap_or(Lyrics::Loading);
        if self.lyrics == Lyrics::Loading {
            out.push(ask);
        }
        self.lyrics_key = key;
    }
    pub fn pictured(&mut self, url: &str, file: PathBuf, palette: Option<Arc<Palette>>) {
        if url == self.art_url {
            self.art = Some(file);
            self.palette = palette.or(self.palette.take());
        }
    }
    pub fn repaint(&self) -> Option<Effect> {
        (!self.art_url.is_empty()).then(|| Effect::Picture(self.art_url.clone()))
    }

    fn rise(&mut self, heard: &[f32]) {
        const SMOOTH: f32 = 0.55;
        self.heard.resize(BARS, 0.0);
        self.heard.iter_mut().zip(heard).for_each(|(v, h)| *v += (h - *v) * if h > v { 0.6 } else { 0.25 });
        self.levels.resize(COUNT, 0.0);
        let half = (COUNT as f32 - 1.0) / 2.0;
        for (i, level) in self.levels.iter_mut().enumerate() {
            let at = (i as f32 - half).abs() / half * (heard.len() as f32 - 1.0);
            let (a, f) = (at as usize, at.fract());
            let v = (heard[a] * (1.0 - f) + heard.get(a + 1).unwrap_or(&heard[a]) * f).min(1.0);
            *level += (v - *level) * if v > *level { 1.0 - SMOOTH * 0.45 } else { 1.0 - SMOOTH };
        }
    }
    pub fn act(&mut self, d: Do, all: &Config, a: &Audio) -> Vec<Effect> {
        let s = &all.player;
        let mut out = vec![];
        let was = self.shown();
        match d {
            Do::Tab(t) => {
                self.tab = if self.tab == Some(t) { None } else { Some(t) };
                self.eq.naming = None;
            }
            Do::Words => {
                let there = self.pinned() && self.tab == Some(Tab::Words);
                self.tab = Some(Tab::Words);
                self.machine.go(if there { Life::Hidden } else { Life::Open });
            }
            Do::Show(t) => {
                self.tab = Some(t);
                self.machine.go(Life::Open);
            }
            Do::Eq(d) => out.extend(self.eq.act(d, &all.eq).into_iter().map(|e| match e {
                eq::Effect::Set(all) => Effect::Eq(all),
                eq::Effect::Thock => Effect::Thock,
            })),
            Do::Edge(on) => {
                self.on_edge = on;
                self.hover(s, &mut out);
            }
            Do::Card(on) => {
                self.on_card = on;
                self.hover(s, &mut out);
            }
            Do::Waited(w) => {
                if let Some(Next::ToClose(w)) = self.machine.waited(w, self.seeking.is_some() || self.eq.holds().is_some() || self.eq.naming.is_some()) {
                    out.push(Effect::In(LEAVE_MS, Do::Waited(w)));
                }
            }
            Do::Pin => self.machine.go(Life::Open),
            // NOTE: A press on what only came by hovering keeps it.
            Do::Toggle => self.machine.go(if self.pinned() { Life::Hidden } else { Life::Open }),
            Do::Close => self.machine.go(Life::Hidden),

            Do::NextPlayer if !self.players.is_empty() => return self.act(Do::Select((self.chosen_index() + 1) % self.players.len()), all, a),
            Do::NextPlayer => {}
            Do::Select(i) => {
                let before = self.player().map(Player::key);
                if let Some(p) = self.players.get(i) {
                    self.chosen = p.bus.clone();
                }
                self.changed(before, &mut out);
            }
            Do::Shuffle => {
                if let Some((p, on)) = self.player().and_then(|p| Some((p, p.shuffle?))) {
                    out.push(Effect::Ask(p.clone(), media::Do::Shuffle(!on)));
                }
            }
            Do::Repeat => {
                if let Some((p, l)) = self.player().and_then(|p| Some((p, p.repeat?))) {
                    let next = match l {
                        Loop::None => Loop::List,
                        Loop::List => Loop::Track,
                        Loop::Track => Loop::None,
                    };
                    out.push(Effect::Ask(p.clone(), media::Do::Repeat(next)));
                }
            }
            Do::Seeking(to) => self.seeking = Some(to),
            Do::Seek(to) => {
                self.seeking = None;
                if let Some(p) = self.player().filter(|p| p.can_seek && p.length > 0.0).cloned() {
                    (self.sought, self.seeks) = (Some(to), self.seeks + 1);
                    out.push(Effect::In(1500, Do::SeekDone(self.seeks)));
                    out.push(Effect::Ask(p.clone(), media::Do::Seek(to as f64 * p.length)));
                    let mut all = self.players.to_vec();
                    all.iter_mut().filter(|x| x.bus == p.bus).for_each(|x| x.moved(to as f64 * p.length));
                    self.players = all.into();
                }
            }
            Do::SeekDone(n) => {
                if n == self.seeks {
                    self.sought = None;
                }
            }
            Do::Volume(v) => self.set_volume(v, a, &mut out),
            Do::VolumeBy(by) => {
                if let Some((v, _)) = self.volume(a) {
                    self.set_volume(v + by, a, &mut out);
                }
            }
            Do::Mute => {
                if let Some(s) = self.stream(a) {
                    out.push(Effect::Mute(Target::App(s.name.clone()), !s.level().muted));
                }
            }

            Do::Levels(l) => {
                if self.listens() && l.len() >= BARS {
                    self.rise(&l);
                } else if !self.falling && self.levels.iter().any(|v| *v > 0.0) {
                    self.falling = true;
                    out.push(Effect::In(16, Do::Fall));
                }
            }
            Do::Fall => {
                self.falling = false;
                if !self.listens() {
                    self.levels.iter_mut().chain(&mut self.heard).for_each(|v| *v = if *v * 0.86 > 0.005 { *v * 0.86 } else { 0.0 });
                    if self.levels.iter().any(|v| *v > 0.0) {
                        self.falling = true;
                        out.push(Effect::In(16, Do::Fall));
                    }
                }
            }
            Do::Lyrics(key, l) => {
                if l != Lyrics::Unreachable {
                    self.known.insert(key.clone(), l.clone());
                }
                if key == self.lyrics_key {
                    self.lyrics = l;
                }
            }
            Do::Nudge(steps) => {
                self.nudge -= steps * 72.0;
                self.nudges += 1;
                out.push(Effect::In(2500, Do::Back(self.nudges)));
            }
            Do::Back(n) => {
                if n == self.nudges && self.lyrics.timed().is_some() {
                    self.nudge = 0.0;
                }
            }
        }
        if !self.shown() {
            self.eq.naming = None;
        }
        if self.shown() && !was {
            self.opened_at = self.changes;
            if let Some(p) = self.player() {
                out.push(Effect::Ask(p.clone(), media::Do::Look));
            }
            self.words(&mut out);
        }
        out
    }
    fn hover(&mut self, s: &Settings, out: &mut Vec<Effect>) {
        match self.machine.pointer(self.on_edge || self.on_card) {
            Some(Next::ToOpen(w)) if s.hover_open => out.push(Effect::In(s.hover_delay as u64, Do::Waited(w))),
            Some(Next::ToClose(w)) => out.push(Effect::In(LEAVE_MS, Do::Waited(w))),
            _ => {}
        }
    }
}

fn act(d: Do) -> crate::act::Act {
    crate::act::Act::Player(d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::audio::{Level, Playing};
    use crate::services::media::tests::player;

    #[test]
    fn the_one_that_starts_comes_to_the_front() {
        let mut m = Music::default();
        m.heard([player("a", false), player("b", false)].into());
        assert_eq!(m.player().unwrap().bus, "a");
        m.heard([player("a", false), player("b", true)].into());
        assert_eq!(m.player().unwrap().bus, "b");
        m.heard([player("a", true), player("b", true)].into());
        assert_eq!(m.player().unwrap().bus, "b", "it still plays");
        m.heard([player("a", true)].into());
        assert_eq!(m.player().unwrap().bus, "a");
        m.heard([].into());
        assert!(m.player().is_none());
    }

    #[test]
    fn words_are_looked_for_once_and_only_when_seen() {
        let (mut m, s, a) = (Music::default(), Config::default(), Audio::default());
        let asks = |out: &[Effect]| out.iter().filter(|e| matches!(e, Effect::Words(..))).count();
        assert_eq!(asks(&m.heard([player("a", true)].into())), 0);
        assert_eq!(asks(&m.act(Do::Pin, &s, &a)), 1);
        assert_eq!(asks(&m.heard([player("a", false)].into())), 0);
        let key = m.lyrics_key.clone();
        m.act(Do::Lyrics("another song".into(), Lyrics::Instrumental), &s, &a);
        assert_eq!(m.lyrics, Lyrics::Loading);
        m.act(Do::Lyrics(key, Lyrics::Unknown), &s, &a);
        assert_eq!(m.lyrics, Lyrics::Unknown);
    }

    #[test]
    fn its_volume_is_the_one_in_the_mixer() {
        let (mut m, s) = (Music::default(), Config::default());
        let mut p = player("a", true);
        p.identity = "Spotify".into();
        m.heard([p].into());
        let app = Playing { name: "spotify".into(), icons: vec![], streams: vec![(3, Level { volume: 0.4, muted: false })] };
        let a = Audio { apps: vec![app], ..Audio::default() };
        assert_eq!(m.volume(&a), Some((0.4, false)));
        assert!(matches!(&m.act(Do::VolumeBy(0.05), &s, &a)[..], [Effect::Volume(Target::App(n), v)] if n == "spotify" && (*v - 0.45).abs() < 1e-6));
        assert_eq!(m.volume(&Audio::default()), None);
    }

    #[test]
    fn stays_while_a_band_is_held() {
        let (mut m, s, a) = (Music::default(), Config::default(), Audio::default());
        let wait = |out: Vec<Effect>| out.into_iter().find_map(|e| if let Effect::In(_, d @ Do::Waited(_)) = e { Some(d) } else { None });
        let open = wait(m.act(Do::Edge(true), &s, &a)).unwrap();
        m.act(open, &s, &a);
        assert!(m.shown() && !m.pinned());
        m.act(Do::Eq(eq::Do::Band(0, 5.0)), &s, &a);
        let leave = wait(m.act(Do::Edge(false), &s, &a)).unwrap();
        let again = wait(m.act(leave, &s, &a)).expect("it waits for the hand");
        m.act(Do::Eq(eq::Do::LetGo), &s, &a);
        m.act(again, &s, &a);
        assert!(!m.shown());
    }

    #[test]
    fn low_notes_are_in_the_middle() {
        let mut m = Music::default();
        let mut heard = [0.0; BARS];
        heard[..8].fill(1.0);
        (0..10).for_each(|_| m.rise(&heard));
        assert!(m.levels[18] > 0.8 && m.levels[0] < 0.01 && (m.levels[17] - m.levels[18]).abs() < 1e-6);
    }
}
