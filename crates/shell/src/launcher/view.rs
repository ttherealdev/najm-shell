//! What the launcher looks like: `modules/LauncherDrawer.qml`, `LauncherPanel.qml` and `AppTile.qml`

use super::find::{CATEGORIES, Face, Item, Mode, search};
use super::{Do, Launcher, act};
use crate::act::Act;
use crate::app::{Look, Shape};
use crate::panel::{Drawer, From, Hang};
use crate::theme::{BODY, SMALL};
use crate::wallpaper::strip;
use crate::widgets::input;
use najm_ui::anim::{Curve, EMPHASIZED, Id, Tween};
use najm_ui::el::{Axis, El, FieldLook, Ui, col, filler, icon, image, row, scroll, stack, text};
use najm_ui::images::Fit;
use najm_ui::text::{BLACK, BOLD, DEMI, MEDIUM, Type};

const W: f32 = 720.0;
const H: f32 = 540.0;
/// With wallpapers in it, it is wide and low
const DOCK_H: f32 = 290.0;
const PAD: f32 = 18.0;
const GAP: f32 = 12.0;
const HEAD: f32 = 25.0;
const CHIPS: f32 = 40.0;
const FIELD: f32 = 60.0;
const INNER: f32 = W - PAD * 2.0;
pub const COLUMNS: usize = 6;

pub fn cell_height(m: Mode) -> f32 {
    if m.rows() { 62.0 } else { 112.0 }
}
/// The room for results
pub fn grid_height(m: Mode) -> f32 {
    H - PAD * 2.0 - HEAD - FIELD - GAP * 3.0 - if m.rows() { 0.0 } else { CHIPS }
}

/// The strip along the edge it comes out of, and the panel while it is out
pub fn view(look: &Look, ui: &mut Ui<Act>) -> (El<Act>, Option<(El<Act>, Hang)>) {
    let l = &look.s.launcher;
    let id = Id::new("launcher");
    let dock = l.mode == Mode::Walls;
    let w = ui.glide(id.with("w"), if dock { (ui.size.0 - 160.0).min(1180.0) } else { W }, look.m.island());
    let h = ui.glide(id.with("h"), if dock { DOCK_H } else { H }, look.m.island());
    let edge = edge(look, ui, ui.now_at(id.with("away")).unwrap_or(1.0), w);

    let drawer = Drawer { id, from: From::Bottom, size: (w, h), radius: 28.0, amount: 0.1, beyond: 5.0, open: l.shown() };
    let panel = drawer.build(look, ui, |ui| content(look, ui, id, l, w).enter(act(Do::Panel(true))).leave(act(Do::Panel(false))).pull(|p| act(Do::Pull(p.y))));
    (edge, panel)
}

fn edge(look: &Look, ui: &mut Ui<Act>, away: f32, width: f32) -> El<Act> {
    let (m, id) = (&look.m, Id::new("launcher edge"));
    let hot = ui.hot(id);
    let w = ui.glide(id.with("w"), if hot { 96.0 } else { 56.0 }, m.island());
    let h = ui.glide(id.with("h"), if hot { 5.0 } else { 3.0 }, m.island());
    let handle = stack().sized(w, h).round(h / 2.0).bg(look.c.primary).opacity(away.clamp(0.0, 1.0) * if hot { 0.9 } else { 0.35 });
    let strip = stack().sized(width + m.frame_radius * 2.0, m.frame + 6.0).id(id).enter(act(Do::Edge(true))).leave(act(Do::Edge(false)));
    let strip = strip.click(act(Do::Pin)).pull(|p| act(Do::Pull(p.y))).kid(handle.float((0.5, 1.0), (0.0, -m.frame - 1.0)));
    stack().fill_w().fill_h().kid(strip.float((0.5, 1.0), (0.0, 0.0)))
}

fn content(look: &Look, ui: &mut Ui<Act>, id: Id, l: &Launcher, width: f32) -> El<Act> {
    let grid = if l.mode == Mode::Walls {
        let room = (width - PAD * 2.0, DOCK_H - PAD * 2.0 - HEAD - FIELD - GAP * 3.0 - 4.0);
        stack().pad([0.0, 4.0, 0.0, 0.0]).kid(strip::view(look, ui, id.with("strip"), &look.s.walls.strip, (150.0, 88.0), room, true))
    } else {
        grid(look, ui, id.with("grid"), l)
    };
    let shown = look.s.settings.launcher.categories && !l.mode.rows();
    let k = ui.glide(id.with("chips"), if shown { 1.0 } else { 0.0 }, Tween::new(300.0 * look.m.pace, najm_ui::anim::STANDARD));
    let seen = ui.glide(id.with("chips seen"), if shown { 1.0 } else { 0.0 }, look.m.fast());
    let chips = stack().fill_w().h(CHIPS * k).clip().opacity(seen).kids((k > 0.0).then(|| chips(look, ui, id.with("category"), l)));
    let head = head(look, l);
    let field = field(look, ui, id, l);
    col().pad_all(PAD).gap(GAP).kid(head).kid(grid.fill_w().fill_h()).kid(chips).kid(field)
}

fn found(look: &Look, l: &Launcher) -> usize {
    if l.mode == Mode::Walls { look.s.walls.strip.items.len() } else { l.results.len() }
}

// ── The line on top ─────────────────────────────────────────────────────

fn head(look: &Look, l: &Launcher) -> El<Act> {
    let c = &look.c;
    let title = match l.mode {
        Mode::Maths => "Calculator",
        Mode::Emoji => "Emoji",
        Mode::Files => "Files",
        Mode::Commands | Mode::Clips => "Commands",
        Mode::Walls => "Wallpapers",
        Mode::Schemes => "Colour schemes",
        Mode::Apps if l.query.is_empty() => "Apps",
        Mode::Apps => "Results",
    };
    let keys: &[(&str, &str)] = match l.mode {
        Mode::Maths | Mode::Emoji => &[("↵", "copy"), ("Esc", "back")],
        Mode::Files => &[("↵", "open"), ("Esc", "back")],
        Mode::Commands | Mode::Schemes | Mode::Clips => &[("↵", "run"), ("Esc", "back")],
        Mode::Walls => &[("← →", "browse"), ("Home End", "first · last"), ("↵", "set it"), ("Esc", "back")],
        Mode::Apps => &[("↵", "open"), (">", "commands"), (":", "emoji"), ("/", "files"), ("=", "maths")],
    };
    let count = text(found(look, l).to_string(), Type { weight: DEMI, ..SMALL }, c.text_quiet);
    let mut line = row().fill_w().h(HEAD).gap(8.0).middle();
    line = line.kid(text(title, Type { size: 20.0, weight: BOLD, ..BODY }, c.text));
    line = line.kid(row().h(24.0).pad_xy(8.0, 0.0).middle().round(12.0).bg(c.surface_container_highest).kid(count)).kid(filler());
    for (key, what) in keys {
        let key = text(*key, Type { size: 11.0, weight: BOLD, ..BODY }, c.text_quiet);
        let key = row().h(22.0).pad_xy(6.0, 0.0).middle().round(7.0).bg(c.surface_container_highest).kid(key);
        line = line.kid(row().gap(5.0).middle().pad([0.0, 0.0, 6.0, 0.0]).kid(key).kid(text(*what, SMALL, c.text_quiet)));
    }
    line
}

// ── The results ─────────────────────────────────────────────────────────

fn grid(look: &Look, ui: &mut Ui<Act>, id: Id, l: &Launcher) -> El<Act> {
    let all = stack().clip().id(id).scroll(|steps| act(Do::Wheel(steps)));
    if l.results.is_empty() {
        return all.centered().kid(nothing(look, ui, id, l));
    }
    let (columns, cell_h) = (l.columns(), cell_height(l.mode));
    let cell_w = INNER / columns as f32;
    let place = |i: usize| ((i % columns) as f32 * cell_w, (i / columns) as f32 * cell_h);

    // A new list starts at its top, without a way there
    let y = ui.glide(id.with(("scroll", l.turn)), l.scroll, Tween::new(500.0 * look.m.pace, EMPHASIZED)).round();
    let light = highlight(look, ui, id.with(("light", l.mode.rows())), l, place(l.current), (cell_w, cell_h));
    let mut all = all.kid(light(y));

    // Only what can be seen, and a little more so nothing comes in too late
    const MORE: f32 = 320.0;
    let first = (((y - MORE) / cell_h).floor().max(0.0) as usize * columns).min(l.results.len());
    let last = (((y + grid_height(l.mode) + MORE) / cell_h).ceil() as usize * columns).min(l.results.len());
    let spin = ui.cycle(24_000.0) * 540.0;
    for (i, item) in l.results.iter().enumerate().take(last).skip(first) {
        let state = State {
            on: i == l.current,
            armed: l.armed.as_ref() == Some(&item.id),
            launching: l.launching.as_ref().is_some_and(|g| g.0 == i),
            index: i,
            fresh: !l.settled,
            spin,
        };
        let id = id.with((l.turn, i));
        let e = if l.mode.rows() { line(look, ui, id, item, state) } else { tile(look, ui, id, item, state, cell_w) };
        let (x, top) = place(i);
        all = all.kid(e.sized(cell_w, cell_h).id(id).click(act(Do::Launch(i))).over(act(Do::Point(i))).float((0.0, 0.0), (x, top - y)));
    }
    all
}

/// The light behind the chosen one. The edge that leads moves faster than the one that follows, so it stretches.
fn highlight(look: &Look, ui: &mut Ui<Act>, id: Id, l: &Launcher, at: (f32, f32), cell: (f32, f32)) -> impl Fn(f32) -> El<Act> + use<> {
    let rows = l.mode.rows();
    let (ix, iy, under) = if rows { (0.0, 0.0, 4.0) } else { (6.0, 2.0, 0.0) };
    let (lead, trail) = (300.0 * look.m.pace, 510.0 * look.m.pace);
    // which way its edge is the leading one
    let mut side = |name: &str, to: f32, leads: std::cmp::Ordering| {
        let id = id.with(name);
        let now = ui.now_at(id).unwrap_or(to);
        ui.glide(id, to, Tween::new(if to.total_cmp(&now) == leads { lead } else { trail }, EMPHASIZED))
    };
    use std::cmp::Ordering::{Greater, Less};
    let (x0, x1) = (side("left", at.0 + ix, Less), side("right", at.0 + cell.0 - ix, Greater));
    let (y0, y1) = (side("top", at.1 + iy, Less), side("bottom", at.1 + cell.1 - iy - under, Greater));
    let (w, h) = ((x1 - x0).max(0.0), (y1 - y0).max(0.0));
    let (bg, r) = (look.c.secondary_container, if rows { h / 2.0 } else { 28.0 });
    move |y| stack().sized(w, h).round(r).bg(bg).float((0.0, 0.0), (x0, y0 - y))
}

fn nothing(look: &Look, ui: &mut Ui<Act>, id: Id, l: &Launcher) -> El<Act> {
    let c = &look.c;
    let turn = ui.cycle(24_000.0) * 360.0;
    let plate = ui.shape(id.with("ghost"), Shape::Ghostish, 88.0, c.surface_container_highest, look.m.island()).turn(turn);
    let ghost = stack().sized(88.0, 88.0).centered().kid(plate).kid(icon("search_off", 36.0, 0.0, c.text_quiet));
    col().gap(12.0).middle().kid(ghost).kid(text(format!("No stars here for “{}”", search(&l.query)), BODY, c.text_quiet).max_w(INNER))
}

#[derive(Clone, Copy)]
struct State {
    on: bool,
    armed: bool,
    launching: bool,
    index: usize,
    /// The launcher just opened: tiles come one after the other
    fresh: bool,
    /// How far the shape of the chosen one has turned
    spin: f32,
}

/// Every app has a shape and a colour of its own, always the same ones
fn seed(id: &str) -> usize {
    id.encode_utf16().fold(7u64, |h, c| (h * 31 + c as u64) % 1_000_003) as usize
}

fn tile(look: &Look, ui: &mut Ui<Act>, id: Id, item: &Item, s: State, w: f32) -> El<Act> {
    const RESTING: [Shape; 14] = [
        Shape::Cookie4Sided,
        Shape::Cookie6Sided,
        Shape::Cookie7Sided,
        Shape::Cookie9Sided,
        Shape::Clover4Leaf,
        Shape::Pentagon,
        Shape::Gem,
        Shape::Puffy,
        Shape::Flower,
        Shape::Circle,
        Shape::Square,
        Shape::Arch,
        Shape::Ghostish,
        Shape::Diamond,
    ];
    const CHOSEN: [Shape; 9] = [
        Shape::SoftBurst,
        Shape::Sunny,
        Shape::Flower,
        Shape::Clover4Leaf,
        Shape::Cookie9Sided,
        Shape::Puffy,
        Shape::Gem,
        Shape::Ghostish,
        Shape::Heart,
    ];
    const SIZE: f32 = 62.0;
    let (c, m) = (&look.c, &look.m);
    let hash = seed(if item.id.is_empty() { &item.name } else { &item.id });
    let pop = if look.s.settings.launcher.pop_in {
        let (ms, wait) = if s.fresh { (550.0, s.index.min(30) as f32 * 14.0) } else { (300.0, 0.0) };
        ui.glide_in(id.with("pop"), 0.0, 1.0, Tween::new(ms * m.pace, Curve::OutBack(1.6)).after(wait))
    } else {
        1.0
    };
    let shape = if s.launching {
        Shape::SoftBurst
    } else if s.armed {
        Shape::Burst
    } else if s.on {
        CHOSEN[hash % CHOSEN.len()]
    } else {
        RESTING[hash % RESTING.len()]
    };
    let tones = [c.primary_container, c.secondary_container, c.tertiary_container, c.surface_container_highest];
    let tone = if s.armed { c.error } else if s.on || s.launching { c.primary } else { tones[hash % tones.len()] };
    let tone = ui.tint(id.with("tone"), tone, m.medium_ms());
    let size = if s.launching { 1.4 } else if ui.held(id) { 0.86 } else if s.on { 1.14 } else { 1.0 };
    let size = pop * ui.glide(id.with("size"), size, m.island());
    let resting = if s.on || s.armed { s.spin } else { (hash % 4) as f32 * 22.0 };
    let turn = if s.launching { ui.glide_in(id.with("turn"), resting % 360.0, 140.0, m.island()) } else { resting };

    let plate = ui.shape(id.with("shape"), shape, SIZE, tone, m.island()).turn(turn).scale(size);
    let ink = if s.armed { c.surface } else if s.on { c.on_primary } else { c.text };
    let face = match &item.face {
        Face::App(name) => {
            let source = look.s.icons.find(name).or_else(|| look.s.icons.find("application-x-executable"));
            source.map_or_else(|| icon("widgets", 28.0, 1.0, ink), |s| image(s, Fit::Contain).sized(36.0, 36.0))
        }
        Face::Icon(name) => icon(name, 28.0, if s.on { 1.0 } else { 0.0 }, ink),
        Face::Emoji(e) => text(e, Type { size: 28.0, ..BODY }, ink),
    };
    let star = stack().sized(SIZE, SIZE).centered().kid(plate).kid(face.scale(size));
    let name = if s.armed { "Again to confirm" } else { &item.name };
    let ink = if s.armed { c.error } else if s.on { c.on_secondary_container } else { c.text };
    let ty = Type { size: 13.0, weight: if s.on { DEMI } else { BODY.weight }, centered: true, ..BODY };
    let name = text(name, ty, ink).w(w - 8.0).opacity(pop.clamp(0.0, 1.0));
    stack().kid(star.float((0.5, 0.0), (0.0, 10.0))).kid(name.float((0.5, 0.0), (0.0, 82.0)))
}

fn line(look: &Look, ui: &mut Ui<Act>, id: Id, item: &Item, s: State) -> El<Act> {
    let (c, m) = (&look.c, &look.m);
    let pop = if look.s.settings.launcher.pop_in {
        let wait = s.index.min(16) as f32 * 18.0;
        ui.glide_in(id.with("pop"), 0.0, 1.0, Tween::new(300.0 * m.pace, Curve::OutBack(1.4)).after(wait))
    } else {
        1.0
    };
    let shape = if s.armed { Shape::Burst } else if s.on { Shape::Cookie9Sided } else { Shape::Circle };
    let tone = if s.armed { c.error } else if s.on { c.primary } else { c.surface_container_highest };
    let tone = ui.tint(id.with("tone"), tone, m.fast_ms());
    let size = ui.glide(id.with("size"), if s.launching { 1.3 } else { 1.0 }, m.island());
    let plate = ui.shape(id.with("shape"), shape, 40.0, tone, m.island()).turn(if s.on { s.spin } else { 0.0 }).scale(size);
    let ink = if s.armed { c.surface } else if s.on { c.on_primary } else { c.text };
    let face = match &item.face {
        Face::Emoji(e) => text(e, Type { size: 24.0, ..BODY }, ink),
        Face::Icon(name) => icon(name, 20.0, if s.on { 1.0 } else { 0.0 }, ink),
        Face::App(_) => icon("widgets", 20.0, 0.0, ink),
    };
    let badge = stack().sized(40.0, 40.0).centered().kid(plate).kid(face.scale(size));

    let (ink, quiet) = if s.on { (c.on_secondary_container, c.on_secondary_container) } else { (c.text, c.text_quiet) };
    let name = if s.armed { format!("Press again to {}", item.name.to_lowercase()) } else { item.name.clone() };
    let ty = Type { size: 16.0, weight: if s.on { DEMI } else { MEDIUM }, ..BODY };
    let mut words = col().fill_w().kid(text(name, ty, if s.armed { c.error } else { ink }).fill_w());
    if !item.subtitle.is_empty() {
        words = words.kid(text(&item.subtitle, SMALL, quiet).fill_w());
    }
    let enter = ui.glide(id.with("enter"), if s.on { 1.0 } else { 0.0 }, m.fast());
    let enter = icon("keyboard_return", 20.0, 0.0, c.on_secondary_container).opacity(enter);
    let inside = row().fill_w().h(58.0).pad([12.0, 0.0, 16.0, 0.0]).gap(14.0).middle().kid(badge).kid(words).kid(enter);
    stack().kid(inside.opacity(pop.clamp(0.0, 1.0)).shift((1.0 - pop) * -24.0, 0.0))
}

// ── Categories, and where one types ─────────────────────────────────────

fn chips(look: &Look, ui: &mut Ui<Act>, id: Id, l: &Launcher) -> El<Act> {
    let (c, m) = (&look.c, &look.m);
    let mut line = row().gap(6.0).id(id.with("all"));
    for (i, k) in CATEGORIES.iter().enumerate() {
        let id = id.with(i);
        let on = l.category == i;
        let r = ui.glide(id.with("r"), if on { 12.0 } else { 18.0 }, m.island());
        let press = ui.glide(id.with("press"), if ui.held(id) { 0.94 } else { 1.0 }, m.fast());
        let bg = if on { c.primary } else if ui.hot(id) { c.surface_container_highest } else { c.surface_container_high };
        let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
        let name = text(k.name, Type { weight: if on { BOLD } else { MEDIUM }, ..BODY }, if on { c.on_primary } else { c.text });
        let sign = icon(k.icon, 18.0, if on { 1.0 } else { 0.0 }, if on { c.on_primary } else { c.primary });
        let chip = row().h(36.0).pad_xy(13.0, 0.0).gap(6.0).middle().round(r).bg(bg).scale(press).soft(id, m.island()).id(id);
        line = line.kid(chip.click(act(Do::Category(i))).kid(sign).kid(name));
    }
    // The chosen one is always in view
    let list = id.with("list");
    if ui.now_at(id.with("last")) != Some(l.category as f32)
        && let (Some(at), Some(all)) = (ui.place(id.with(l.category)), ui.place(id.with("all")))
    {
        ui.reveal(list, at.x - all.x - 24.0, at.right() - all.x + 24.0);
    }
    ui.glide(id.with("last"), l.category as f32, Tween::new(0.0, Curve::Linear));
    scroll(list, Axis::X, line).fill_w().h(36.0)
}

fn field(look: &Look, ui: &mut Ui<Act>, id: Id, l: &Launcher) -> El<Act> {
    let (c, m) = (&look.c, &look.m);
    let rows = l.mode.rows();
    let none = !search(&l.query).is_empty() && found(look, l) == 0;

    let shape = if none {
        Shape::Ghostish
    } else if rows {
        Shape::Cookie6Sided
    } else if !l.query.is_empty() {
        Shape::Cookie9Sided
    } else {
        Shape::SoftBurst
    };
    let (tone, ink) = if none { (c.error_container, c.on_error_container) } else if rows { (c.tertiary, c.surface) } else { (c.primary, c.on_primary) };
    let tone = ui.tint(id.with("lens tone"), tone, m.medium_ms());
    let turn = ui.glide(id.with("lens turn"), l.query.chars().count() as f32 * 24.0, m.island());
    let plate = ui.shape(id.with("lens"), shape, 44.0, tone, m.island()).turn(turn);
    let sign = icon(if none { "search_off" } else if rows { "chevron_right" } else { "search" }, 22.0, 1.0, ink);
    let lens = stack().sized(44.0, 44.0).centered().kid(plate).kid(sign);

    let field = id.with("field");
    if l.shown() {
        ui.focus(field);
    }
    let ty = Type { size: 19.0, ..BODY };
    let words = FieldLook { text: ty, ink: c.text, hint: "Search apps, or > for commands".into(), hint_ink: c.text_quiet.fade(0.7), accent: c.primary };
    let words = input(look, ui, field, &l.query, words, |t| act(Do::Query(t)));

    let mode = id.with("mode");
    let bg = if rows { c.tertiary } else if ui.hot(mode) { c.surface_container_highest } else { c.surface_container };
    let bg = ui.tint(mode.with("bg"), bg, m.fast_ms());
    let r = ui.glide(mode.with("r"), if rows { 12.0 } else { 20.0 }, m.island());
    let other = if rows { l.query.chars().skip(1).collect() } else { format!(">{}", l.query) };
    let (sign, name) = if rows { (c.surface, c.surface) } else { (c.tertiary, c.text) };
    let chip = row().h(40.0).pad_xy(11.0, 0.0).gap(6.0).middle().round(r).bg(bg).id(mode).click(act(Do::Query(other)));
    let chip = chip.kid(text(">", Type { size: 17.0, weight: BLACK, ..BODY }, sign)).kid(text("Commands", Type { weight: DEMI, ..BODY }, name));

    let line = row().fill_w().h(FIELD).pad([8.0, 0.0, 10.0, 0.0]).gap(14.0).middle().round(FIELD / 2.0).bg(c.surface_container_high);
    line.edge(2.0, c.primary.fade(0.5)).kid(lens).kid(words).kid(chip)
}
