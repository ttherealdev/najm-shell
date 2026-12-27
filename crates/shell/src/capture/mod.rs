//! Screenshots and recordings: choosing what is taken, and what goes on while it is

mod view;

pub use view::{countdown, view};

use crate::act::Act;
use najm_core::config::Shot;
use najm_ui::input::{Key, Sym};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Spot {
    fn has(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}
/// The monitor in use, and the windows on it from front to back
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub output: String,
    pub scale: f32,
    pub at: (f32, f32),
    pub size: (f32, f32),
    pub windows: Vec<(Spot, String)>,
}

#[derive(Clone, Debug)]
pub enum Do {
    /// In this mode, or the last one; a film or a picture
    Open(Option<&'static str>, bool),
    Ready(Arc<Scene>, Option<String>),
    Close,
    Mode(&'static str),
    Video(bool),
    /// The pointer is held here
    Drag(f32, f32),
    Drop,
    Nudge(f32, f32, bool),
    /// Take this, or what is chosen
    Take(Option<Spot>),
    /// All of the monitor, without asking
    Now(String),
    Film(String),
    Tick(u32),
    Started(u32),
    Ended,
    Second(u32),
    Pause,
    Stop,
    Toggle,
}
pub enum Effect {
    Prepare(bool),
    Mode(&'static str),
    In(u64, Do),
    Shoot(String, Option<(Spot, f32)>, bool),
    Record(String),
    Signal(u32, bool),
}
#[derive(Clone, Copy)]
enum Hold {
    /// From this corner
    Corner(f32, f32),
    /// By this far from its own corner
    Move(f32, f32),
}
enum Next {
    Shoot(String, Option<(Spot, f32)>, bool),
    Record(String),
}
pub struct Film {
    pid: u32,
    pub seconds: u32,
    pub paused: bool,
}
impl Film {
    pub fn clock(&self) -> String {
        format!("{}:{:02}", self.seconds / 60, self.seconds % 60)
    }
}

#[derive(Default)]
pub struct Capture {
    pub open: bool,
    asked: bool,
    pub video: bool,
    scene: Arc<Scene>,
    still: Option<PathBuf>,
    /// Whether that has the pointer on it
    cursor: bool,
    chosen: Option<Spot>,
    hold: Option<Hold>,
    let_go: Option<Instant>,
    pub left: u32,
    next: Option<Next>,
    turn: u32,
    starting: bool,
    pub film: Option<Film>,
}

const CORNER: f32 = 14.0;
pub fn ratio(name: &str) -> f32 {
    name.split_once(':').and_then(|(w, h)| Some(w.parse::<f32>().ok()? / h.parse::<f32>().ok()?)).unwrap_or(0.0)
}

impl Capture {
    pub fn output(&self) -> &str {
        &self.scene.output
    }
    fn between(&self, a: (f32, f32), p: (f32, f32), ratio: f32) -> Spot {
        let (mut w, mut h) = ((p.0 - a.0).abs(), (p.1 - a.1).abs());
        if ratio > 0.0 {
            if w / h.max(1.0) > ratio { w = h * ratio } else { h = w / ratio }
        }
        self.inside(Spot { x: if p.0 < a.0 { a.0 - w } else { a.0 }, y: if p.1 < a.1 { a.1 - h } else { a.1 }, w, h })
    }
    fn inside(&self, s: Spot) -> Spot {
        let (w, h) = self.scene.size;
        let (sw, sh) = (s.w.min(w), s.h.min(h));
        Spot { x: s.x.clamp(0.0, w - sw), y: s.y.clamp(0.0, h - sh), w: sw, h: sh }
    }
    fn later(&mut self, seconds: u32, next: Next, out: &mut Vec<Effect>) {
        if seconds == 0 {
            return self.go(next, out);
        }
        (self.left, self.next, self.turn) = (seconds, Some(next), self.turn + 1);
        out.push(Effect::In(1000, Do::Tick(self.turn)));
    }
    fn go(&mut self, next: Next, out: &mut Vec<Effect>) {
        out.push(match next {
            Next::Shoot(o, part, frozen) => Effect::Shoot(o, part, frozen),
            Next::Record(t) => {
                self.starting = true;
                Effect::Record(t)
            }
        });
    }

    pub fn act(&mut self, d: Do, s: &Shot, countdown: u32) -> Vec<Effect> {
        let mut out = vec![];
        match d {
            Do::Open(..) if self.open || self.asked || self.film.is_some() || self.starting => {}
            Do::Open(mode, video) => {
                self.cursor = s.cursor;
                (self.asked, self.video, self.chosen, self.hold) = (true, video, None, None);
                out.extend(mode.map(Effect::Mode));
                out.push(Effect::Prepare(s.freeze || video));
            }
            Do::Ready(scene, still) if self.asked => (self.scene, self.still, self.open, self.asked) = (scene, still.map(Into::into), true, false),
            Do::Ready(..) => {}
            Do::Close => (self.open, self.asked, self.left, self.next, self.still) = (false, false, 0, None, None),
            Do::Mode(m) => {
                self.chosen = None;
                out.push(Effect::Mode(m));
            }
            Do::Video(v) => self.video = v,
            Do::Drag(x, y) => {
                let r = ratio(&s.ratio);
                match (self.hold, self.chosen) {
                    (Some(Hold::Corner(ax, ay)), _) => self.chosen = Some(self.between((ax, ay), (x, y), r)),
                    (Some(Hold::Move(ox, oy)), Some(c)) => self.chosen = Some(self.inside(Spot { x: x - ox, y: y - oy, ..c })),
                    (_, c) => {
                        let corner = c.and_then(|c| {
                            let all = [(c.x, c.y), (c.x + c.w, c.y), (c.x, c.y + c.h), (c.x + c.w, c.y + c.h)];
                            let i = all.iter().position(|q| (q.0 - x).abs() < CORNER && (q.1 - y).abs() < CORNER)?;
                            Some(all[3 - i])
                        });
                        self.hold = Some(match (corner, c) {
                            (Some((ax, ay)), _) => Hold::Corner(ax, ay),
                            (None, Some(c)) if c.has(x, y) => Hold::Move(x - c.x, y - c.y),
                            _ => {
                                self.chosen = None;
                                Hold::Corner(x, y)
                            }
                        });
                    }
                }
            }
            Do::Drop => {
                let moved = matches!(self.hold.take(), Some(Hold::Move(..)));
                self.chosen = self.chosen.filter(|c| c.w > 1.0 && c.h > 1.0);
                // two clicks inside take it
                if self.let_go.replace(Instant::now()).is_some_and(|t| moved && t.elapsed() < Duration::from_millis(400)) {
                    return self.act(Do::Take(None), s, countdown);
                }
            }
            Do::Nudge(dx, dy, grow) => {
                if let Some(c) = self.chosen {
                    let to = if grow { Spot { w: (c.w + dx).max(2.0), h: (c.h + dy).max(2.0), ..c } } else { Spot { x: c.x + dx, y: c.y + dy, ..c } };
                    self.chosen = Some(self.inside(to));
                }
            }
            Do::Take(part) => {
                let whole = s.mode == "screen";
                let all = Spot { w: self.scene.size.0, h: self.scene.size.1, ..Spot::default() };
                let Some(p) = part.or(self.chosen).or(whole.then_some(all)).filter(|p| p.w >= 2.0 && p.h >= 2.0) else { return out };
                let (k, at, output) = (self.scene.scale, self.scene.at, self.scene.output.clone());
                let p = Spot { x: p.x.round(), y: p.y.round(), w: p.w.round(), h: p.h.round() };
                // what was on the screen before this came up is there already
                let frozen = self.still.is_some() && s.delay == 0 && self.cursor == s.cursor;
                (self.open, self.still) = (false, None);
                if self.video {
                    let even = |v: f32| ((v * k / 2.0) as u32 * 2).max(2);
                    let target = if whole { output } else { format!("{}x{}+{}+{}", even(p.w), even(p.h), ((at.0 + p.x) * k).round(), ((at.1 + p.y) * k).round()) };
                    self.later(countdown, Next::Record(target), &mut out);
                } else {
                    self.later(s.delay, Next::Shoot(output, Some((p, k)), frozen), &mut out);
                }
            }
            Do::Now(output) => self.later(s.delay, Next::Shoot(output, None, false), &mut out),
            Do::Film(output) if self.film.is_none() && !self.starting => self.later(countdown, Next::Record(output), &mut out),
            Do::Film(_) => {}
            Do::Tick(n) if n == self.turn && self.left > 0 => {
                self.left -= 1;
                if self.left > 0 {
                    out.push(Effect::In(1000, Do::Tick(n)));
                } else if let Some(next) = self.next.take() {
                    self.go(next, &mut out);
                }
            }
            Do::Started(pid) => {
                (self.film, self.starting, self.turn) = (Some(Film { pid, seconds: 0, paused: false }), false, self.turn + 1);
                out.push(Effect::In(1000, Do::Second(self.turn)));
            }
            Do::Ended => (self.film, self.starting) = (None, false),
            Do::Second(n) => {
                if let Some(f) = self.film.as_mut().filter(|_| n == self.turn) {
                    f.seconds += !f.paused as u32;
                    out.push(Effect::In(1000, Do::Second(n)));
                }
            }
            Do::Pause => {
                if let Some(f) = &mut self.film {
                    f.paused = !f.paused;
                    out.push(Effect::Signal(f.pid, true));
                }
            }
            Do::Stop => out.extend(self.film.as_ref().map(|f| Effect::Signal(f.pid, false))),
            Do::Toggle if self.film.is_some() => return self.act(Do::Stop, s, countdown),
            Do::Toggle => return self.act(Do::Open(None, true), s, countdown),
            Do::Tick(_) => {}
        }
        out
    }

    pub fn key(&self, k: &Key) -> Option<Do> {
        let step = if k.shift { 10.0 } else { 1.0 };
        Some(match k.sym {
            Sym::Escape => Do::Close,
            Sym::Return | Sym::KP_Enter | Sym::space => Do::Take(None),
            Sym::r => Do::Mode("region"),
            Sym::w => Do::Mode("window"),
            Sym::s => Do::Mode("screen"),
            Sym::v => Do::Video(!self.video),
            Sym::Left => Do::Nudge(-step, 0.0, k.alt),
            Sym::Right => Do::Nudge(step, 0.0, k.alt),
            Sym::Up => Do::Nudge(0.0, -step, k.alt),
            Sym::Down => Do::Nudge(0.0, step, k.alt),
            _ => return None,
        })
    }
}

fn act(d: Do) -> Act {
    Act::Capture(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some(video: bool) -> (Capture, Shot) {
        let (mut c, s) = (Capture::default(), najm_core::config::Config::default().shot);
        c.act(Do::Open(None, video), &s, 0);
        c.act(Do::Ready(Scene { output: "DP-1".into(), scale: 2.0, at: (100.0, 0.0), size: (960.0, 540.0), windows: vec![] }.into(), None), &s, 0);
        (c, s)
    }

    #[test]
    fn a_region_is_drawn_moved_and_resized() {
        let (mut c, s) = some(false);
        for d in [Do::Drag(100.0, 100.0), Do::Drag(50.0, 60.0), Do::Drop] {
            c.act(d, &s, 0);
        }
        assert_eq!(c.chosen, Some(Spot { x: 50.0, y: 60.0, w: 50.0, h: 40.0 }));
        for d in [Do::Drag(75.0, 80.0), Do::Drag(2000.0, 80.0), Do::Drop] {
            c.act(d, &s, 0);
        }
        assert_eq!(c.chosen.unwrap().x, 910.0, "it stays on the screen");
        for d in [Do::Drag(911.0, 61.0), Do::Drag(900.0, 50.0), Do::Drop] {
            c.act(d, &s, 0);
        }
        assert_eq!(c.chosen, Some(Spot { x: 900.0, y: 50.0, w: 60.0, h: 50.0 }));
        let out = c.act(Do::Take(None), &s, 0);
        assert!(matches!(&out[..], [Effect::Shoot(o, Some((p, 2.0)), false)] if o == "DP-1" && p.w == 60.0) && !c.open);
    }

    #[test]
    fn the_frozen_picture_is_the_one_that_is_kept() {
        let (mut c, mut s) = some(false);
        let part = Some(Spot { w: 50.0, h: 50.0, ..Spot::default() });
        c.still = Some("x.png".into());
        assert!(matches!(c.act(Do::Take(part), &s, 0)[..], [Effect::Shoot(_, _, true)]));
        // the pointer was asked for only after it froze
        c.still = Some("x.png".into());
        s.cursor = true;
        assert!(matches!(c.act(Do::Take(part), &s, 0)[..], [Effect::Shoot(_, _, false)]));
    }

    #[test]
    fn a_film_counts_down_and_stops() {
        let (mut c, s) = some(true);
        c.act(Do::Take(Some(Spot { x: 10.0, y: 0.0, w: 101.4, h: 50.0 })), &s, 1);
        let out = c.act(Do::Tick(c.turn), &s, 1);
        assert!(matches!(&out[..], [Effect::Record(t)] if t == "202x100+220+0"));
        c.act(Do::Started(42), &s, 1);
        c.act(Do::Second(c.turn), &s, 1);
        assert_eq!(c.film.as_ref().unwrap().clock(), "0:01");
        assert!(matches!(c.act(Do::Toggle, &s, 1)[..], [Effect::Signal(42, false)]));
        c.act(Do::Ended, &s, 1);
        assert!(c.film.is_none());
    }
}
