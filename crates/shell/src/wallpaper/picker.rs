//! The wallpaper picker: slices on a wheel that never ends, straight or slanted, or a grid. Typing looks for a name.
//! The slice view is adapted from skwd-launch by liixini (MIT): https://github.com/liixini/skwd

use super::{Do as WallDo, colours};
use crate::act::Act;
use crate::app::Look;
use crate::services::walls::Wall;
use crate::theme::{BODY, SMALL};
use jiff::Zoned;
use najm_core::config::Config;
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{El, Ui, cut, draw, icon, image, row, stack, text};
use najm_ui::images::{Fit, Source};
use najm_ui::input::{Key, Sym};
use najm_ui::paint::{Color, Rect};
use najm_ui::text::{BOLD, DEMI, Type};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub enum Do {
    Open,
    Toggle,
    /// It has been there for a moment: come in
    Shown,
    /// Leave, and then be gone
    Cancel,
    Gone,
    Move(i32),
    /// Rows in the grid, single steps on the wheel
    Rows(i32),
    Pages(i32),
    First,
    Last,
    /// The pointer moved on this one, at this place
    Over(usize),
    Click(usize),
    Wheel(f32),
    Apply,
    Shuffle,
    Kind,
    Layout,
    Type(String),
    Back,
    Clear,
    /// The slices have stopped
    Still(u32),
    LookSoon(u32),
    /// How big the screen is and what is where on it, as the view found it
    Sized(f32, f32),
}
pub enum Out {
    Gone,
    Chosen(String, (f32, f32)),
    Layout(&'static str),
    In(u64, Do),
    LookAt(String, Vec<String>),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Kind {
    #[default]
    All,
    Pictures,
    Videos,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Layout {
    Slices,
    Skewed,
    Grid,
}
impl Layout {
    fn of(s: &Config) -> Self {
        match s.wallpaper.picker_layout.as_str() {
            "skewed" => Self::Skewed,
            "grid" => Self::Grid,
            _ => Self::Slices,
        }
    }
}

#[derive(Default)]
pub struct Picker {
    all: Arc<[Wall]>,
    items: Vec<Wall>,
    kind: Kind,
    search: String,
    index: usize,
    /// Where the wheel turns to. It goes on past the end, so it always takes the short way.
    target: i32,
    /// A new one means: be there at once
    jump: u32,
    moving: bool,
    moves: u32,
    placed: bool,
    shown: bool,
    leaving: bool,
    accent: Option<Color>,
    looks: u32,
    screen: (f32, f32),
    /// The first row of the grid that is seen
    first: usize,
}

const GAP: f32 = 10.0;
const TILE_GAP: f32 = 8.0;
const TURN_MS: f32 = 420.0;

/// How the wheel is measured on a screen
#[derive(Clone, Copy)]
struct Wheel {
    h: f32,
    /// The one in the middle, and the others
    wide: f32,
    slim: f32,
    skew: f32,
    middle: f32,
    /// Where between two it is, 0 to 1
    part: f32,
}
impl Wheel {
    fn new((w, h): (f32, f32), layout: Layout, pos: f32) -> Self {
        let high = (h * 0.42).min(470.0);
        let skew = if layout == Layout::Skewed { (high * 0.09).round() } else { 0.0 };
        Self { h: high, wide: (high * 16.0 / 9.0).round(), slim: (high * 0.26).round(), skew, middle: w / 2.0, part: pos - pos.floor() }
    }
    fn width(&self, dist: f32) -> f32 {
        self.slim + (self.wide - self.slim) * (1.0 - dist.abs()).max(0.0)
    }
    /// The middle of the one this far from the chosen one
    fn centre(&self, dist: f32) -> f32 {
        let (f, s) = (self.part, self.slim);
        let (w0, w1) = (self.width(-f), self.width(1.0 - f));
        let c0 = self.middle - f * ((w0 + w1) / 2.0 + GAP);
        let c1 = c0 + (w0 + w1) / 2.0 + GAP;
        match (dist + f).round() {
            0.0 => c0,
            1.0 => c1,
            j if j >= 2.0 => c1 + (w1 + s) / 2.0 + GAP + (j - 2.0) * (s + GAP),
            j => c0 - (w0 + s) / 2.0 - GAP + (j + 1.0) * (s + GAP),
        }
    }
    fn reach(&self) -> f32 {
        ((self.middle - self.wide / 2.0) / (self.slim + GAP)).ceil() + 2.0
    }
}
/// How the grid is measured
#[derive(Clone, Copy)]
struct Board {
    columns: usize,
    tile: (f32, f32),
    rows: usize,
}
impl Board {
    fn new((w, h): (f32, f32), n: usize) -> Self {
        let columns = match n {
            0..=4 => n.max(1),
            5..=9 => 3,
            _ => 4,
        };
        let k = columns as f32;
        let tile_w = ((w * 0.68 - TILE_GAP * (k - 1.0)) / k).min(340.0);
        let tile = (tile_w, tile_w * 9.0 / 16.0);
        let fit = ((h * 0.74 + TILE_GAP) / (tile.1 + TILE_GAP)).floor() as usize;
        Self { columns, tile, rows: n.div_ceil(columns).min(fit).max(1) }
    }
    fn size(&self) -> (f32, f32) {
        let (c, r) = (self.columns as f32, self.rows as f32);
        (c * self.tile.0 + (c - 1.0) * TILE_GAP, r * self.tile.1 + (r - 1.0) * TILE_GAP)
    }
}

/// How far from `pos` on a ring of `n`, the short way
fn around(i: f32, pos: f32, n: usize) -> f32 {
    let n = n.max(1) as f32;
    let d = (i - pos).rem_euclid(n);
    if d > n / 2.0 { d - n } else { d }
}

impl Picker {
    /// The list is new, or what is looked for in it
    pub fn listed(&mut self, all: &Arc<[Wall]>, s: &Config, now: &Zoned) -> Vec<WallEffect> {
        self.all = all.clone();
        let q = self.search.trim().to_lowercase();
        let fits = |w: &&Wall| match self.kind {
            Kind::All => true,
            Kind::Pictures => !w.video,
            Kind::Videos => w.video,
        } && w.name.to_lowercase().contains(&q);
        self.items = self.all.iter().filter(fits).cloned().collect();
        if self.items.is_empty() {
            return vec![];
        }
        let used = self.items.iter().position(|w| w.path == s.wallpaper.path);
        let plain = q.is_empty() && self.kind == Kind::All;
        self.index = used.filter(|_| !self.placed || plain).unwrap_or(self.index.min(self.items.len() - 1));
        self.placed = true;
        self.target = self.index as i32;
        self.jump += 1;
        self.reveal();
        self.look(s, now).into_iter().map(WallEffect::from).collect()
    }
    pub fn accent(&mut self, path: &str, c: Color) {
        if self.items.get(self.index).is_some_and(|w| w.path == path) {
            self.accent = Some(c);
        }
    }
    /// The colour this one would give, once the wheel stands still
    fn look(&mut self, _: &Config, _: &Zoned) -> Vec<Out> {
        self.looks += 1;
        vec![Out::In(160, Do::LookSoon(self.looks))]
    }

    fn go(&mut self, target: i32, s: &Config, now: &Zoned) -> Vec<Out> {
        let n = self.items.len() as i32;
        if n == 0 {
            return vec![];
        }
        self.target = target;
        self.index = target.rem_euclid(n) as usize;
        (self.moving, self.moves) = (true, self.moves + 1);
        let mut out = self.look(s, now);
        out.push(Out::In(TURN_MS as u64, Do::Still(self.moves)));
        out
    }
    fn select(&mut self, i: usize, s: &Config, now: &Zoned) -> Vec<Out> {
        if Layout::of(s) == Layout::Grid {
            (self.index, self.target) = (i, i as i32);
            self.reveal();
            return self.look(s, now);
        }
        let by = around(i as f32, self.index as f32, self.items.len()) as i32;
        self.go(self.target + by, s, now)
    }
    fn step(&mut self, by: i32, s: &Config, now: &Zoned) -> Vec<Out> {
        if self.items.is_empty() {
            return vec![];
        }
        if Layout::of(s) == Layout::Grid {
            let to = (self.index as i32 + by).clamp(0, self.items.len() as i32 - 1);
            return self.select(to as usize, s, now);
        }
        self.go(self.target + by, s, now)
    }

    pub fn act(&mut self, d: Do, s: &Config, now: &Zoned, dice: usize) -> Vec<Out> {
        let (grid, n) = (Layout::of(s) == Layout::Grid, self.items.len());
        let board = Board::new(self.screen, n);
        if self.leaving && !matches!(d, Do::Gone) {
            return vec![];
        }
        match d {
            Do::Open => {}
            Do::Shown => self.shown = true,
            Do::Toggle | Do::Cancel => return self.leave(),
            Do::Gone => return vec![Out::Gone],
            Do::Move(by) => return self.step(by, s, now),
            Do::Rows(by) => return self.step(if grid { by * board.columns as i32 } else { by }, s, now),
            Do::Pages(by) => return self.step(by * (board.columns * board.rows) as i32, s, now),
            Do::First if n > 0 => return self.select(0, s, now),
            Do::Last if n > 0 => return self.select(n - 1, s, now),
            Do::First | Do::Last => {}
            Do::Over(i) => {
                if !grid && !self.moving && i != self.index {
                    return self.select(i, s, now);
                }
            }
            Do::Click(i) if i == self.index => return self.act(Do::Apply, s, now, dice),
            Do::Click(i) => return self.select(i, s, now),
            Do::Wheel(steps) => {
                let up = steps > 0.0;
                if grid {
                    self.scroll(board, if up { self.first.saturating_sub(1) } else { self.first + 1 });
                } else {
                    return self.step(if up { -1 } else { 1 }, s, now);
                }
            }
            Do::Apply => {
                let Some(w) = self.items.get(self.index) else { return vec![] };
                let mut out = vec![Out::Chosen(w.path.clone(), self.origin(grid, board))];
                out.extend(self.leave());
                return out;
            }
            Do::Shuffle if n > 1 => return self.select(if dice % n == self.index { (dice + 1) % n } else { dice % n }, s, now),
            Do::Shuffle => {}
            Do::Kind => {
                self.kind = match self.kind {
                    Kind::All => Kind::Pictures,
                    Kind::Pictures => Kind::Videos,
                    Kind::Videos => Kind::All,
                };
                return self.again(s, now);
            }
            Do::Layout => {
                self.jump += 1;
                self.target = self.index as i32;
                return vec![Out::Layout(match Layout::of(s) {
                    Layout::Slices => "skewed",
                    Layout::Skewed => "grid",
                    Layout::Grid => "slices",
                })];
            }
            Do::Type(t) => {
                self.search.push_str(&t);
                return self.again(s, now);
            }
            Do::Back => {
                self.search.pop();
                return self.again(s, now);
            }
            Do::Clear => {
                self.search.clear();
                return self.again(s, now);
            }
            Do::Still(n) => self.moving &= n != self.moves,
            Do::LookSoon(n) => {
                if let Some(w) = self.items.get(self.index).filter(|_| n == self.looks) {
                    let picture = w.thumb.as_ref().map_or_else(|| w.path.clone(), |t| t.to_string_lossy().into_owned());
                    let args = colours::look_command(&s.colors, &picture, &colours::mode(&s.colors, now.time()));
                    return vec![Out::LookAt(w.path.clone(), args)];
                }
            }
            Do::Sized(w, h) => {
                self.screen = (w, h);
                self.reveal();
            }
        }
        vec![]
    }
    fn again(&mut self, s: &Config, now: &Zoned) -> Vec<Out> {
        let all = self.all.clone();
        // only its timers can come out of this
        self.listed(&all, s, now).into_iter().filter_map(|e| if let WallEffect::In(ms, WallDo::Picker(d)) = e { Some(Out::In(ms, d)) } else { None }).collect()
    }
    fn leave(&mut self) -> Vec<Out> {
        (self.leaving, self.shown) = (true, false);
        vec![Out::In(380, Do::Gone)]
    }
    /// Where on the screen the chosen one is: the new wallpaper opens from there
    fn origin(&self, grid: bool, b: Board) -> (f32, f32) {
        let (w, h) = self.screen;
        if !grid || w <= 0.0 {
            return (0.5, 0.56);
        }
        let row = (self.index / b.columns).saturating_sub(self.first);
        let (bw, bh) = b.size();
        let x = (w - bw) / 2.0 + (self.index % b.columns) as f32 * (b.tile.0 + TILE_GAP) + b.tile.0 / 2.0;
        let y = (h - bh) / 2.0 + 14.0 + row as f32 * (b.tile.1 + TILE_GAP) + b.tile.1 / 2.0;
        (x / w, y / h)
    }
    fn scroll(&mut self, b: Board, to: usize) {
        self.first = to.min(self.items.len().div_ceil(b.columns).saturating_sub(b.rows));
    }
    /// Scroll the grid just so far that the chosen one is seen
    fn reveal(&mut self) {
        let b = Board::new(self.screen, self.items.len());
        let row = self.index / b.columns;
        self.scroll(b, self.first.clamp((row + 1).saturating_sub(b.rows), row));
    }

    pub fn key(&self, k: &Key) -> Option<Do> {
        Some(match k.sym {
            Sym::Escape if !self.search.is_empty() => Do::Clear,
            Sym::Escape => Do::Cancel,
            Sym::l if k.ctrl => Do::Layout,
            Sym::r if k.ctrl => Do::Shuffle,
            Sym::Left => Do::Move(-1),
            Sym::Right => Do::Move(1),
            Sym::Up => Do::Rows(-1),
            Sym::Down => Do::Rows(1),
            Sym::Home => Do::First,
            Sym::End => Do::Last,
            Sym::Page_Up => Do::Pages(-1),
            Sym::Page_Down => Do::Pages(1),
            Sym::Tab | Sym::ISO_Left_Tab => Do::Kind,
            Sym::Return | Sym::KP_Enter => Do::Apply,
            Sym::BackSpace => Do::Back,
            _ => Do::Type(k.text.clone().filter(|t| !k.ctrl && !k.alt && !t.trim().is_empty() && !t.chars().any(char::is_control))?),
        })
    }
}
type WallEffect = super::Effect;
impl From<Out> for WallEffect {
    fn from(o: Out) -> Self {
        match o {
            Out::In(ms, d) => Self::In(ms, WallDo::Picker(d)),
            Out::LookAt(path, args) => Self::LookAt(path, args),
            Out::Chosen(path, origin) => Self::In(0, WallDo::Set(path, origin)),
            Out::Gone => Self::In(0, WallDo::Picker(Do::Gone)),
            Out::Layout(_) => Self::In(0, WallDo::Picker(Do::Layout)),
        }
    }
}

fn act(d: Do) -> Act {
    Act::Wall(WallDo::Picker(d))
}
fn white(a: f32) -> Color {
    Color([1.0, 1.0, 1.0, a])
}
fn black(a: f32) -> Color {
    Color([0.0, 0.0, 0.0, a])
}
/// Qt's `lighter`: more light, and once there is no more, less colour
fn lighter(c: Color, k: f32) -> Color {
    let [r, g, b, a] = c.0;
    let v = r.max(g).max(b);
    if v <= 0.0 {
        return c;
    }
    let (to, over) = ((v * k).min(1.0), (v * k - 1.0).max(0.0));
    Color([r, g, b, 0.0].map(|x| {
        let x = x / v;
        (x + (1.0 - x) * over.min(1.0)) * to
    }))
    .alpha(a)
}

// ── What it looks like ──────────────────────────────────────────────────

pub fn view(look: &Look, ui: &mut Ui<Act>, p: &Picker) -> El<Act> {
    let id = Id::new("picker");
    if p.screen != ui.size {
        ui.emit(act(Do::Sized(ui.size.0, ui.size.1)));
    }
    let ms = |v: f32, c| Tween::new(v, c);
    let accent = ui.tint(id.with("accent"), p.accent.unwrap_or(look.c.primary), 500.0 * look.m.pace);
    let dim = ui.glide_in(id.with("dim"), 0.0, if p.shown { 0.18 } else { 0.0 }, ms(300.0, Curve::Linear));
    let seen = ui.glide_in(id.with("seen"), 0.0, if p.shown { 1.0 } else { 0.0 }, ms(260.0, Curve::Linear));
    let all = stack().fill_w().fill_h().click(act(Do::Cancel)).kid(stack().fill_w().fill_h().bg(black(dim)));
    if p.items.is_empty() {
        let words = if look.s.walls.listing {
            "Looking through your folders…".into()
        } else if !p.search.is_empty() {
            format!("Nothing called “{}”", p.search)
        } else {
            "No wallpapers here yet".into()
        };
        return all.kid(outlined(&words, Type { size: 16.0, ..BODY }, white(1.0), black(0.4)).float((0.5, 0.5), (0.0, 0.0)));
    }
    match Layout::of(&look.s.settings) {
        Layout::Grid => all.kids(grid(look, ui, id.with("grid"), p, accent, seen)),
        layout => all.scroll(|steps| act(Do::Wheel(steps))).kids(wheel(look, ui, id.with("wheel"), p, layout, accent, seen)),
    }
}

/// Letters with a thin dark rim, to be read on any picture
fn outlined(s: &str, t: Type, ink: Color, rim: Color) -> El<Act> {
    let around = [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)];
    stack().kids(around.map(|(x, y)| text(s, t, rim).shift(x, y))).kid(text(s, t, ink))
}
/// What is looked for, and how many there are
fn filter(p: &Picker, count: bool) -> Option<El<Act>> {
    if p.search.is_empty() && p.kind == Kind::All {
        return None;
    }
    let kind = match p.kind {
        Kind::All => "",
        Kind::Pictures => "Pictures",
        Kind::Videos => "Live",
    };
    let mut words = [kind, p.search.as_str()].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" · ");
    if count {
        words = format!("{words}  ·  {}", p.items.len());
    }
    let name = if !p.search.is_empty() { "search" } else if p.kind == Kind::Videos { "movie" } else { "image" };
    let pill = row().h(28.0).pad_xy(10.0, 0.0).gap(6.0).middle().round(14.0).bg(black(if count { 0.6 } else { 0.55 }));
    Some(pill.kid(icon(name, 15.0, 0.0, white(1.0))).kid(text(words, Type { weight: DEMI, ..BODY }, white(1.0))))
}
fn tag(words: &str, r: f32, rim: f32) -> El<Act> {
    let ty = Type { size: 9.0, weight: BOLD, spacing: 1.0, ..BODY };
    row().h(16.0).pad_xy(5.0, 0.0).middle().round(r).bg(black(0.55)).edge(1.0, white(rim)).kid(text(words, ty, white(1.0)))
}

/// A box whose sides may lean, with round corners. Clockwise from the top left.
fn slice(r: Rect, skew: f32, radius: f32) -> Vec<(f32, f32)> {
    let (tl, tr, br) = (skew, r.w, r.w - skew);
    let long = skew.hypot(r.h).max(0.001);
    let round = radius.min((tr - tl) / 2.0 - 1.0).min(long / 2.0 - 1.0).max(0.0);
    let (ux, uy) = (-round * skew / long, round * r.h / long);
    // each corner: where the curve starts, the corner itself, where it ends
    let corners = [
        ((tl + ux, uy), (tl, 0.0), (tl + round, 0.0)),
        ((tr - round, 0.0), (tr, 0.0), (tr + ux, uy)),
        ((br - ux, r.h - uy), (br, r.h), (br - round, r.h)),
        ((round, r.h), (0.0, r.h), (-ux, r.h - uy)),
    ];
    let mut out = Vec::with_capacity(36);
    for (a, c, b) in corners {
        out.extend((0..=8).map(|i| {
            let t = i as f32 / 8.0;
            let (p, q, s) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
            (r.x + a.0 * p + c.0 * q + b.0 * s, r.y + a.1 * p + c.1 * q + b.1 * s)
        }));
    }
    out
}

fn wheel(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Picker, layout: Layout, accent: Color, seen: f32) -> Vec<El<Act>> {
    let (n, (sw, sh)) = (p.items.len(), ui.size);
    let pos = ui.glide(id.with(("pos", p.jump)), p.target as f32, Tween::new(TURN_MS, Curve::OutQuint));
    let m = Wheel::new((sw, sh), layout, pos);
    let drop = ui.glide_in(id.with("drop"), 60.0, if p.shown { 0.0 } else { 60.0 }, Tween::new(420.0, Curve::OutCubic));
    let top = (sh * 0.56 - m.h / 2.0).round() + drop;
    let radius = if layout == Layout::Skewed { 10.0 } else { 18.0 };
    // The edges fade out, but never the middle
    let clear = ((m.wide / 2.0 + 2.0 * (m.slim + GAP)) / m.middle).min(0.6);

    let mut cards: Vec<(f32, El<Act>)> = vec![];
    for (i, w) in p.items.iter().enumerate() {
        let dist = around(i as f32, pos, n);
        if dist.abs() > m.reach() {
            continue;
        }
        let (width, centre) = (m.width(dist), m.centre(dist));
        let off = (centre - m.middle).abs() / m.middle;
        let fade = if off <= clear { 1.0 } else { (1.0 - (off - clear) / (1.0 - clear)).max(0.0) };
        if fade <= 0.005 {
            continue;
        }
        let id = id.with(("card", &w.path));
        let e = card(look, ui, id, w, Card { index: i, on: i == p.index, hot: ui.hot(id), focus: (1.0 - dist.abs()).max(0.0), width, wheel: m, radius, accent });
        let over = if ui.hot(id) { 2.0 } else { 0.0 };
        cards.push((100.0 - (dist.abs() * 4.0).round().min(99.0) + over, e.opacity(fade * seen).float((0.0, 0.0), (centre - width / 2.0, top))));
    }
    // those in the middle lie on the others
    cards.sort_by(|a, b| a.0.total_cmp(&b.0));
    let filter = filter(p, true).map(|f| f.opacity(seen).float((0.5, 0.0), (0.0, top + m.h + 22.0)));
    cards.into_iter().map(|c| c.1).chain(filter).collect()
}

struct Card {
    index: usize,
    on: bool,
    hot: bool,
    /// 1 in the middle, 0 from the next one on
    focus: f32,
    width: f32,
    wheel: Wheel,
    radius: f32,
    accent: Color,
}
fn card(look: &Look, ui: &mut Ui<Act>, id: Id, w: &Wall, k: Card) -> El<Act> {
    let (h, skew, radius, focus) = (k.wheel.h, k.wheel.skew, k.radius, k.focus);
    let mut e = stack().sized(k.width, h).id(id).over(act(Do::Over(k.index))).click(act(Do::Click(k.index)));
    let back = look.c.surface_container_high.fade(0.85);
    e = e.kid(draw(move |p, r| {
        let shade = Rect::new(r.x + 2.0 + 2.0 * focus, r.y + 5.0 + 5.0 * focus, r.w, r.h);
        p.filled(&slice(shade, skew, radius), black(0.3 + 0.2 * focus));
        p.filled(&slice(r, skew, radius), back);
    }).fill_w().fill_h());

    // The picture is always as big as in the middle; a slim card shows its middle part
    let (wide, width) = (k.wheel.wide, k.width);
    let picture = |file: PathBuf, size: (u32, u32)| {
        let line = move |r: Rect| slice(Rect::new(r.x + (r.w - width) / 2.0, r.y, width, r.h), skew, radius);
        cut(Source::File(file), size, line).sized(wide, h).float((0.5, 0.0), (0.0, 0.0))
    };
    e = e.kids(w.thumb.clone().map(|t| picture(t, (480, 270))));
    if k.on && !w.video {
        let size = ((wide * 1.25).ceil() as u32, (h * 1.25).ceil() as u32);
        e = e.kid(picture(w.path.clone().into(), size));
    }

    let dark = if k.hot && !k.on { 0.15 } else { 0.4 * (1.0 - focus) };
    let (rim, thick) = if k.on { (white(0.85), 3.0) } else if k.hot { (k.accent.fade(0.5), 1.0) } else { (black(0.6), 1.0) };
    e = e.kid(draw(move |p, r| {
        let mut line = slice(r, skew, radius);
        p.filled(&line, black(dark));
        line.push(line[0]);
        p.stroke(&line, thick, rim);
    }).fill_w().fill_h());

    e = e.kid(tag(if w.video { "VID" } else { "PIC" }, 4.0, 0.3).float((1.0, 1.0), (-10.0 - skew * 0.1, -10.0)));
    if w.path == look.s.settings.wallpaper.path {
        e = e.kid(stack().sized(10.0, 10.0).round(5.0).bg(k.accent).edge(1.0, black(0.4)).float((1.0, 0.0), (-12.0, 12.0)));
    }
    if k.on || k.hot {
        let ty = Type { size: 11.0, weight: BOLD, spacing: 0.5, ..BODY };
        let name = w.name.to_uppercase();
        let long = ui.text_width(&name, &ty).min((k.width - 48.0).max(0.0));
        let label = text(name, ty, lighter(k.accent, 1.35)).w(long);
        let pill = row().h(24.0).pad_xy(12.0, 0.0).middle().round(12.0).bg(black(0.75)).edge(1.0, k.accent.fade(0.45)).kid(label);
        e = e.kid(pill.float((0.5, 1.0), (0.0, -16.0)));
    }
    e
}

fn grid(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Picker, accent: Color, seen: f32) -> Vec<El<Act>> {
    let b = Board::new(ui.size, p.items.len());
    let ((bw, bh), (tw, th)) = (b.size(), b.tile);
    let grown = ui.glide_in(id.with("grown"), 0.96, if p.shown { 1.0 } else { 0.96 }, Tween::new(380.0, Curve::OutCubic));
    let y = ui.glide(id.with("scroll"), p.first as f32 * (th + TILE_GAP), Tween::new(340.0, Curve::OutCubic));

    // A little room around, for the frame of the chosen one
    const ROOM: f32 = 6.0;
    let mut board = stack().sized(bw + ROOM * 2.0, bh + ROOM * 2.0).clip().solid().scroll(|steps| act(Do::Wheel(steps)));
    let mut last = None;
    for (i, w) in p.items.iter().enumerate() {
        let (col, line) = (i % b.columns, i / b.columns);
        let (x, top) = (col as f32 * (tw + TILE_GAP), line as f32 * (th + TILE_GAP) - y);
        if top + th < -300.0 || top > bh + 300.0 {
            continue;
        }
        let id = id.with(("tile", &w.path));
        let wait = (col + line.saturating_sub(p.first)).min(14) as f32 * 38.0;
        let enter = ui.glide_in(id.with("enter"), 0.0, 1.0, Tween::new(380.0, Curve::OutCubic).after(wait));
        let on = i == p.index;
        let dark = ui.glide(id.with("dark"), if on { 0.0 } else if ui.hot(id) { 0.05 } else { 0.22 }, Tween::new(180.0, Curve::Linear));
        let ring = ui.glide(id.with("ring"), if on { 1.0 } else { 0.0 }, Tween::new(140.0, Curve::Linear));
        let mut tile = stack().sized(tw, th).bg(black(0.4)).id(id).click(act(Do::Click(i)));
        if let Some(t) = &w.thumb {
            tile = tile.kid(image(Source::File(t.clone()), Fit::Cover).fill_w().fill_h());
        }
        tile = tile.kid(stack().fill_w().fill_h().bg(black(dark)));
        if w.video {
            tile = tile.kid(tag("VID", 0.0, 0.35).float((0.0, 1.0), (6.0, -6.0)));
        }
        if w.path == look.s.settings.wallpaper.path {
            tile = tile.kid(stack().sized(8.0, 8.0).round(4.0).bg(accent).edge(1.0, black(0.4)).float((1.0, 0.0), (-7.0, 7.0)));
        }
        tile = tile.kid(stack().sized(tw + 6.0, th + 6.0).edge(2.0, white(1.0)).opacity(ring).float((0.5, 0.5), (0.0, 0.0)));
        let tile = tile.opacity(enter).shift(0.0, (1.0 - enter) * 26.0).float((0.0, 0.0), (ROOM + x, ROOM + top));
        // its frame lies on its neighbours
        if on { last = Some(tile) } else { board = board.kid(tile) }
    }
    let board = board.kids(last).opacity(seen).scale(grown).float((0.5, 0.5), (0.0, 14.0));

    let name = p.items.get(p.index).map_or("", |w| w.name.as_str());
    let count = format!("{} / {}", p.index + 1, p.items.len());
    let under = row().gap(10.0).middle().opacity(seen).kids(filter(p, false));
    let under = under.kid(outlined(name, Type { weight: DEMI, ..BODY }, white(1.0), black(0.35)));
    let under = under.kid(outlined(&count, Type { tabular: true, ..SMALL }, white(0.75), black(0.35)));
    vec![board, under.float((0.5, 0.0), (0.0, (ui.size.1 + bh) / 2.0 + 14.0 + 20.0))]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(n: usize) -> (Picker, Config, Zoned) {
        let all: Vec<_> = (0..n).map(|i| Wall { path: format!("/{i}.png"), name: format!("Wall {i}"), video: i % 2 == 1, thumb: None }).collect();
        let (mut p, mut s, now) = (Picker::default(), Config::default(), Zoned::now());
        s.wallpaper.path = "/3.png".into();
        p.listed(&all.into(), &s, &now);
        p.act(Do::Sized(1920.0, 1080.0), &s, &now, 0);
        (p, s, now)
    }

    #[test]
    fn the_wheel_never_ends() {
        let (mut p, s, now) = with(10);
        assert_eq!(p.index, 3, "it starts at the one in use");
        p.act(Do::Move(-4), &s, &now, 0);
        assert_eq!((p.index, p.target), (9, -1));
        p.act(Do::Click(1), &s, &now, 0);
        assert_eq!((p.index, p.target), (1, 1), "the short way");
        assert_eq!((around(9.0, 0.0, 10), around(1.0, 9.5, 10)), (-1.0, 1.5));
    }

    #[test]
    fn slices_never_lie_on_each_other() {
        for step in 0..20 {
            let m = Wheel::new((1920.0, 1080.0), Layout::Slices, 5.0 + step as f32 / 20.0);
            let edge = |i: i32| {
                let d = i as f32 - m.part;
                (m.centre(d) - m.width(d) / 2.0, m.centre(d) + m.width(d) / 2.0)
            };
            for i in -4..5 {
                let gap = edge(i + 1).0 - edge(i).1;
                assert!((gap - GAP).abs() < 0.01, "{i} at {step}: {gap}");
            }
        }
    }

    #[test]
    fn looking_for_names_and_kinds() {
        let (mut p, s, now) = with(20);
        for c in ["w", "a", "1"] {
            p.act(Do::Type(c.into()), &s, &now, 0);
        }
        assert!(p.items.is_empty());
        p.act(Do::Clear, &s, &now, 0);
        p.act(Do::Kind, &s, &now, 0);
        p.act(Do::Kind, &s, &now, 0);
        assert!(p.items.len() == 10 && p.items.iter().all(|w| w.video));
        p.act(Do::Type("9".into()), &s, &now, 0);
        assert_eq!(p.items.iter().map(|w| w.name.as_str()).collect::<Vec<_>>(), ["Wall 9", "Wall 19"]);
        p.act(Do::Back, &s, &now, 0);
        assert_eq!(p.items.len(), 10);
    }

    #[test]
    fn choosing_leaves_once() {
        let (mut p, s, now) = with(5);
        let out = p.act(Do::Click(3), &s, &now, 0);
        assert!(matches!(&out[..], [Out::Chosen(path, _), Out::In(380, Do::Gone)] if path == "/3.png"));
        assert!(p.act(Do::Apply, &s, &now, 0).is_empty());
        assert!(matches!(p.act(Do::Gone, &s, &now, 0)[..], [Out::Gone]));
    }

    #[test]
    fn colours_get_lighter_like_in_qt() {
        assert_eq!(lighter(Color::hex("#404040").unwrap(), 1.35).0.map(|v| (v * 255.0).round()), [86.0, 86.0, 86.0, 255.0]);
        assert_eq!(lighter(Color::WHITE, 1.35), Color::WHITE);
    }
}
