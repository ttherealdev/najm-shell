//! The tree a frame is made of. Elements say what they are and how big they want to be; [`Stage::render`] measures them,
//! puts them in place, paints them and notes what can be hovered and clicked. `A` is what the app can be asked to do:
//! a click doesn't run code here, it hands back an `A`.

use crate::anim::{Curve, Id, Jelly, Motion, Tween};
use crate::effect::{Drawn, Effect};
use crate::gl::Renderer;
use crate::images::{Fit, Images, Source};
use crate::input::{Done, Key, Line};
use crate::liquid::Liquid;
use crate::paint::{Affine, Clip, Color, Painter, Radii, Rect, Scene, Texture};
use crate::shapes::{Kind as Shape, Shapes};
use crate::text::{Fonts, Shaped, Type};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Len {
    /// As big as what is inside
    #[default]
    Auto,
    Px(f32),
    /// A share of what is left
    Fill,
}

/// Where children go across the direction they are laid out in
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Side {
    #[default]
    Start,
    Center,
    End,
    Stretch,
}

type Draw = Rc<dyn Fn(&mut Painter, Rect)>;

enum What {
    Row,
    Col,
    /// Everything on top of each other
    Stack,
    /// A row that continues on the next line
    Flow,
    Text(String, Type, Color, Option<Rc<Shaped>>),
    Icon(&'static str, f32, f32, Color),
    /// An SVG path, the size of its canvas, its size and colour
    Vector(&'static str, f32, f32, Color),
    /// A morph, its size and colour, and how far it is
    Shape(Rc<crate::shapes::Morph>, f32, Color, f32),
    Picture(Option<Texture>, [f32; 4]),
    Image(Source, Fit),
    /// A picture inside a closed line, whose points are made from where it is
    Cut(Source, (u32, u32), Rc<dyn Fn(Rect) -> Vec<(f32, f32)>>),
    Effect(Box<Effect>),
    Field(Box<Field>),
    /// Shows a part of its one child, which may be longer (or wider)
    Scroll(Id, Axis),
    Draw(Draw),
    /// Made after layout, from where things with a name ended up
    Liquid(Rc<dyn Fn(&dyn Fn(Id) -> Option<Rect>) -> Liquid>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
}

/// How a text field looks
#[derive(Clone, Debug)]
pub struct FieldLook {
    pub text: Type,
    pub ink: Color,
    pub hint: String,
    pub hint_ink: Color,
    /// The caret and what is selected
    pub accent: Color,
}
struct Field {
    id: Id,
    look: FieldLook,
    line: Line,
    focused: bool,
    /// Where the caret is on its way to its letter
    caret_x: f32,
    caret_alpha: f32,
}

/// Dragged with the button held: how far since it was pressed, and whether it was let go
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pull {
    pub x: f32,
    pub y: f32,
    pub done: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    shift: (f32, f32),
    scale: f32,
    turn: f32,
    m: [f32; 4],
}

/// What can happen to an element, and what the app is asked to do then
pub struct On<A> {
    pub click: Option<A>,
    pub right: Option<A>,
    pub middle: Option<A>,
    /// Steps of the wheel, up is positive
    pub scroll: Option<Rc<dyn Fn(f32) -> A>>,
    /// Held and moved: where the pointer is in the element, 0…1 across and down
    pub drag: Option<Rc<dyn Fn(f32, f32) -> A>>,
    /// Let go after that
    pub drop: Option<Rc<dyn Fn(f32, f32) -> A>>,
    pub pull: Option<Rc<dyn Fn(Pull) -> A>>,
    /// The text of a field changed
    pub edit: Option<Rc<dyn Fn(String) -> A>>,
    pub enter: Option<A>,
    pub leave: Option<A>,
    /// The pointer moved on it
    pub over: Option<A>,
}
impl<A> Default for On<A> {
    fn default() -> Self {
        Self { click: None, right: None, middle: None, scroll: None, drag: None, drop: None, pull: None, edit: None, enter: None, leave: None, over: None }
    }
}

pub struct El<A> {
    what: What,
    kids: Vec<El<A>>,
    size: (Len, Len),
    min: (f32, f32),
    max: (f32, f32),
    pad: [f32; 4],
    gap: f32,
    side: Side,
    /// Where all children together sit along their direction, when there is room to spare
    along: Side,
    /// Not laid out with the others: at this fraction of the parent, moved by this much
    float: Option<((f32, f32), (f32, f32))>,
    fill: Color,
    fill_to: Option<Color>,
    radii: Radii,
    edge: Option<(f32, Color)>,
    shadow: Option<(f32, Color)>,
    opacity: f32,
    pose: Option<Pose>,
    clip: bool,
    solid: bool,
    id: Option<Id>,
    on: On<A>,
    measured: Option<(f32, f32, f32, f32)>,
    /// Its size takes a moment to follow what is inside
    soft: Option<(Id, Tween)>,
    /// When its place changes, it moves there
    settle: Option<(Id, Tween)>,
    /// Only this much of its height, the rest is cut
    fold: f32,
    natural: (f32, f32),
    rect: Rect,
    /// The colour of links in it, or of its scroll bar
    link: Color,
}

/// What laying out needs
struct Lay<'a> {
    fonts: &'a mut Fonts,
    motion: &'a mut Motion,
    places: HashMap<Id, Rect>,
    scrolls: &'a mut HashMap<Id, Scrolled>,
    /// How far everything here is scrolled
    shifted: (f32, f32),
}

pub fn row<A>() -> El<A> {
    El::new(What::Row)
}
pub fn col<A>() -> El<A> {
    El::new(What::Col)
}
pub fn stack<A>() -> El<A> {
    El::new(What::Stack)
}
pub fn flow<A>() -> El<A> {
    El::new(What::Flow)
}
pub fn space<A>(w: f32, h: f32) -> El<A> {
    El::new(What::Stack).w(w).h(h)
}
/// Takes what is left
pub fn filler<A>() -> El<A> {
    El::new(What::Stack).fill_w().fill_h()
}
pub fn text<A>(s: impl Into<String>, t: Type, color: Color) -> El<A> {
    El::new(What::Text(s.into(), t, color, None))
}
pub fn icon<A>(name: &'static str, size: f32, fill: f32, color: Color) -> El<A> {
    El::new(What::Icon(name, size, fill, color))
}
pub fn vector<A>(path: &'static str, canvas: f32, size: f32, color: Color) -> El<A> {
    El::new(What::Vector(path, canvas, size, color))
}
pub fn picture<A>(t: Option<Texture>, uv: [f32; 4]) -> El<A> {
    El::new(What::Picture(t, uv))
}
/// A picture from a file or from pixels, loaded in the background
pub fn image<A>(s: Source, fit: Fit) -> El<A> {
    El::new(What::Image(s, fit))
}
/// A picture that covers its place, but is only seen inside a closed line of points. `size` is how big it is loaded, in
/// pixels: the place may change every frame, the picture shouldn't.
pub fn cut<A>(s: Source, size: (u32, u32), line: impl Fn(Rect) -> Vec<(f32, f32)> + 'static) -> El<A> {
    El::new(What::Cut(s, size, Rc::new(line)))
}
pub fn effect<A>(e: Effect) -> El<A> {
    El::new(What::Effect(Box::new(e)))
}
/// Shows part of `kid` and scrolls through the rest
pub fn scroll<A>(id: Id, axis: Axis, kid: El<A>) -> El<A> {
    El::new(What::Scroll(id, axis)).clip().kid(kid)
}
pub fn draw<A>(f: impl Fn(&mut Painter, Rect) + 'static) -> El<A> {
    El::new(What::Draw(Rc::new(f)))
}
pub fn liquid<A>(f: impl Fn(&dyn Fn(Id) -> Option<Rect>) -> Liquid + 'static) -> El<A> {
    El::new(What::Liquid(Rc::new(f))).fill_w().fill_h()
}

impl<A> El<A> {
    fn new(what: What) -> Self {
        Self {
            what,
            kids: vec![],
            size: (Len::Auto, Len::Auto),
            min: (0.0, 0.0),
            max: (f32::INFINITY, f32::INFINITY),
            pad: [0.0; 4],
            gap: 0.0,
            side: Side::Start,
            along: Side::Start,
            float: None,
            fill: Color::CLEAR,
            fill_to: None,
            radii: [0.0; 4],
            edge: None,
            shadow: None,
            opacity: 1.0,
            pose: None,
            clip: false,
            solid: false,
            id: None,
            on: On::default(),
            measured: None,
            soft: None,
            settle: None,
            fold: 1.0,
            natural: (0.0, 0.0),
            rect: Rect::default(),
            link: Color::CLEAR,
        }
    }
    pub fn kid(mut self, e: El<A>) -> Self {
        self.kids.push(e);
        self
    }
    pub fn kids(mut self, e: impl IntoIterator<Item = El<A>>) -> Self {
        self.kids.extend(e);
        self
    }
    pub fn when(self, yes: bool, f: impl FnOnce(Self) -> Self) -> Self {
        if yes { f(self) } else { self }
    }
    pub fn w(mut self, w: f32) -> Self {
        self.size.0 = Len::Px(w);
        self
    }
    pub fn h(mut self, h: f32) -> Self {
        self.size.1 = Len::Px(h);
        self
    }
    pub fn sized(self, w: f32, h: f32) -> Self {
        self.w(w).h(h)
    }
    pub fn fill_w(mut self) -> Self {
        self.size.0 = Len::Fill;
        self
    }
    pub fn fill_h(mut self) -> Self {
        self.size.1 = Len::Fill;
        self
    }
    pub fn min_w(mut self, v: f32) -> Self {
        self.min.0 = v;
        self
    }
    pub fn min_h(mut self, v: f32) -> Self {
        self.min.1 = v;
        self
    }
    pub fn max_w(mut self, v: f32) -> Self {
        self.max.0 = v;
        self
    }
    pub fn max_h(mut self, v: f32) -> Self {
        self.max.1 = v;
        self
    }
    /// Left, top, right, bottom
    pub fn pad(mut self, p: [f32; 4]) -> Self {
        self.pad = p;
        self
    }
    pub fn pad_all(self, p: f32) -> Self {
        self.pad([p; 4])
    }
    pub fn pad_xy(self, x: f32, y: f32) -> Self {
        self.pad([x, y, x, y])
    }
    pub fn gap(mut self, g: f32) -> Self {
        self.gap = g;
        self
    }
    /// Across the direction of the children
    pub fn side(mut self, s: Side) -> Self {
        self.side = s;
        self
    }
    pub fn middle(self) -> Self {
        self.side(Side::Center)
    }
    pub fn along(mut self, s: Side) -> Self {
        self.along = s;
        self
    }
    /// Children in the very middle
    pub fn centered(mut self) -> Self {
        (self.side, self.along) = (Side::Center, Side::Center);
        self
    }
    /// On top of the parent: `(0.5, 0.5)` is its middle, `(1.0, 0.0)` its top right corner
    pub fn float(mut self, at: (f32, f32), shift: (f32, f32)) -> Self {
        self.float = Some((at, shift));
        self
    }
    pub fn bg(mut self, c: Color) -> Self {
        self.fill = c;
        self
    }
    pub fn bg_to(mut self, right: Color) -> Self {
        self.fill_to = Some(right);
        self
    }
    pub fn round(mut self, r: f32) -> Self {
        self.radii = [r; 4];
        self
    }
    pub fn radii(mut self, r: Radii) -> Self {
        self.radii = r;
        self
    }
    pub fn link_ink(mut self, c: Color) -> Self {
        self.link = c;
        self
    }
    pub fn edge(mut self, w: f32, c: Color) -> Self {
        self.edge = Some((w, c));
        self
    }
    pub fn shadow(mut self, blur: f32, c: Color) -> Self {
        self.shadow = Some((blur, c));
        self
    }
    pub fn opacity(mut self, o: f32) -> Self {
        self.opacity *= o;
        self
    }
    fn posed(mut self, f: impl FnOnce(&mut Pose)) -> Self {
        let mut p = self.pose.unwrap_or(Pose { shift: (0.0, 0.0), scale: 1.0, turn: 0.0, m: [1.0, 0.0, 0.0, 1.0] });
        f(&mut p);
        self.pose = Some(p);
        self
    }
    /// Moved, scaled and turned after layout: neighbours don't notice
    pub fn shift(self, x: f32, y: f32) -> Self {
        self.posed(|p| p.shift = (x, y))
    }
    pub fn scale(self, s: f32) -> Self {
        self.posed(|p| p.scale = s)
    }
    pub fn turn(self, degrees: f32) -> Self {
        self.posed(|p| p.turn = degrees)
    }
    pub fn jelly(self, m: [f32; 4]) -> Self {
        self.posed(|p| p.m = m)
    }
    /// When its size changes, it gets there in this time
    pub fn soft(mut self, id: Id, t: Tween) -> Self {
        self.soft = Some((id, t));
        self
    }
    /// Folded away: 1 is all of it, 0 nothing
    pub fn fold(mut self, k: f32) -> Self {
        self.fold = k.clamp(0.0, 1.0);
        self
    }
    pub fn clip(mut self) -> Self {
        self.clip = true;
        self
    }
    /// What is under it can't be clicked through it
    pub fn solid(mut self) -> Self {
        self.solid = true;
        self
    }
    /// Name it, so it can be asked about: [`Ui::hot`], [`Ui::held`]
    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }
    pub fn click(mut self, a: A) -> Self {
        self.on.click = Some(a);
        self
    }
    pub fn right_click(mut self, a: A) -> Self {
        self.on.right = Some(a);
        self
    }
    pub fn middle_click(mut self, a: A) -> Self {
        self.on.middle = Some(a);
        self
    }
    pub fn scroll(mut self, f: impl Fn(f32) -> A + 'static) -> Self {
        self.on.scroll = Some(Rc::new(f));
        self
    }
    pub fn drag(mut self, f: impl Fn(f32, f32) -> A + 'static) -> Self {
        self.on.drag = Some(Rc::new(f));
        self
    }
    /// Let go after a [`Self::drag`], here
    pub fn dropped(mut self, f: impl Fn(f32, f32) -> A + 'static) -> Self {
        self.on.drop = Some(Rc::new(f));
        self
    }
    /// Dragged around, and let go
    pub fn pull(mut self, f: impl Fn(Pull) -> A + 'static) -> Self {
        self.on.pull = Some(Rc::new(f));
        self
    }
    /// When others come and go around it, it glides to its new place
    pub fn settle(mut self, id: Id, t: Tween) -> Self {
        self.settle = Some((id, t));
        self
    }
    pub fn enter(mut self, a: A) -> Self {
        self.on.enter = Some(a);
        self
    }
    /// Every time the pointer moves on it. Unlike [`Self::enter`], not when it only slid under a pointer that stands still.
    pub fn over(mut self, a: A) -> Self {
        self.on.over = Some(a);
        self
    }
    pub fn leave(mut self, a: A) -> Self {
        self.on.leave = Some(a);
        self
    }

    // ── Layout ──────────────────────────────────────────────────────────

    fn clamp(&self, (w, h): (f32, f32)) -> (f32, f32) {
        (w.clamp(self.min.0, self.max.0.max(self.min.0)), h.clamp(self.min.1, self.max.1.max(self.min.1)))
    }

    /// How big it wants to be when it may be at most this big
    fn measure(&mut self, w: f32, h: f32, lay: &mut Lay) -> (f32, f32) {
        if let Some((mw, mh, rw, rh)) = self.measured
            && (mw, mh) == (w, h)
        {
            return (rw, rh);
        }
        let own = |l: Len, room: f32, max: f32| if let Len::Px(v) = l { v } else { room.min(max) };
        let room = (own(self.size.0, w, self.max.0), own(self.size.1, h, self.max.1));
        let [l, t, r, b] = self.pad;
        let inner = ((room.0 - l - r).max(0.0), (room.1 - t - b).max(0.0));
        let (iw, ih) = self.measure_inside(inner, lay);
        let pick = |l: Len, content: f32| if let Len::Px(v) = l { v } else { content };
        let mut size = self.clamp((pick(self.size.0, iw + l + r), pick(self.size.1, ih + t + b)));
        self.natural = size;
        if let Some((id, tween)) = self.soft {
            let v = lay.motion.to(id.with("size"), [size.0, size.1, 0.0, 0.0], tween);
            size = (v[0], v[1]);
        }
        size.1 *= self.fold;
        self.measured = Some((w, h, size.0, size.1));
        size
    }

    fn measure_inside(&mut self, (w, h): (f32, f32), lay: &mut Lay) -> (f32, f32) {
        match &mut self.what {
            What::Text(s, t, _, shaped) => {
                let free = lay.fonts.shape(s, t, None);
                let fits = free.w <= w + 0.5 && !(t.lines != 1 && s.contains('\n'));
                let done = if fits && !t.centered { free } else { lay.fonts.shape(s, t, Some(w)) };
                // a line that was cut takes all the room it had
                let size = (if t.lines == 1 && !fits && w.is_finite() { w } else { done.w }, done.h);
                *shaped = Some(done);
                size
            }
            What::Icon(_, size, ..) | What::Shape(_, size, ..) | What::Vector(_, _, size, _) => (*size, *size),
            What::Picture(..) | What::Image(..) | What::Cut(..) | What::Effect(_) | What::Draw(_) | What::Liquid(_) => (0.0, 0.0),
            What::Field(f) => (0.0, lay.fonts.shape("", &f.look.text, None).h),
            What::Scroll(_, axis) => {
                let (w, h) = if *axis == Axis::Y { (w, f32::INFINITY) } else { (f32::INFINITY, h) };
                self.kids.iter_mut().map(|k| k.measure(w, h, lay)).fold((0.0, 0.0), |a, s| (a.0.max(s.0), a.1.max(s.1)))
            }
            What::Row | What::Col => self.measure_line((w, h), lay),
            What::Stack => {
                let sizes = self.kids.iter_mut().filter(|k| k.float.is_none()).map(|k| k.measure(w, h, lay));
                sizes.fold((0.0, 0.0), |a, s| (a.0.max(s.0), a.1.max(s.1)))
            }
            What::Flow => {
                let (mut x, mut y, mut line, mut widest) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
                for k in self.kids.iter_mut().filter(|k| k.float.is_none()) {
                    let s = k.measure(w, h, lay);
                    if x > 0.0 && x + s.0 > w + 0.5 {
                        (x, y, line) = (0.0, y + line + self.gap, 0.0);
                    }
                    widest = widest.max(x + s.0);
                    x += s.0 + self.gap;
                    line = line.max(s.1);
                }
                (widest, y + line)
            }
        }
    }

    /// A row or a column: first everyone with a size of their own, then the rest shares what is left
    fn measure_line(&mut self, room: (f32, f32), lay: &mut Lay) -> (f32, f32) {
        let flat = matches!(self.what, What::Row);
        let (main, cross) = if flat { room } else { (room.1, room.0) };
        let n = self.kids.iter().filter(|k| k.float.is_none()).count();
        let gaps = self.gap * n.saturating_sub(1) as f32;
        let (mut used, mut widest, mut sharing) = (gaps, 0.0f32, 0);
        let mut ask = |k: &mut El<A>, main: f32| {
            let s = if flat { k.measure(main, cross, lay) } else { k.measure(cross, main, lay) };
            if flat { s } else { (s.1, s.0) }
        };
        let greedy = |k: &El<A>| (if flat { k.size.0 } else { k.size.1 }) == Len::Fill;
        for k in self.kids.iter_mut().filter(|k| k.float.is_none()) {
            if greedy(k) {
                sharing += 1;
                continue;
            }
            let s = ask(k, (main - used).max(0.0));
            used += s.0;
            widest = widest.max(s.1);
        }
        if sharing > 0 {
            let each = if main.is_finite() { ((main - used) / sharing as f32).max(0.0) } else { 0.0 };
            for k in self.kids.iter_mut().filter(|k| k.float.is_none() && greedy(k)) {
                let s = ask(k, if main.is_finite() { each } else { f32::INFINITY });
                used += s.0.max(each);
                widest = widest.max(s.1);
            }
        }
        if flat { (used, widest) } else { (widest, used) }
    }

    /// Put it at `r`, and everything in it where it goes
    fn place(&mut self, mut r: Rect, lay: &mut Lay) {
        if let Some((id, t)) = self.settle {
            // Where it is in the scrolled content: scrolling is not moving
            let (sx, sy) = lay.shifted;
            let at = lay.motion.to(id.with("place"), [r.x + sx, r.y + sy, 0.0, 0.0], t);
            (r.x, r.y) = (at[0] - sx, at[1] - sy);
        }
        self.rect = r;
        if let Some(id) = self.id {
            lay.places.insert(id, r);
        }
        if self.kids.is_empty() {
            return;
        }
        if let What::Scroll(id, axis) = self.what {
            return self.place_scrolled(id, axis, r, lay);
        }
        // While its size is on the way, what is inside is already laid out for where it will be
        let (dx, dy) = if self.soft.is_some() || self.fold < 1.0 { (r.w - self.natural.0, r.h - self.natural.1) } else { (0.0, 0.0) };
        let part = |s: Side| match s {
            Side::Center => 0.5,
            Side::End => 1.0,
            _ => 0.0,
        };
        let flat = !matches!(self.what, What::Col);
        let (kx, ky) = if flat { (part(self.along), part(self.side)) } else { (part(self.side), part(self.along)) };
        let inside = Rect::new(r.x + dx * kx, r.y + dy * ky, r.w - dx, r.h - dy);
        let places = self.arrange(inside, lay);
        for (k, at) in self.kids.iter_mut().zip(places) {
            k.place(at, lay);
        }
    }

    fn place_scrolled(&mut self, id: Id, axis: Axis, r: Rect, lay: &mut Lay) {
        let Some(k) = self.kids.first_mut() else { return };
        let y = axis == Axis::Y;
        let size = if y { k.measure(r.w, f32::INFINITY, lay) } else { k.measure(f32::INFINITY, r.h, lay) };
        let (long, room) = if y { (size.1, r.h) } else { (size.0, r.w) };
        let s = lay.scrolls.entry(id).or_default();
        (s.seen, s.long, s.room) = (true, long, room);
        s.to = s.to.clamp(0.0, (long - room).max(0.0));
        let t = if std::mem::take(&mut s.jump) { 0.0 } else { 340.0 };
        let now = lay.motion.to(id.with("scroll"), [s.to, 0.0, 0.0, 0.0], Tween::new(t, Curve::OutQuint))[0].round();
        s.now = now;
        let before = lay.shifted;
        let at = if y { Rect::new(r.x, r.y - now, r.w, long) } else { Rect::new(r.x - now, r.y, long, r.h) };
        lay.shifted = (before.0 + r.x - at.x, before.1 + r.y - at.y);
        k.place(at, lay);
        lay.shifted = before;
    }

    /// Where every child goes inside `r`
    fn arrange(&mut self, r: Rect, lay: &mut Lay) -> Vec<Rect> {
        let [l, t, rr, b] = self.pad;
        let inner = Rect::new(r.x + l, r.y + t, (r.w - l - rr).max(0.0), (r.h - t - b).max(0.0));
        let (flat, gap, side, along) = (matches!(self.what, What::Row), self.gap, self.side, self.along);
        let mut out = vec![Rect::default(); self.kids.len()];
        for (k, o) in self.kids.iter_mut().zip(&mut out) {
            if let Some(((ax, ay), (dx, dy))) = k.float {
                let (w, h) = k.measure(r.w, r.h, lay);
                let w = if k.size.0 == Len::Fill { r.w } else { w };
                let h = if k.size.1 == Len::Fill { r.h } else { h };
                *o = Rect::new(r.x + (r.w - w) * ax + dx, r.y + (r.h - h) * ay + dy, w, h);
            }
        }
        let free = |room: f32, size: f32, s: Side| match s {
            Side::Center => (room - size) / 2.0,
            Side::End => room - size,
            _ => 0.0,
        };
        let placed = self.kids.iter_mut().zip(&mut out).filter(|(k, _)| k.float.is_none());
        match self.what {
            What::Row | What::Col => {
                let (main, cross) = if flat { (inner.w, inner.h) } else { (inner.h, inner.w) };
                let kids: Vec<_> = placed.collect();
                let gaps = gap * kids.len().saturating_sub(1) as f32;
                let len = |k: &El<A>| if flat { (k.size.0, k.size.1) } else { (k.size.1, k.size.0) };
                let mut sizes = Vec::with_capacity(kids.len());
                let (mut used, mut sharing) = (gaps, 0);
                let mut kids = kids;
                for (k, _) in &mut kids {
                    if len(k).0 == Len::Fill {
                        sharing += 1;
                        sizes.push((0.0, 0.0));
                        continue;
                    }
                    let room = (main - used).max(0.0);
                    let s = if flat { k.measure(room, cross, lay) } else { k.measure(cross, room, lay) };
                    let s = if flat { s } else { (s.1, s.0) };
                    used += s.0;
                    sizes.push(s);
                }
                let each = if sharing > 0 { ((main - used) / sharing as f32).max(0.0) } else { 0.0 };
                for ((k, _), s) in kids.iter_mut().zip(&mut sizes) {
                    if len(k).0 == Len::Fill {
                        let m = if flat { k.measure(each, cross, lay) } else { k.measure(cross, each, lay) };
                        *s = (each, if flat { m.1 } else { m.0 });
                    }
                    if len(k).1 == Len::Fill || side == Side::Stretch && len(k).1 == Len::Auto {
                        s.1 = cross;
                    }
                }
                let mut at = if sharing > 0 { 0.0 } else { free(main, used, along) };
                for ((_, o), s) in kids.into_iter().zip(sizes) {
                    let off = free(cross, s.1, side);
                    *o = if flat { Rect::new(inner.x + at, inner.y + off, s.0, s.1) } else { Rect::new(inner.x + off, inner.y + at, s.1, s.0) };
                    at += s.0 + gap;
                }
            }
            What::Flow => {
                let (mut x, mut y, mut line) = (0.0f32, 0.0f32, 0.0f32);
                for (k, o) in placed {
                    let s = k.measure(inner.w, inner.h, lay);
                    if x > 0.0 && x + s.0 > inner.w + 0.5 {
                        (x, y, line) = (0.0, y + line + gap, 0.0);
                    }
                    *o = Rect::new(inner.x + x, inner.y + y, s.0, s.1);
                    x += s.0 + gap;
                    line = line.max(s.1);
                }
            }
            _ => {
                for (k, o) in placed {
                    let s = k.measure(inner.w, inner.h, lay);
                    let w = if k.size.0 == Len::Fill || side == Side::Stretch { inner.w } else { s.0 };
                    let h = if k.size.1 == Len::Fill || side == Side::Stretch { inner.h } else { s.1 };
                    *o = Rect::new(inner.x + free(inner.w, w, along), inner.y + free(inner.h, h, side), w, h);
                }
            }
        }
        out
    }
}

/// How far something is scrolled
#[derive(Default)]
struct Scrolled {
    to: f32,
    now: f32,
    long: f32,
    room: f32,
    /// Go there at once: a finger on a touchpad is its own animation
    jump: bool,
    /// When it last moved
    moved: f64,
    seen: bool,
}
/// What a field knows between frames
struct Typing {
    line: Line,
    /// The text the app gave us last
    told: String,
    touched: f64,
    seen: bool,
    /// As it was drawn: to find the letter under the pointer
    shaped: Option<(Rc<Shaped>, f32)>,
}

/// Somewhere the pointer can be
struct Spot<A> {
    id: Id,
    rect: Rect,
    at: Affine,
    clip: Clip,
    on: On<A>,
    scroll: Option<(Id, Axis)>,
    solid: bool,
}
impl<A> Spot<A> {
    fn has(&self, x: f32, y: f32) -> bool {
        let (lx, ly) = self.at.back(x, y);
        self.clip.rect.contains(x, y) && self.rect.contains(lx, ly)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Button {
    Left,
    Right,
    Middle,
}

/// What one window remembers between frames: what moves, where the pointer is and what is under it
pub struct Stage<A> {
    /// The view asked where the pointer is
    follows: std::cell::Cell<bool>,
    /// Tells this window's stage from the others'
    pub number: u64,
    pub motion: Motion,
    jellies: HashMap<Id, (Jelly, u64)>,
    morphs: HashMap<Id, (Shape, Shape, u32, u64)>,
    spots: Vec<Spot<A>>,
    pointer: Option<(f32, f32)>,
    hot: HashSet<Id>,
    held: Option<(Id, Button)>,
    pressed_at: (f32, f32),
    scrolls: HashMap<Id, Scrolled>,
    fields: HashMap<Id, Typing>,
    focus: Option<Id>,
    clocks: HashMap<Id, (f32, u64)>,
    places: HashMap<Id, Rect>,
    outbox: Vec<A>,
    time: f64,
    dt: f32,
    frame: u64,
}
impl<A> Default for Stage<A> {
    fn default() -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        Self {
            number: NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            follows: Default::default(),
            motion: Motion::default(),
            jellies: HashMap::new(),
            morphs: HashMap::new(),
            spots: vec![],
            pointer: None,
            hot: HashSet::new(),
            held: None,
            pressed_at: (0.0, 0.0),
            scrolls: HashMap::new(),
            fields: HashMap::new(),
            focus: None,
            clocks: HashMap::new(),
            places: HashMap::new(),
            outbox: vec![],
            time: 0.0,
            dt: 0.0,
            frame: 0,
        }
    }
}

/// What building a frame can ask for
pub struct Ui<'a, A> {
    pub stage: &'a mut Stage<A>,
    pub fonts: &'a mut Fonts,
    pub shapes: &'a mut Shapes,
    images: &'a mut Images,
    gl: &'a Renderer,
    pub size: (f32, f32),
}

impl<A> Ui<'_, A> {
    pub fn time(&self) -> f64 {
        self.stage.time
    }
    /// The pointer is on it
    pub fn hot(&self, id: Id) -> bool {
        self.stage.hot.contains(&id)
    }
    /// Where the pointer is in this element, if it is
    pub fn pointer_in(&self, id: Id) -> Option<(f32, f32)> {
        // what is made from this has to be made again when it moves
        self.stage.follows.set(true);
        let (at, p) = (self.place(id)?, self.stage.pointer.filter(|_| self.hot(id))?);
        Some((p.0 - at.x, p.1 - at.y))
    }
    /// It is being pressed
    pub fn held(&self, id: Id) -> bool {
        self.stage.held.is_some_and(|(h, _)| h == id)
    }
    /// A number on its way to `to`
    pub fn glide(&mut self, id: Id, to: f32, t: Tween) -> f32 {
        self.stage.motion.to(id, [to, 0.0, 0.0, 0.0], t)[0]
    }
    /// Where something with a name was in the last frame
    pub fn place(&self, id: Id) -> Option<Rect> {
        self.stage.places.get(&id).copied()
    }
    /// Where a number is right now, if it is known
    pub fn now_at(&self, id: Id) -> Option<f32> {
        self.stage.motion.peek(id).map(|v| v[0])
    }
    /// The same, coming from `from` when it is new
    pub fn glide_in(&mut self, id: Id, from: f32, to: f32, t: Tween) -> f32 {
        self.stage.motion.from(id, [from, 0.0, 0.0, 0.0], [to, 0.0, 0.0, 0.0], t)[0]
    }
    pub fn tint(&mut self, id: Id, to: Color, ms: f32) -> Color {
        Color(self.stage.motion.to(id, to.0, Tween::new(ms, Curve::Linear)))
    }
    /// Goes round and round: 0…1 every `ms`
    pub fn cycle(&mut self, ms: f64) -> f32 {
        self.stage.motion.keep_going();
        ((self.stage.time * 1000.0 / ms) % 1.0) as f32
    }
    /// The jelly of a body whose middle is at `at`
    pub fn jelly(&mut self, id: Id, at: (f32, f32), amount: f32) -> [f32; 4] {
        let (j, seen) = self.stage.jellies.entry(id).or_default();
        *seen = self.stage.frame;
        if j.follow(at, self.stage.dt, amount) {
            self.stage.motion.keep_going();
        }
        j.matrix()
    }
    /// A Material shape that flows into the next one when `to` changes
    pub fn shape(&mut self, id: Id, to: Shape, size: f32, color: Color, t: Tween) -> El<A> {
        let frame = self.stage.frame;
        let (from, now, turn, seen) = self.stage.morphs.entry(id).or_insert((to, to, 0, frame));
        *seen = frame;
        if *now != to {
            (*from, *now, *turn) = (*now, to, *turn + 1);
        }
        let (from, turn) = (*from, *turn);
        let k = if turn == 0 { 1.0 } else { self.glide_in(id.with(("morph", turn)), 0.0, 1.0, t) };
        El::new(What::Shape(self.shapes.morph(from, to), size, color, k))
    }
    /// Whether a picture is there at this size (in pixels; nothing is the window's own). Asking for it loads it.
    pub fn ready(&mut self, s: &Source, size: Option<(u32, u32)>, fit: Fit) -> bool {
        let px = |v: f32| (v * self.fonts.scale).round().max(1.0) as u32;
        let size = size.unwrap_or((px(self.size.0), px(self.size.1)));
        self.images.get(self.gl, s, size, fit).is_some()
    }
    /// Read and compile an effect's shader now, not when it is on. False if it can't be used.
    pub fn prepare(&mut self, shader: &std::path::Path) -> bool {
        self.gl.prepare(shader)
    }
    /// Videos stand still
    pub fn pause_videos(&mut self, yes: bool) {
        self.images.pause(yes);
    }
    /// This picture can't be shown: no need to leave room for it
    pub fn images_bad(&self, s: &Source) -> bool {
        self.images.is_bad(s)
    }
    /// Ask the app for something, from inside a view: a countdown ran out, a picture is wanted
    pub fn emit(&mut self, a: A) {
        self.stage.outbox.push(a);
    }
    /// How much is left of `ms`, 1 to 0. It stands still while `paused`.
    pub fn countdown(&mut self, id: Id, ms: f32, paused: bool) -> f32 {
        let frame = self.stage.frame;
        // after a pause without frames, the first one is not a long one
        let passed = if paused { 0.0 } else { self.stage.dt.min(0.05) * 1000.0 };
        let (gone, seen) = self.stage.clocks.entry(id).or_insert((-passed, frame));
        (*gone, *seen) = ((*gone + passed).min(ms), frame);
        let left = 1.0 - *gone / ms;
        if left > 0.0 && !paused {
            self.stage.motion.keep_going();
        }
        left
    }
    /// A line of text to type in. `text` is what the app has; every change is handed to `edit`.
    pub fn field(&mut self, id: Id, text: &str, look: FieldLook, edit: impl Fn(String) -> A + 'static) -> El<A> {
        let time = self.stage.time;
        let focused = self.stage.focus == Some(id);
        let t = self.stage.fields.entry(id).or_insert_with(|| Typing { line: Line::new(text), told: text.into(), touched: time, seen: true, shaped: None });
        t.seen = true;
        if t.told != text {
            t.told = text.into();
            if t.line.text != text {
                t.line = Line::new(text);
            }
        }
        let line = t.line.clone();
        // The caret stands still while typing and breathes when not
        let still = ((time - t.touched) * 1000.0) as f32 - 600.0;
        let caret_alpha = if still <= 0.0 { 1.0 } else { 0.575 + 0.425 * (still / 520.0 * std::f32::consts::PI).cos() };
        if focused {
            self.stage.motion.keep_going();
        }
        let caret = self.fonts.shape(&line.text, &look.text, None).caret(line.caret);
        let caret_x = self.glide(id.with("caret"), caret, Tween::new(70.0, Curve::OutCubic));
        let mut e = El::new(What::Field(Box::new(Field { id, look, line, focused, caret_x, caret_alpha }))).fill_w().id(id);
        e.on.edit = Some(Rc::new(edit));
        e
    }
    /// Type here from now on
    pub fn focus(&mut self, id: Id) {
        if self.stage.focus != Some(id) {
            self.stage.focus = Some(id);
            self.stage.motion.keep_going();
        }
    }
    pub fn focused(&self, id: Id) -> bool {
        self.stage.focus == Some(id)
    }
    pub fn unfocus(&mut self) {
        self.stage.focus = None;
    }
    /// How far something is scrolled right now
    pub fn scrolled(&self, id: Id) -> f32 {
        self.stage.scrolls.get(&id).map_or(0.0, |s| s.now)
    }
    /// Scroll so that this stretch of the content is in view
    pub fn reveal(&mut self, id: Id, from: f32, to: f32) {
        if let Some(s) = self.stage.scrolls.get_mut(&id) {
            if from < s.to {
                s.to = from.max(0.0);
            } else if to > s.to + s.room {
                s.to = to - s.room;
            }
        }
    }
    pub fn scroll_to(&mut self, id: Id, y: f32) {
        if let Some(s) = self.stage.scrolls.get_mut(&id) {
            s.to = y;
        }
    }
    /// How big a text is when it may be this wide
    pub fn text_size(&mut self, s: &str, t: &Type, w: f32) -> (f32, f32) {
        let s = self.fonts.shape(s, t, Some(w));
        (s.w, s.h)
    }
    pub fn text_width(&mut self, s: &str, t: &Type) -> f32 {
        self.fonts.shape(s, t, None).w
    }
}

impl<A: Clone> Stage<A> {
    /// Build a frame with `view`, lay it out and paint it into `scene`
    pub fn render(
        &mut self,
        time: f64,
        size: (f32, f32),
        (fonts, shapes, images, gl): (&mut Fonts, &mut Shapes, &mut Images, &Renderer),
        scene: &mut Scene,
        view: impl FnOnce(&mut Ui<A>) -> El<A>,
    ) {
        self.dt = if self.time == 0.0 { 0.0 } else { (time - self.time) as f32 };
        self.time = time;
        self.frame += 1;
        self.motion.begin(time);
        self.follows.set(false);
        let mut root = view(&mut Ui { stage: self, fonts, shapes, images, gl, size });
        let area = Rect::new(0.0, 0.0, size.0, size.1);
        let mut lay = Lay { fonts, motion: &mut self.motion, places: HashMap::new(), scrolls: &mut self.scrolls, shifted: (0.0, 0.0) };
        root.measure(area.w, area.h, &mut lay);
        root.place(area, &mut lay);
        let places = lay.places;
        self.motion.end();
        let frame = self.frame;
        self.jellies.retain(|_, j| j.1 == frame);
        self.morphs.retain(|_, m| m.3 == frame);
        self.clocks.retain(|_, c| c.1 == frame);
        self.scrolls.retain(|_, s| std::mem::take(&mut s.seen));
        self.fields.retain(|_, f| std::mem::take(&mut f.seen));
        if self.focus.is_some_and(|f| !self.fields.contains_key(&f)) {
            self.focus = None;
        }

        scene.clear();
        self.spots.clear();
        let mut tools = Tools { fonts, images, gl, places: &places, scrolls: &self.scrolls, time, drawn: vec![], fading: false };
        paint(&mut root, &mut Painter::new(scene), &mut tools, &mut self.spots);
        if tools.fading {
            self.motion.keep_going();
        }
        for (id, shaped, offset) in tools.drawn {
            if let Some(f) = self.fields.get_mut(&id) {
                f.shaped = Some((shaped, offset));
            }
        }
        fonts.tidy();
        images.tidy(gl, self.number);
        self.places = places;
        // What is under the pointer may have moved
        self.look();
    }

    /// Note what the pointer is on. True if that changed.
    fn look(&mut self) -> bool {
        let hot: HashSet<Id> = match self.pointer {
            Some((x, y)) => self.spots.iter().filter(|s| s.has(x, y)).map(|s| s.id).collect(),
            None => HashSet::new(),
        };
        let changed = hot != self.hot;
        if changed {
            self.hot = hot;
        }
        changed
    }

    fn find(&self, wants: impl Fn(&On<A>) -> bool) -> Option<&Spot<A>> {
        let (x, y) = self.pointer?;
        self.spots.iter().rev().filter(|s| s.has(x, y)).find(|s| wants(&s.on) || s.solid).filter(|s| wants(&s.on))
    }

    /// The pointer moved, or left (`None`). Returns whether to draw again, and what to do.
    pub fn pointer(&mut self, at: Option<(f32, f32)>) -> (bool, Vec<A>) {
        self.pointer = at;
        let mut todo = vec![];
        let before = std::mem::take(&mut self.hot);
        self.look();
        for s in &self.spots {
            let (was, is) = (before.contains(&s.id), self.hot.contains(&s.id));
            if is && at.is_some() {
                todo.extend(s.on.over.clone());
            }
            if is && !was {
                todo.extend(s.on.enter.clone());
            } else if was && !is {
                todo.extend(s.on.leave.clone());
            }
        }
        todo.extend(self.dragged());
        let picked = self.pick_letter(true);
        (before != self.hot || picked || self.follows.get(), todo)
    }
    /// In a held field, put the caret at the letter under the pointer
    fn pick_letter(&mut self, select: bool) -> bool {
        let (Some((id, Button::Left)), Some((x, y))) = (self.held, self.pointer) else { return false };
        let (Some(s), Some(f)) = (self.spots.iter().find(|s| s.id == id), self.fields.get_mut(&id)) else { return false };
        let Some((shaped, offset)) = &f.shaped else { return false };
        f.line.caret = shaped.byte_at(s.at.back(x, y).0 - s.rect.x + offset).min(f.line.text.len());
        if !select {
            f.line.anchor = f.line.caret;
        }
        f.touched = self.time;
        true
    }
    /// How far it was pulled since the press
    fn pulled(&self, done: bool) -> Option<(Pull, A)> {
        let ((id, _), (x, y)) = (self.held.filter(|h| h.1 == Button::Left)?, self.pointer?);
        let pull = Pull { x: x - self.pressed_at.0, y: y - self.pressed_at.1, done };
        let f = self.spots.iter().find(|s| s.id == id)?.on.pull.as_ref()?;
        Some((pull, f(pull)))
    }
    fn dragged(&self) -> Option<A> {
        if let Some((_, a)) = self.pulled(false) {
            return Some(a);
        }
        self.within(|on| on.drag.as_ref())
    }
    /// Where the pointer is in the held element, told to one of its functions
    fn within(&self, which: impl Fn(&On<A>) -> Option<&Rc<dyn Fn(f32, f32) -> A>>) -> Option<A> {
        let ((id, _), (x, y)) = (self.held.filter(|h| h.1 == Button::Left)?, self.pointer?);
        let s = self.spots.iter().find(|s| s.id == id)?;
        let f = which(&s.on)?;
        let (lx, ly) = s.at.back(x, y);
        Some(f(((lx - s.rect.x) / s.rect.w).clamp(0.0, 1.0), ((ly - s.rect.y) / s.rect.h).clamp(0.0, 1.0)))
    }

    pub fn press(&mut self, b: Button) -> Option<A> {
        self.held = self.find(|on| on.takes(b)).map(|s| (s.id, b));
        self.pressed_at = self.pointer.unwrap_or_default();
        if let Some((id, Button::Left)) = self.held
            && self.fields.contains_key(&id)
        {
            self.focus = Some(id);
            self.pick_letter(false);
        }
        self.dragged()
    }
    pub fn release(&mut self, b: Button) -> Option<A> {
        let (pulled, dropped) = (self.pulled(true), self.within(|on| on.drop.as_ref()));
        let (id, with) = self.held.take()?;
        // A drag ends as a drag, not as a click
        if let Some((Pull { x, y, .. }, a)) = pulled
            && x.abs() + y.abs() > 6.0
        {
            return Some(a);
        }
        if dropped.is_some() {
            return dropped;
        }
        let s = self.find(|on| on.takes(b)).filter(|s| s.id == id && with == b)?;
        match b {
            Button::Left => s.on.click.clone(),
            Button::Right => s.on.right.clone(),
            Button::Middle => s.on.middle.clone(),
        }
    }
    /// The wheel turned by `steps` (up is positive), or a finger moved by `pixels`
    pub fn wheel(&mut self, steps: f32, pixels: Option<f32>) -> Option<A> {
        const STEP: f32 = 96.0;
        let (x, y) = self.pointer?;
        // The innermost thing that scrolls and still can
        for s in self.spots.iter().rev().filter(|s| s.has(x, y)) {
            if let Some(f) = &s.on.scroll {
                return Some(f(steps));
            }
            if let Some(v) = s.scroll.and_then(|(id, _)| self.scrolls.get_mut(&id)).filter(|v| v.long > v.room + 0.5) {
                (v.to, v.jump) = pixels.map_or((v.to - steps * STEP, false), |p| (v.now - p, true));
                v.to = v.to.clamp(0.0, v.long - v.room);
                v.moved = self.time;
                self.motion.keep_going();
                return None;
            }
        }
        None
    }
    /// A key for the field that is being typed in. Returns whether it was used, and what the field wants.
    pub fn key(&mut self, k: &Key) -> (bool, Option<Done>, Option<A>) {
        let Some((id, f)) = self.focus.and_then(|id| Some((id, self.fields.get_mut(&id)?))) else { return (false, None, None) };
        let done = f.line.press(k);
        f.touched = self.time;
        self.after_edit(id, done)
    }
    pub fn paste(&mut self, id: Id, s: &str) -> Option<A> {
        // one line: what was on several becomes words
        let s = s.split(['\n', '\r']).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ");
        self.fields.get_mut(&id)?.line.type_in(&s);
        self.after_edit(id, Done::Changed).2
    }
    fn after_edit(&mut self, id: Id, done: Done) -> (bool, Option<Done>, Option<A>) {
        let edited = matches!(done, Done::Changed | Done::Cut(_)).then(|| {
            let f = self.fields.get_mut(&id)?;
            f.told = f.line.text.clone();
            let edit = self.spots.iter().find(|s| s.id == id)?.on.edit.as_ref()?;
            Some(edit(f.told.clone()))
        });
        (done != Done::Nothing, Some(done), edited.flatten())
    }
    pub fn typing_in(&self) -> Option<Id> {
        self.focus
    }
    /// What views asked for while they were built
    pub fn take_outbox(&mut self) -> Vec<A> {
        std::mem::take(&mut self.outbox)
    }
    pub fn over_text(&self) -> bool {
        self.pointer.is_some_and(|(x, y)| self.spots.iter().rev().find(|s| s.has(x, y) && s.on.any()).is_some_and(|s| s.on.edit.is_some()))
    }
    /// The pointer is on something that does something
    pub fn clickable(&self) -> bool {
        self.find(|on| on.click.is_some() || on.drag.is_some()).is_some()
    }
}
impl<A> Stage<A> {
    /// Where the window wants the pointer; everywhere else it goes to what is behind
    pub fn touchable(&self) -> Vec<Rect> {
        self.spots.iter().map(|s| s.at.cover(&s.rect).meet(&s.clip.rect)).filter(|r| !r.is_empty()).collect()
    }
}
impl<A> On<A> {
    fn takes(&self, b: Button) -> bool {
        match b {
            Button::Left => self.click.is_some() || self.drag.is_some() || self.pull.is_some() || self.edit.is_some(),
            Button::Right => self.right.is_some(),
            Button::Middle => self.middle.is_some(),
        }
    }
    fn any(&self) -> bool {
        self.click.is_some() || self.right.is_some() || self.middle.is_some() || self.scroll.is_some() || self.drag.is_some() || self.pull.is_some() || self.edit.is_some() || self.enter.is_some() || self.leave.is_some() || self.over.is_some()
    }
}

struct Tools<'a> {
    fonts: &'a mut Fonts,
    images: &'a mut Images,
    gl: &'a Renderer,
    places: &'a HashMap<Id, Rect>,
    scrolls: &'a HashMap<Id, Scrolled>,
    time: f64,
    /// Fields as they were drawn: the letters and how far they are scrolled
    drawn: Vec<(Id, Rc<Shaped>, f32)>,
    /// A scroll bar is still on its way out
    fading: bool,
}
impl Tools<'_> {
    fn field(&mut self, p: &mut Painter, f: &Field, r: Rect) {
        let s = self.fonts.shape(&f.line.text, &f.look.text, None);
        let top = r.y + (r.h - s.h) / 2.0;
        // Long text moves so that the caret stays in the box
        let caret = s.caret(f.line.caret);
        let offset = if f.focused { (caret - r.w + 3.0).max(0.0) } else { 0.0 };
        p.within(Affine::default(), 1.0, Some((r.grow(1.0), 0.0)), |p| {
            if f.line.text.is_empty() {
                let hint = self.fonts.shape(&f.look.hint, &f.look.text, Some(r.w));
                self.fonts.draw(self.gl, p, &hint, r.x, top, f.look.hint_ink, f.look.hint_ink);
            }
            let picked = f.line.selected();
            if f.focused && !picked.is_empty() {
                let (a, b) = (s.caret(picked.start), s.caret(picked.end));
                p.boxed(Rect::new(r.x + a.min(b) - offset, top, (b - a).abs(), s.h), [3.0; 4], f.look.accent.fade(0.38), None);
            }
            self.fonts.draw(self.gl, p, &s, r.x - offset, top, f.look.ink, f.look.ink);
            if f.focused && picked.is_empty() {
                p.boxed(Rect::new(r.x + f.caret_x - offset, top, 2.0, s.h), [1.0; 4], f.look.accent.fade(f.caret_alpha), None);
            }
        });
        self.drawn.push((f.id, s, offset));
    }
    /// Shows for a moment after scrolling
    fn scroll_bar(&mut self, p: &mut Painter, id: Id, r: Rect, ink: Color) {
        let Some(s) = self.scrolls.get(&id).filter(|s| s.long > s.room + 0.5 && s.moved > 0.0) else { return };
        let since = ((self.time - s.moved) * 1000.0) as f32;
        let seen = 1.0 - ((since - 700.0) / 150.0).clamp(0.0, 1.0);
        self.fading |= seen > 0.0;
        let track = r.h - 4.0;
        let len = (track * s.room / s.long).max(36.0);
        let y = r.y + 2.0 + (track - len) * s.now / (s.long - s.room);
        p.boxed(Rect::new(r.right() - 9.0, y, 4.0, len), [2.0; 4], ink.fade(seen), None);
    }
}

fn paint<A>(e: &mut El<A>, p: &mut Painter, tools: &mut Tools, spots: &mut Vec<Spot<A>>) {
    let r = e.rect;
    let at = e.pose.map_or(Affine::default(), |q| {
        let (cx, cy) = r.centre();
        Affine::shift(q.shift.0, q.shift.1).then(&Affine::around(cx, cy, q.m)).then(&Affine::turn(cx, cy, q.turn, q.scale, q.scale))
    });
    p.within(at, e.opacity, None, |p| {
        let scroll = if let What::Scroll(id, axis) = e.what { Some((id, axis)) } else { None };
        if e.id.is_some() || e.on.any() || scroll.is_some() || e.solid {
            let id = e.id.or(scroll.map(|s| s.0)).unwrap_or_else(|| Id::new(("spot", spots.len())));
            spots.push(Spot { id, rect: r, at: p.at, clip: p.clip, on: std::mem::take(&mut e.on), scroll, solid: e.solid });
        }
        if let Some((blur, c)) = e.shadow {
            p.shadow(r, e.radii, blur, c);
        }
        match e.fill_to {
            Some(to) => p.gradient(r, e.radii, e.fill, to),
            None => p.boxed(r, e.radii, e.fill, e.edge),
        }
        p.within(Affine::default(), 1.0, e.clip.then_some((r, e.radii[0])), |p| {
            let [l, t, _, b] = e.pad;
            if let What::Field(f) = &e.what {
                tools.field(p, f, r);
            }
            let Tools { fonts, images, gl, places, .. } = tools;
            match &e.what {
                What::Text(_, ty, color, Some(s)) => {
                    // Wrapped lines are already at their side; a single one is as wide as its letters
                    let x = if s.rtl && !ty.centered { (r.right() - e.pad[2] - s.w).max(r.x + l) } else { r.x + l };
                    fonts.draw(gl, p, s, x, r.y + t + (r.h - t - b - s.h) / 2.0, *color, e.link);
                }
                What::Icon(name, size, fill, color) => fonts.icon(gl, p, name, r, *size, *fill, *color),
                What::Vector(path, view, size, color) => fonts.vector(gl, p, path, *view, r, *size, *color),
                What::Shape(m, size, color, k) => {
                    let (cx, cy) = r.centre();
                    p.outline(Rect::new(cx - size / 2.0, cy - size / 2.0, *size, *size), &m.at(*k), *color);
                }
                What::Picture(Some(tex), uv) => p.picture((*tex, 0), r, *uv, e.radii),
                What::Image(source, fit) => {
                    let px = |v: f32| (v * fonts.scale).round().max(1.0) as u32;
                    if let Some(tex) = images.get(gl, source, (px(r.w), px(r.h)), *fit) {
                        p.picture(tex, r, [0.0, 0.0, 1.0, 1.0], e.radii);
                    }
                }
                What::Cut(source, size, line) => {
                    if let Some(tex) = images.get(gl, source, *size, Fit::Cover) {
                        p.cut(tex, r, &line(r));
                    }
                }
                What::Effect(f) => {
                    let px = |v: f32| (v * fonts.scale).round().max(1.0) as u32;
                    let all = f.inputs.iter().map(|i| {
                        let (t, frame) = images.get(gl, &i.source, i.size.unwrap_or((px(r.w), px(r.h))), i.fit)?;
                        Some((i.name.clone(), t, frame))
                    });
                    if let Some(textures) = all.collect::<Option<Vec<_>>>() {
                        p.effect(r, Drawn { shader: f.shader.clone(), textures, values: f.values.clone() });
                    }
                }
                What::Draw(f) => f(p, r),
                What::Liquid(f) => p.liquid(r, f(&|id| places.get(&id).copied())),
                _ => {}
            }
            for k in &mut e.kids {
                paint(k, p, tools, spots);
            }
            if let Some((id, Axis::Y)) = scroll {
                tools.scroll_bar(p, id, r, e.link);
            }
        });
    });
}
