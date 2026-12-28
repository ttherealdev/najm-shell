mod view;

pub use view::view;

use crate::act::Act;
use crate::services::hypr::{Space, Win};
use najm_ui::images::Pixels;
use najm_ui::input::{Key, Sym};
use najm_ui::paint::Rect;
use najm_ui::peek::Want;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub enum Do {
    Toggle,
    Close,
    Spaces(Arc<[Space]>, i32),
    Shot(u64, Arc<Pixels>),
    Failed,
    Begin(u32),
    Again(u32),
    Gone,
    Query(String),
    Step(i32, i32),
    Over(i32, bool),
    Go(i32),
    Take(String),
    Quit(String),
    // NOTE: How far it was pulled, where the pointer is, and whether it was let go.
    Drag(String, (f32, f32), (f32, f32), bool),
    Enter,
    Nothing,
}
#[derive(Debug, PartialEq)]
pub enum Effect {
    Ask,
    Watch(Vec<Want>),
    Rest,
    In(u64, Again),
    Workspace(i32),
    Focus(String),
    Quit(String),
    Send(String, String),
    Swap(String, String),
    Place(String, i32, i32),
    // NOTE: Apps on a hidden workspace are told not to draw. While somebody looks at them, they may.
    Wake(Vec<String>, bool),
}
#[derive(Debug, PartialEq)]
pub enum Again {
    Begin(u32),
    Ask(u32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Life {
    Hidden,
    Asked,
    Open,
    Leaving,
}
struct Shot {
    frame: u64,
    pixels: Arc<Pixels>,
}
struct Drag {
    window: String,
    by: (f32, f32),
}

pub struct Overview {
    life: Life,
    turn: u32,
    spaces: Vec<Space>,
    shots: HashMap<u64, Shot>,
    // NOTE: The workspace the camera comes from, and in the end goes into.
    centre: i32,
    chosen: i32,
    over: Option<i32>,
    // NOTE: The window under the pointer, to change places with the one in the hand.
    beneath: Option<String>,
    drag: Option<Drag>,
    query: String,
    pick: usize,
    awake: Vec<String>,
    landing: Option<String>,
}
impl Default for Overview {
    fn default() -> Self {
        let (spaces, shots) = (vec![], HashMap::new());
        Self { life: Life::Hidden, turn: 0, spaces, shots, centre: 1, chosen: 1, over: None, beneath: None, drag: None, query: String::new(), pick: 0, awake: vec![], landing: None }
    }
}

// NOTE: Without a picture of every window by then, it opens anyway.
const PATIENCE: u64 = 160;
const EVERY: u64 = 500;
const TOP: f32 = 104.0;
const LOW: f32 = 40.0;
const SIDE: f32 = 64.0;
const GAP: f32 = 30.0;
const LABEL: f32 = 40.0;

pub fn number(address: &str) -> u64 {
    u64::from_str_radix(address.trim_start_matches("0x"), 16).unwrap_or(0)
}

fn columns(n: usize, (w, h): (f32, f32)) -> (usize, f32) {
    let wide = |cols: usize| {
        let rows = n.div_ceil(cols) as f32;
        let across = (w - SIDE * 2.0 - GAP * (cols as f32 - 1.0)) / cols as f32;
        let down = ((h - TOP - LOW - GAP * (rows - 1.0)) / rows - LABEL) * w / h;
        across.min(down).min(w * 0.44).max(40.0)
    };
    (1..=n.max(1)).map(|c| (c, wide(c))).fold((1, 0.0), |best, now| if now.1 > best.1 + 0.5 { now } else { best })
}
fn slots(n: usize, size: (f32, f32)) -> Vec<Rect> {
    let (cols, w) = columns(n, size);
    let h = w * size.1 / size.0;
    let rows = n.div_ceil(cols);
    let tall = rows as f32 * (h + LABEL) + (rows as f32 - 1.0) * GAP;
    let top = TOP + ((size.1 - TOP - LOW - tall) / 2.0).max(0.0);
    let place = |i: usize| {
        let (row, here) = (i / cols, if i / cols + 1 == rows { n - (rows - 1) * cols } else { cols });
        let long = here as f32 * w + (here as f32 - 1.0) * GAP;
        Rect::new(((size.0 - long) / 2.0 + (i % cols) as f32 * (w + GAP)).round(), (top + row as f32 * (h + LABEL + GAP)).round(), w.round(), h.round())
    };
    (0..n).map(place).collect()
}

// NOTE: Where a window is on its card. It may lie half outside its screen, or on none at all; here it must be
// there to be taken.
fn place(s: &Space, w: &Win, slot: Rect) -> Rect {
    let k = (slot.w / s.area.2.max(1) as f32).min(slot.h / s.area.3.max(1) as f32);
    let (ww, wh) = ((w.area.2 as f32 * k).clamp(12.0, slot.w), (w.area.3 as f32 * k).clamp(10.0, slot.h));
    let x = slot.x + ((w.area.0 - s.area.0) as f32 * k).clamp(0.0, slot.w - ww);
    let y = slot.y + ((w.area.1 - s.area.1) as f32 * k).clamp(0.0, slot.h - wh);
    Rect::new(x, y, ww, wh)
}

fn fits(w: &Win, words: &str) -> bool {
    let all = format!("{} {}", w.class, w.title).to_lowercase();
    words.split_whitespace().all(|p| all.contains(p))
}

impl Overview {
    pub fn shown(&self) -> bool {
        matches!(self.life, Life::Open | Life::Leaving)
    }
    pub fn asked(&self) -> bool {
        matches!(self.life, Life::Asked | Life::Open)
    }
    pub fn open(&self) -> bool {
        self.life == Life::Open
    }
    fn searching(&self) -> bool {
        !self.query.trim().is_empty()
    }
    // NOTE: What the words fit, last used first.
    fn found(&self) -> Vec<&Win> {
        if !self.searching() {
            return vec![];
        }
        let words = self.query.to_lowercase();
        let mut all: Vec<&(Win, i32)> = self.spaces.iter().flat_map(|s| &s.windows).filter(|(w, _)| fits(w, &words)).collect();
        all.sort_by_key(|w| w.1);
        all.into_iter().map(|w| &w.0).collect()
    }
    fn picked(&self) -> Option<&Win> {
        let all = self.found();
        all.get(self.pick.min(all.len().saturating_sub(1))).copied()
    }

    // NOTE: The first free number comes along as an empty one, to drop a window on.
    fn take_in(&mut self, new: &[Space], focused: i32) {
        self.spaces = new.iter().filter(|s| s.id > 0 || !s.windows.is_empty()).cloned().collect();
        let free = (1..).find(|i| !self.spaces.iter().any(|s| s.id == *i && (!s.windows.is_empty() || s.id == focused))).unwrap_or(1);
        self.spaces.retain(|s| s.id < 0 || s.id == focused || !s.windows.is_empty());
        let area = self.spaces.iter().find(|s| s.id == focused).or(self.spaces.first()).map(|s| s.area).unwrap_or_default();
        self.spaces.push(Space { id: free, name: free.to_string(), area, windows: vec![] });
        self.spaces.sort_by_key(|s| (s.id < 0, s.id.abs()));
        self.shots.retain(|n, _| new.iter().any(|s| s.windows.iter().any(|w| number(&w.0.address) == *n)));
    }
    fn wants(&self, size: (f32, f32)) -> Vec<Want> {
        let slot = columns(self.spaces.len(), size).1;
        let width = |s: &Space, w: &Win| (w.area.2 as f32 * slot / s.area.2.max(1) as f32).ceil().max(16.0) as u32;
        self.spaces.iter().flat_map(|s| s.windows.iter().map(move |(w, _)| Want { window: number(&w.address), width: width(s, w) })).collect()
    }
    fn leave(&mut self, to: i32) {
        (self.life, self.centre, self.chosen) = (Life::Leaving, to, to);
        (self.drag, self.over, self.beneath) = (None, None, None);
        self.turn += 1;
    }
    fn space_of(&self, address: &str) -> Option<i32> {
        self.spaces.iter().find(|s| s.windows.iter().any(|w| w.0.address == address)).map(|s| s.id)
    }

    pub fn busy(&self) -> bool {
        self.drag.is_some() || self.life == Life::Leaving
    }
    // NOTE: By where things belong, not by where they are drawn: what makes room moves away from the pointer,
    // and would come back at once.
    fn hover(&mut self, window: &str, at: (f32, f32), size: (f32, f32)) {
        let places = slots(self.spaces.len(), size);
        let here = self.spaces.iter().zip(&places).find(|(_, r)| Rect::new(r.x, r.y, r.w, r.h + LABEL).contains(at.0, at.1));
        self.over = here.map(|(s, _)| s.id);
        let on = |s: &Space, r: &Rect| s.windows.iter().rev().map(|w| &w.0).find(|w| w.address != window && place(s, w, *r).contains(at.0, at.1)).map(|w| w.address.clone());
        self.beneath = here.and_then(|(s, r)| on(s, r));
        self.chosen = self.over.unwrap_or(self.chosen);
    }
    // NOTE: Look again soon, in place of the next look that was coming anyway.
    fn soon(&mut self, ms: u64) -> Effect {
        self.turn += 1;
        Effect::In(ms, Again::Ask(self.turn))
    }
    // NOTE: What it swaps with if it were let go now: only what is tiled has a place to give.
    fn partner(&self, window: &str) -> Option<&Win> {
        let s = self.spaces.iter().find(|s| Some(s.id) == self.over && s.windows.iter().any(|w| w.0.address == window))?;
        let find = |a: &str| s.windows.iter().map(|w| &w.0).find(|w| w.address == a && !w.floating && w.fullscreen == 0);
        find(window)?;
        find(self.beneath.as_deref().filter(|b| *b != window)?)
    }
    fn drop_it(&mut self, window: String, by: (f32, f32), size: (f32, f32)) -> Vec<Effect> {
        if let Some(other) = self.partner(&window).map(|w| w.address.clone()) {
            let mut all: Vec<&mut Win> = self.spaces.iter_mut().flat_map(|s| &mut s.windows).map(|w| &mut w.0).filter(|w| w.address == window || w.address == other).collect();
            if let [a, b] = &mut all[..] {
                std::mem::swap(&mut a.area, &mut b.area);
            }
            return vec![Effect::Swap(window, other), self.soon(300)];
        }
        let places = slots(self.spaces.len(), size);
        let at = |id: i32| self.spaces.iter().position(|s| s.id == id);
        let Some((from, to)) = self.space_of(&window).and_then(at).zip(self.over.and_then(at)) else { return vec![] };
        let Some(i) = self.spaces[from].windows.iter().position(|w| w.0.address == window) else { return vec![] };
        let w = &self.spaces[from].windows[i].0;
        if from == to && !w.floating {
            return vec![];
        }
        let (a, b) = (self.spaces[from].area, self.spaces[to].area);
        let (ka, kb) = (places[from].w / a.2.max(1) as f32, places[to].w / b.2.max(1) as f32);
        let across = |was: i32, a0: i32, b0: i32, pa: f32, pb: f32, by: f32, room: i32| {
            let v = ((pa + (was - a0) as f32 * ka + by - pb) / kb).round() as i32;
            b0 + v.clamp(0, room.max(0))
        };
        let x = across(w.area.0, a.0, b.0, places[from].x, places[to].x, by.0, b.2 - w.area.2);
        let y = across(w.area.1, a.1, b.1, places[from].y, places[to].y, by.1, b.3 - w.area.3);

        let mut moved = self.spaces[from].windows.remove(i);
        let mut out = vec![];
        let s = &mut self.spaces[to];
        if from != to {
            out.push(Effect::Send(window.clone(), if s.id > 0 { s.id.to_string() } else if s.name.starts_with("special") { s.name.clone() } else { format!("name:{}", s.name) }));
        }
        if moved.0.floating {
            (moved.0.area.0, moved.0.area.1) = (x, y);
            out.push(Effect::Place(window, x, y));
        }
        s.windows.push(moved);
        out.push(self.soon(300));
        out
    }

    pub fn act(&mut self, d: Do, size: (f32, f32)) -> Vec<Effect> {
        match d {
            Do::Toggle if self.life == Life::Open => return self.act(Do::Close, size),
            Do::Toggle if self.life == Life::Asked => {}
            Do::Toggle => {
                *self = Self { life: Life::Asked, turn: self.turn + 1, ..Self::default() };
                return vec![Effect::Ask];
            }
            Do::Close if self.life == Life::Open => self.leave(self.spaces.iter().find(|s| s.id == self.centre).map_or(self.chosen, |s| s.id)),
            Do::Close if self.life == Life::Asked => {
                (self.life, self.turn) = (Life::Hidden, self.turn + 1);
                return vec![Effect::Rest, Effect::Wake(std::mem::take(&mut self.awake), false)];
            }
            Do::Close => {}
            // NOTE: One answer that made no sense: what is on the screen stays, and it asks again.
            Do::Failed if self.life == Life::Asked => return self.act(Do::Close, size),
            Do::Failed => return vec![Effect::In(EVERY, Again::Ask(self.turn))],
            Do::Spaces(all, focused) if self.asked() => {
                let first = self.life == Life::Asked;
                if self.drag.is_none() {
                    self.take_in(&all, focused);
                }
                if first {
                    (self.centre, self.chosen) = (focused, focused);
                }
                let next = if first { Effect::In(PATIENCE, Again::Begin(self.turn)) } else { Effect::In(EVERY, Again::Ask(self.turn)) };
                let asleep = self.spaces.iter().filter(|s| s.id != focused).flat_map(|s| &s.windows).map(|w| w.0.address.clone());
                let new: Vec<String> = asleep.filter(|a| !self.awake.contains(a)).collect();
                self.awake.extend(new.iter().cloned());
                let mut out = vec![Effect::Watch(self.wants(size)), next];
                if !new.is_empty() {
                    out.push(Effect::Wake(new, true));
                }
                return out;
            }
            Do::Spaces(..) => {}
            Do::Shot(n, pixels) => {
                let frame = self.shots.get(&n).map_or(0, |s| s.frame + 1);
                self.shots.insert(n, Shot { frame, pixels });
                let here = self.spaces.iter().find(|s| s.id == self.centre);
                if self.life == Life::Asked && here.is_some_and(|s| s.windows.iter().all(|w| self.shots.contains_key(&number(&w.0.address)))) {
                    return self.act(Do::Begin(self.turn), size);
                }
            }
            Do::Begin(n) if n == self.turn && self.life == Life::Asked => {
                self.life = Life::Open;
                return vec![Effect::In(EVERY, Again::Ask(n))];
            }
            Do::Again(n) if n == self.turn && self.life == Life::Open => return vec![Effect::Ask],
            Do::Begin(_) | Do::Again(_) => {}
            Do::Gone => {
                if self.life == Life::Leaving {
                    let was = std::mem::replace(self, Self { turn: self.turn, ..Self::default() });
                    // NOTE: Once more, for a compositor that gives the focus to what is under the pointer.
                    let again = was.landing.map(Effect::Focus);
                    return [Effect::Rest, Effect::Wake(was.awake, false)].into_iter().chain(again).collect();
                }
            }
            _ if self.life != Life::Open => {}

            Do::Query(q) => (self.query, self.pick) = (q, 0),
            Do::Step(x, y) if self.searching() => {
                let n = self.found().len().max(1) as i32;
                self.pick = (self.pick as i32 + x + y).rem_euclid(n) as usize;
            }
            Do::Step(x, y) => {
                let (n, cols) = (self.spaces.len() as i32, columns(self.spaces.len(), size).0 as i32);
                let at = self.spaces.iter().position(|s| s.id == self.chosen).unwrap_or(0) as i32;
                let to = if x != 0 { (at + x).rem_euclid(n.max(1)) } else { at + y * cols };
                // NOTE: Down into a last row that is shorter ends at its last one.
                let last = (n - 1) / cols;
                let to = if y > 0 && to >= n && at / cols < last { n - 1 } else { to };
                if let Some(s) = usize::try_from(to).ok().and_then(|t| self.spaces.get(t)) {
                    self.chosen = s.id;
                }
            }
            Do::Over(id, true) => {
                self.over = Some(id);
                self.chosen = id;
            }
            Do::Over(id, false) => {
                if self.over == Some(id) {
                    self.over = None;
                }
            }
            Do::Go(id) => {
                let Some(s) = self.spaces.iter().find(|s| s.id == id) else { return vec![] };
                if id < 0 {
                    return s.windows.last().map(|w| w.0.address.clone()).map_or(vec![], |a| self.act(Do::Take(a), size));
                }
                self.leave(id);
                return vec![Effect::Workspace(id)];
            }
            Do::Take(address) => {
                let Some(id) = self.space_of(&address) else { return vec![] };
                self.leave(id);
                self.landing = Some(address.clone());
                return vec![Effect::Focus(address)];
            }
            Do::Enter if self.searching() => {
                if let Some(a) = self.picked().map(|w| w.address.clone()) {
                    return self.act(Do::Take(a), size);
                }
            }
            Do::Enter => return self.act(Do::Go(self.chosen), size),
            Do::Nothing => {}
            Do::Quit(address) => return vec![Effect::Quit(address), self.soon(250)],
            Do::Drag(window, by, at, done) => {
                self.hover(&window, at, size);
                self.drag = (!done).then(|| Drag { window: window.clone(), by });
                if done {
                    return self.drop_it(window, by, size);
                }
            }
        }
        vec![]
    }

    pub fn key(&self, k: &Key) -> Option<Do> {
        // NOTE: Super and its shortcuts come here while it is open. A number still goes to that workspace; any
        // other shortcut, like the one that opened it, closes it.
        if matches!(k.sym, Sym::Super_L | Sym::Super_R) {
            return Some(Do::Nothing);
        }
        if k.logo {
            let n = k.sym.key_char().and_then(|c| c.to_digit(10)).map(|n| if n == 0 { 10 } else { n as i32 });
            return Some(match n {
                Some(n) if self.spaces.iter().any(|s| s.id == n) => Do::Go(n),
                Some(_) => Do::Nothing,
                None if k.sym.key_char().is_some() || matches!(k.sym, Sym::Tab | Sym::ISO_Left_Tab) => Do::Close,
                None => Do::Nothing,
            });
        }
        let digit = k.text.as_ref().and_then(|t| t.parse::<i32>().ok()).filter(|d| (1..=9).contains(d) && self.query.is_empty());
        Some(match k.sym {
            Sym::Escape if self.query.is_empty() => Do::Close,
            Sym::Escape => Do::Query(String::new()),
            Sym::Return | Sym::KP_Enter => Do::Enter,
            Sym::Left => Do::Step(-1, 0),
            Sym::Right => Do::Step(1, 0),
            Sym::Up => Do::Step(0, -1),
            Sym::Down => Do::Step(0, 1),
            Sym::ISO_Left_Tab => Do::Step(-1, 0),
            Sym::Tab => Do::Step(if k.shift { -1 } else { 1 }, 0),
            _ => Do::Go(digit.filter(|d| self.spaces.iter().any(|s| s.id == *d))?),
        })
    }
}

fn act(d: Do) -> Act {
    Act::Overview(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (f32, f32) = (1920.0, 1080.0);
    fn win(address: &str, class: &str, workspace: i32) -> Win {
        Win { address: address.into(), class: class.into(), workspace, area: (0, 0, 960, 1080), ..Win::default() }
    }
    fn some() -> Overview {
        let area = (0, 0, 1920, 1080);
        let space = |id: i32, name: &str, windows| Space { id, name: name.into(), area, windows };
        let all = [
            space(1, "1", vec![(win("0xa", "kitty", 1), 2)]),
            space(2, "2", vec![(win("0xb", "zen", 2), 0), (win("0xc", "kitty", 2), 1)]),
            space(4, "4", vec![(win("0xd", "steam", 4), 3)]),
            space(-98, "special:music", vec![(win("0xe", "spotify", -98), 4)]),
        ];
        let mut o = Overview::default();
        assert_eq!(o.act(Do::Toggle, SIZE), [Effect::Ask]);
        let out = o.act(Do::Spaces(all.into(), 2), SIZE);
        assert_eq!(out[2], Effect::Wake(["0xa", "0xd", "0xe"].map(String::from).into(), true), "2 is awake anyway");
        o
    }
    fn open() -> Overview {
        let mut o = some();
        o.act(Do::Begin(o.turn), SIZE);
        assert!(o.open());
        o
    }
    fn picture() -> Arc<Pixels> {
        Arc::new(Pixels { w: 1, h: 1, data: vec![0; 4] })
    }

    #[test]
    fn opens_when_it_can_show_where_you_are() {
        let mut o = some();
        assert_eq!(o.spaces.iter().map(|s| s.id).collect::<Vec<_>>(), [1, 2, 3, 4, -98], "3 is the empty one");
        o.act(Do::Shot(0xb, picture()), SIZE);
        assert!(!o.shown());
        o.act(Do::Shot(0xc, picture()), SIZE);
        assert!(o.open());
    }

    #[test]
    fn cards_stay_on_the_screen() {
        for size in [SIZE, (1080.0, 1920.0), (3440.0, 1440.0), (1280.0, 720.0)] {
            for n in 1..=14 {
                let all = slots(n, size);
                assert_eq!(all.len(), n);
                assert!(all.iter().all(|r| r.x >= 0.0 && r.right() <= size.0 && r.y >= TOP - 1.0 && r.bottom() + LABEL <= size.1), "{n} on {size:?}");
                assert!(all.iter().enumerate().all(|(i, a)| all[i + 1..].iter().all(|b| a.right() <= b.x || b.y >= a.bottom())));
            }
        }
    }

    fn middle(r: Rect) -> (f32, f32) {
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }
    fn drop_at(o: &mut Overview, window: &str, by: (f32, f32), at: (f32, f32)) -> Vec<Effect> {
        o.act(Do::Drag(window.into(), by, at, false), SIZE);
        o.act(Do::Drag(window.into(), by, at, true), SIZE)
    }

    #[test]
    fn moves_a_window_where_it_is_dropped() {
        let mut o = open();
        let slot = slots(5, SIZE);
        assert!(drop_at(&mut o, "0xb", (50.0, 9.0), (2.0, 2.0)).is_empty(), "over nothing");
        assert_eq!(drop_at(&mut o, "0xb", (50.0, 9.0), middle(slot[2]))[0], Effect::Send("0xb".into(), "3".into()));
        assert_eq!(o.space_of("0xb"), Some(3), "without waiting for Hyprland");
        assert_eq!(drop_at(&mut o, "0xa", (50.0, 9.0), middle(slot[4]))[0], Effect::Send("0xa".into(), "special:music".into()));
        assert!(o.open() && !o.busy());
    }

    #[test]
    fn swaps_what_is_tiled_and_places_what_floats() {
        let mut o = open();
        let slot = slots(5, SIZE);
        o.spaces[1].windows[1].0.area.0 = 960;
        let right = (slot[1].x + slot[1].w * 0.75, slot[1].y + 40.0);
        o.act(Do::Drag("0xb".into(), (90.0, 0.0), right, false), SIZE);
        assert!(o.busy() && o.partner("0xb").is_some_and(|w| w.address == "0xc"), "it makes room already");
        assert_eq!(o.act(Do::Drag("0xb".into(), (90.0, 0.0), right, true), SIZE)[0], Effect::Swap("0xb".into(), "0xc".into()));
        assert_eq!((o.spaces[1].windows[0].0.area.0, o.spaces[1].windows[1].0.area.0), (960, 0));
        let left = (slot[1].x + 9.0, slot[1].y + 40.0);
        assert!(drop_at(&mut o, "0xc", (3.0, 0.0), left).is_empty(), "back where it was");

        let k = slot[1].w / 1920.0;
        o.spaces[1].windows[0].0.floating = true;
        o.spaces[1].windows[0].0.area = (100, 50, 400, 300);
        assert_eq!(drop_at(&mut o, "0xb", (200.0 * k, 100.0 * k), left)[0], Effect::Place("0xb".into(), 300, 150));
        let out = drop_at(&mut o, "0xb", (slot[0].x - slot[1].x, 0.0), middle(slot[0]));
        assert_eq!(out[..2], [Effect::Send("0xb".into(), "1".into()), Effect::Place("0xb".into(), 300, 150)]);
    }

    #[test]
    fn super_does_not_type() {
        let o = open();
        let key = |sym, text: &str| Key { sym, text: Some(text.into()), ctrl: false, shift: false, alt: false, logo: true };
        assert!(matches!(o.key(&key(Sym::y, "y")), Some(Do::Close)));
        assert!(matches!(o.key(&key(Sym::_4, "4")), Some(Do::Go(4))));
        assert!(matches!(o.key(&key(Sym::_7, "7")), Some(Do::Nothing)));
        assert!(matches!(o.key(&key(Sym::XF86_AudioRaiseVolume, "")), Some(Do::Nothing)));
    }

    #[test]
    fn finds_by_typing_the_last_used_first() {
        let mut o = open();
        o.act(Do::Query("KIT".into()), SIZE);
        assert_eq!(o.picked().unwrap().address, "0xc");
        o.act(Do::Step(1, 0), SIZE);
        assert_eq!(o.act(Do::Enter, SIZE), [Effect::Focus("0xa".into())]);
        assert_eq!((o.life, o.centre), (Life::Leaving, 1));
        assert!(o.act(Do::Enter, SIZE).is_empty(), "once is enough");
        let [Effect::Rest, Effect::Wake(all, false), Effect::Focus(_)] = &o.act(Do::Gone, SIZE)[..] else { panic!() };
        assert_eq!(all.len(), 3);
        assert!(!o.shown());
    }

    #[test]
    fn walks_with_the_arrows() {
        let mut o = open();
        let cols = columns(5, SIZE).0;
        assert_eq!(cols, 3);
        o.act(Do::Step(0, 1), SIZE);
        assert_eq!(o.chosen, -98);
        o.act(Do::Step(1, 0), SIZE);
        assert_eq!(o.chosen, 1);
        o.act(Do::Step(0, -1), SIZE);
        assert_eq!(o.chosen, 1);
        assert_eq!(o.act(Do::Go(-98), SIZE), [Effect::Focus("0xe".into())]);
        let mut o = open();
        assert_eq!(o.act(Do::Go(4), SIZE), [Effect::Workspace(4)]);
    }
}
