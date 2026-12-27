//! What the monitor looks like: `modules/monitor/MonitorWindow.qml`

use super::{Do, Monitor, Past, Sort, act, percent, remarks};
use crate::act::Act;
use crate::app::{Look, Shape};
use crate::bar::snowflake;
use crate::services::apps;
use crate::services::system::{Proc, Stats, bytes, duration, rate};
use crate::theme::{BODY, SMALL};
use crate::widgets::input;
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{Axis, El, FieldLook, Ui, col, draw, filler, flow, icon, image, row, scroll, space, stack, text};
use najm_ui::images::Fit;
use najm_ui::paint::{Color, Rect};
use najm_ui::text::{BOLD, DEMI, Face, MEDIUM, Type};

const LARGE: Type = Type { size: 16.0, ..BODY };
const NUMBER: Type = Type { tabular: true, ..SMALL };
const TINY: Type = Type { size: 11.0, ..BODY };
const GAP: f32 = 14.0;

pub fn view(look: &Look, ui: &mut Ui<Act>) -> El<Act> {
    let (c, m, id) = (&look.c, &look.s.monitor, Id::new("monitor"));
    let turn = ui.cycle(30_000.0) * 360.0;
    let size = ui.size;
    let room = (size.0 - 220.0 - GAP * 3.0 - 36.0, size.1 - GAP * 2.0 - 36.0);
    let page = match (&m.now, m.page) {
        (None, _) => reading(look, ui, id, turn),
        (Some(s), 0) => overview(look, ui, id, m, s, room),
        (Some(_), 1) => processes(look, ui, id, m, room, turn),
        (Some(s), _) => resources(look, m, s),
    };
    let page = stack().fill_w().fill_h().pad_all(18.0).round(30.0).clip().bg(c.surface_container_low).kid(page.fill_w().fill_h());
    row().sized(size.0, size.1).pad_all(GAP).gap(GAP).bg(c.surface).kid(rail(look, ui, id, m, turn).w(220.0).fill_h()).kid(page)
}

fn reading(look: &Look, ui: &mut Ui<Act>, id: Id, turn: f32) -> El<Act> {
    let plate = ui.shape(id.with("wait"), Shape::SoftBurst, 80.0, look.c.primary_container, look.m.island()).turn(turn * 4.0);
    stack().centered().kid(col().gap(12.0).middle().kid(plate).kid(text("Reading the system…", BODY, look.c.text_quiet)))
}

fn load_ink(look: &Look, percent: f32) -> Color {
    if percent > 85.0 { look.c.error } else if percent > 60.0 { look.c.tertiary } else { look.c.primary }
}
fn heat_ink(look: &Look, degrees: f32) -> Color {
    if degrees >= 85.0 { look.c.error } else if degrees >= 70.0 { look.c.tertiary } else { look.c.primary }
}

// ── On the left ─────────────────────────────────────────────────────────

fn rail(look: &Look, ui: &mut Ui<Act>, id: Id, m: &Monitor, turn: f32) -> El<Act> {
    let (c, t) = (&look.c, &look.m);
    let now = m.now.as_deref();
    let busy = now.map_or(0.0, |s| s.cpu.total);
    let tone = ui.tint(id.with("sign"), load_ink(look, busy), 800.0);
    let plate = ui.shape(id.with("plate"), Shape::Cookie9Sided, 52.0, tone, t.island()).turn(turn);
    let sign = stack().sized(52.0, 52.0).centered().kid(plate).kid(icon("monitor_heart", 26.0, 1.0, c.surface));
    let up = now.map_or("starting…".into(), |s| format!("up {}", duration(s.uptime)));
    let name = col().kid(text("Monitor", Type { size: 20.0, weight: BOLD, ..BODY }, c.text)).kid(text(up, SMALL, c.text_quiet));
    let mut all = col().gap(6.0).kid(row().gap(12.0).middle().pad([0.0, 0.0, 0.0, 14.0]).kid(sign).kid(name));

    for (i, (title, sign, shape)) in [("Overview", "dashboard", Shape::Cookie9Sided), ("Processes", "list_alt", Shape::Pill), ("Resources", "monitoring", Shape::SoftBurst)].into_iter().enumerate() {
        let (id, on) = (id.with(("page", i)), m.page == i);
        let r = ui.glide(id.with("r"), if on { 27.0 } else { 16.0 }, t.island());
        let bg = if on { c.secondary_container } else if ui.hot(id) { c.surface_container_high } else { c.surface_container };
        let bg = ui.tint(id.with("bg"), bg, t.fast_ms());
        let (tone, ink, words) = if on { (c.primary_container, c.on_primary_container, c.on_secondary_container) } else { (c.surface_container_high, c.primary, c.text) };
        let plate = ui.shape(id.with("shape"), if on { shape } else { Shape::Circle }, 38.0, tone, t.island());
        let sign = stack().sized(38.0, 38.0).centered().kid(plate).kid(icon(sign, 20.0, if on { 1.0 } else { 0.0 }, ink));
        let title = text(title, Type { size: 15.0, weight: if on { DEMI } else { MEDIUM }, ..BODY }, words).fill_w();
        let line = row().fill_w().h(54.0).pad([8.0, 0.0, 14.0, 0.0]).gap(12.0).middle().round(r).bg(bg).id(id).click(act(Do::Page(i)));
        all = all.kid(line.kid(sign).kid(title).kid(text((i + 1).to_string(), SMALL, c.text_quiet.fade(0.6))));
    }

    let mut glance = col().fill_w().pad([14.0, 14.0, 14.0, 10.0]).gap(8.0).round(22.0).bg(c.surface_container);
    let mem = now.map_or((0.0, 0.0), |s| (percent(s.mem.used, s.mem.total), s.mem.used));
    let mut minis = vec![("CPU", busy, format!("{busy:.0}%")), ("Memory", mem.0, bytes(mem.1))];
    minis.extend(now.and_then(|s| s.gpu.as_ref()).map(|g| ("GPU", g.busy, format!("{:.0}%", g.busy))));
    for (name, value, words) in minis {
        let k = ui.glide(id.with(("mini", name)), (value / 100.0).clamp(0.0, 1.0), Tween::new(500.0, Curve::Linear));
        let words = row().w(62.0).kid(filler()).kid(text(words, NUMBER, c.text));
        glance = glance.kid(row().fill_w().gap(8.0).middle().kid(text(name, SMALL, c.text_quiet).w(56.0)).kid(track(k, 6.0, load_ink(look, value), c.surface_container_highest)).kid(words));
    }
    let mut every = row().fill_w().gap(4.0).middle().kid(text("Every", SMALL, c.text_quiet).pad([0.0, 0.0, 4.0, 0.0]));
    for ms in [500, 1000, 2000] {
        let (id, on) = (id.with(("every", ms)), m.every == ms);
        let bg = if on { c.primary } else if ui.hot(id) { c.surface_container_highest } else { c.surface_container_high };
        let bg = ui.tint(id.with("bg"), bg, t.fast_ms());
        let words = text(format!("{} s", ms as f32 / 1000.0), Type { weight: DEMI, ..SMALL }, if on { c.on_primary } else { c.text });
        every = every.kid(row().fill_w().h(30.0).centered().round(if on { 10.0 } else { 15.0 }).bg(bg).id(id).click(act(Do::Every(ms))).kid(words));
    }
    all.kid(space(1.0, 0.0).fill_h()).kid(glance).kid(every)
}

// ── Pieces ──────────────────────────────────────────────────────────────

/// A line that is full up to `k`
fn track(k: f32, h: f32, tint: Color, back: Color) -> El<Act> {
    let full = move |p: &mut najm_ui::paint::Painter, r: Rect| {
        let w = r.w * k.clamp(0.0, 1.0);
        p.boxed(Rect::new(r.x, r.y, w, r.h), [(r.h / 2.0).min(w / 2.0); 4], tint, None);
    };
    stack().fill_w().h(h).round(h / 2.0).bg(back).kid(draw(full).fill_w().h(h))
}

fn card(look: &Look, sign: &'static str, title: &str, note: impl Into<String>) -> El<Act> {
    let c = &look.c;
    let plate = stack().sized(34.0, 34.0).round(12.0).bg(c.primary_container).centered().kid(icon(sign, 18.0, 1.0, c.on_primary_container));
    let title = text(title, Type { weight: BOLD, ..LARGE }, c.text);
    let note = text(note, SMALL, c.text_quiet);
    col().fill_w().fill_h().pad_all(16.0).gap(10.0).round(26.0).bg(c.surface_container).kid(row().fill_w().gap(10.0).middle().kid(plate).kid(title).kid(filler()).kid(note))
}

/// Three quarters of a circle
fn ring(look: &Look, ui: &mut Ui<Act>, id: Id, value: f32, color: Color, words: String, label: String) -> El<Act> {
    let c = &look.c;
    let k = ui.glide(id, value, Tween::new(600.0, Curve::OutCubic)) / 100.0;
    let back = c.surface_container_highest;
    let arc = move |p: &mut najm_ui::paint::Painter, r: Rect| {
        let ((x, y), radius) = (r.centre(), r.w / 2.0 - 6.0);
        let line = |k: f32| -> Vec<(f32, f32)> {
            let steps = (72.0 * k).ceil().max(2.0);
            let at = |i: f32| std::f32::consts::PI * (0.75 + 1.5 * k * i / steps);
            (0..=steps as usize).map(|i| at(i as f32).sin_cos()).map(|(s, c)| (x + c * radius, y + s * radius)).collect()
        };
        p.stroke(&line(1.0), 12.0, back);
        p.stroke(&line(k.clamp(0.005, 1.0)), 12.0, color);
    };
    let words = col().middle().kid(text(words, Type { size: 28.0, weight: BOLD, tabular: true, ..BODY }, c.text)).kid(text(label, SMALL, c.text_quiet));
    stack().sized(132.0, 132.0).centered().kid(draw(arc).sized(132.0, 132.0)).kid(words)
}

/// Lines that come in from the right, `slots` numbers wide
struct Graph<'a> {
    lines: [Option<(&'a Past, Color)>; 2],
    /// What reaches the top; the highest there is if it is 0
    top: f32,
    slots: usize,
    grid: bool,
}
impl Graph<'_> {
    fn build(self, look: &Look) -> El<Act> {
        let lines: Vec<(Vec<f32>, Color)> = self.lines.into_iter().flatten().map(|(p, c)| (p.all(), c)).collect();
        let highest = lines.iter().flat_map(|l| &l.0).fold(1.0f32, |a, v| a.max(*v)) * 1.15;
        let (top, slots, grid) = (if self.top > 0.0 { self.top } else { highest }, self.slots, self.grid.then_some(look.c.outline_quiet.alpha(0.35)));
        let paint = move |p: &mut najm_ui::paint::Painter, r: Rect| {
            for (i, ink) in grid.iter().flat_map(|g| [1.0, 2.0, 3.0].map(|i| (i, *g))) {
                p.boxed(Rect::new(r.x, r.y + (r.h * i / 4.0).round(), r.w, 1.0), [0.0; 4], ink, None);
            }
            for (i, (values, color)) in lines.iter().enumerate() {
                let step = r.w / (slots - 1) as f32;
                let seen = &values[values.len().saturating_sub(slots)..];
                let at = |(i, v): (usize, &f32)| (r.right() - (seen.len() - 1 - i) as f32 * step, r.y + r.h - (v / top).min(1.0) * (r.h - 2.0) - 1.0);
                let line: Vec<(f32, f32)> = seen.iter().enumerate().map(at).collect();
                if line.len() < 2 {
                    continue;
                }
                if i == 0 {
                    p.under(&line, r.bottom(), |y| color.alpha(0.45 - 0.42 * (y - r.y) / r.h));
                }
                p.stroke(&line, 2.0, *color);
            }
        };
        stack().fill_w().fill_h().clip().kid(draw(paint).fill_w().fill_h())
    }
}
fn graph(past: &Past, color: Color) -> Graph<'_> {
    Graph { lines: [Some((past, color)), None], top: 100.0, slots: 120, grid: true }
}

/// What it is on the left, how much on the right, and a line that shows it
fn bar(look: &Look, ui: &mut Ui<Act>, id: Id, label: &str, value: f32, words: String, tint: Color) -> El<Act> {
    let c = &look.c;
    let k = ui.glide(id, (value / 100.0).clamp(0.0, 1.0), Tween::new(500.0, Curve::OutCubic));
    let line = row().fill_w().gap(5.0).kid(text(label, SMALL, c.text).fill_w()).kid(text(words, NUMBER, c.text_quiet));
    col().fill_w().gap(4.0).kid(line).kid(track(k, 10.0, tint, c.surface_container_highest))
}

fn legend(look: &Look, all: [(&str, Color); 2]) -> El<Act> {
    row().gap(14.0).kids(all.map(|(name, tint)| row().gap(6.0).middle().kid(space(12.0, 4.0).round(2.0).bg(tint)).kid(text(name, SMALL, look.c.text_quiet))))
}

struct Chip<'a> {
    text: &'a str,
    icon: Option<&'static str>,
    on: bool,
    danger: bool,
}
impl Chip<'_> {
    fn build(self, look: &Look, ui: &mut Ui<Act>, id: Id, d: Do) -> El<Act> {
        let (c, m, hot) = (&look.c, &look.m, ui.hot(id));
        let bg = match (self.on, self.danger, hot) {
            (true, ..) => c.secondary_container,
            (_, true, true) => c.error_container,
            (_, _, true) => c.surface_container_highest,
            _ => c.surface_container_high,
        };
        let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
        let r = ui.glide(id.with("r"), if self.on { 14.0 } else { 20.0 }, m.island());
        let ink = if self.danger { c.error } else if self.on { c.on_secondary_container } else { c.text };
        let sign = self.icon.map(|i| icon(i, 17.0, 0.0, ink));
        row().h(40.0).pad_xy(13.0, 0.0).gap(6.0).centered().round(r).bg(bg).id(id).click(act(d)).kids(sign).kid(text(self.text, Type { weight: DEMI, ..BODY }, ink))
    }
}

/// The app's own picture, if this is an app
fn face(look: &Look, name: &str, size: f32) -> Option<El<Act>> {
    let app = apps::of_class(look.s.launcher.apps(), name)?;
    Some(image(look.s.icons.find(&app.icon)?, Fit::Contain).sized(size, size))
}

fn process(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Proc, small: bool, (group, on): (bool, bool)) -> El<Act> {
    let (c, hot) = (&look.c, ui.hot(id));
    let bg = if on { c.secondary_container } else { c.surface_container_high.fade(if hot { 1.0 } else { 0.0 }) };
    let bg = ui.tint(id.with("bg"), bg, look.m.fast_ms());
    let size = if small { 30.0 } else { 38.0 };
    let own = face(look, &p.name, (size * 0.62f32).round()).unwrap_or_else(|| icon("terminal", 16.0, 0.0, c.text_quiet));
    let plate = stack().sized(size, size).round(size / 2.0).bg(c.surface_container_highest).centered().kid(own);

    let name = if group && p.count > 1 { format!("{}  ×{}", p.name, p.count) } else { p.name.clone() };
    let mut words = col().fill_w().kid(text(name, Type { weight: DEMI, ..BODY }, if on { c.on_secondary_container } else { c.text }).fill_w());
    if !small {
        let who = if group { p.user.clone() } else { format!("{} · {}", p.pid, p.user) };
        words = words.kid(text(who + if p.state == "T" { " · paused" } else { "" }, TINY, c.text_quiet).fill_w());
    }
    let right = |w: f32, words: String| row().w(w).kid(filler()).kid(text(words, NUMBER, c.text));
    let busy = row().w(if small { 110.0 } else { 150.0 }).gap(8.0).middle().kid(track(p.cpu / 100.0, 6.0, load_ink(look, p.cpu), c.surface_container_highest)).kid(right(48.0, format!("{:.1}%", p.cpu)));
    let edge = if hot && !on { c.primary.alpha(0.35) } else { Color::CLEAR };
    let line = row().fill_w().h(if small { 42.0 } else { 52.0 }).pad([10.0, 0.0, 16.0, 0.0]).gap(12.0).middle().round(if small { 14.0 } else { 18.0 }).bg(bg).edge(1.0, edge).id(id);
    line.kid(plate).kid(words).kid(busy).kid(right(if small { 80.0 } else { 110.0 }, bytes(p.mem)))
}

// ── Overview ────────────────────────────────────────────────────────────

fn header(look: &Look, m: &Monitor, s: &Stats) -> El<Act> {
    let c = &look.c;
    let about = [s.os.clone(), format!("kernel {}", s.kernel), format!("up {}", duration(s.uptime))].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("  ·  ");
    let name = col().gap(1.0).kid(text(&s.host, Type { size: 18.0, weight: BOLD, ..BODY }, c.text)).kid(text(about, SMALL, c.text_quiet));
    let mut line = row().fill_w().gap(16.0).middle().kid(snowflake(40.0)).kid(name).kid(filler());

    let big = Type { weight: DEMI, tabular: true, ..LARGE };
    let heat = [("CPU", s.cpu.temp), ("GPU", s.gpu.as_ref().and_then(|g| g.temp)), ("Disk", s.disk_temp)];
    for ((name, now), most) in heat.into_iter().zip(m.past.most) {
        let Some(t) = now.filter(|t| *t > 0.0) else { continue };
        let ink = heat_ink(look, t);
        let top = row().gap(4.0).middle().kid(icon("thermostat", 16.0, 0.0, ink)).kid(text(format!("{t:.0}°"), big, ink));
        line = line.kid(col().kid(top).kid(text(format!("{name} · max {most:.0}°"), TINY, c.text_quiet)));
    }
    line = line.kid(space(1.0, 36.0).bg(c.outline_quiet));
    for (name, load) in ["1 min", "5 min", "15 min"].into_iter().zip(&s.load) {
        let ink = load_ink(look, 100.0 * load / s.cpu.count.max(1.0));
        line = line.kid(col().kid(text(format!("{load:.2}"), big, ink)).kid(text(format!("load {name}"), TINY, c.text_quiet)));
    }

    let chip = |sign, words: String, bg, sign_ink, ink| {
        let words = text(words, Type { weight: DEMI, ..SMALL }, ink);
        row().h(30.0).pad_xy(11.0, 0.0).gap(6.0).middle().round(15.0).bg(bg).kid(icon(sign, 16.0, 1.0, sign_ink)).kid(words)
    };
    let mut health = flow().fill_w().gap(6.0);
    let all = remarks(s);
    if all.is_empty() {
        health = health.kid(chip("verified", "All good: nothing hot, full or overloaded".into(), c.primary.alpha(0.14), c.primary, c.primary));
    }
    for r in all {
        let (bg, sign, ink) = if r.bad { (c.error_container, c.on_error_container, c.on_error_container) } else { (c.tertiary.alpha(0.18), c.tertiary, c.text) };
        health = health.kid(chip(r.icon, r.text, bg, sign, ink));
    }
    col().fill_w().pad_xy(20.0, 14.0).gap(12.0).round(24.0).bg(c.surface_container).kid(line).kid(health)
}

fn overview(look: &Look, ui: &mut Ui<Act>, id: Id, m: &Monitor, s: &Stats, (_, h): (f32, f32)) -> El<Act> {
    let c = &look.c;
    const CARDS: f32 = 270.0;
    let quiet = |s: String| text(s, SMALL, c.text_quiet).fill_w();
    let small = |lines, top| Graph { lines, top, slots: 60, grid: false }.build(look);

    let heat = format!("{:.0} °C", s.cpu.temp.unwrap_or(0.0));
    let ink = load_ink(look, s.cpu.total);
    let cpu = card(look, "memory", "CPU", format!("{:.2} GHz", s.cpu.freq / 1000.0)).kid(ring(look, ui, id.with("cpu"), s.cpu.total, ink, format!("{:.0}%", s.cpu.total), heat));
    let cpu = cpu.kid(small([Some((&m.past.cpu, ink)), None], 100.0)).kid(quiet(s.cpu.name.clone()));

    let used = percent(s.mem.used, s.mem.total);
    // one digit even above ten: it is the number to look at
    let words = bytes(s.mem.used);
    let mut mem = card(look, "memory_alt", "Memory", bytes(s.mem.total)).gap(8.0).kid(ring(look, ui, id.with("mem"), used, c.secondary, words, format!("{used:.0}% used")));
    mem = mem.kid(bar(look, ui, id.with("cached"), "Cached", percent(s.mem.cached, s.mem.total), bytes(s.mem.cached), c.tertiary));
    if s.mem.swap_total > 0.0 {
        let words = format!("{} / {}", bytes(s.mem.swap_used), bytes(s.mem.swap_total));
        mem = mem.kid(bar(look, ui, id.with("swap"), "Swap", percent(s.mem.swap_used, s.mem.swap_total), words, c.error));
    }

    let gpu = match &s.gpu {
        None => card(look, "developer_board", "Graphics", "not found"),
        Some(g) => {
            let mut all = card(look, "developer_board", "Graphics", format!("{:.0} °C", g.temp.unwrap_or(0.0)));
            all = all.kid(ring(look, ui, id.with("gpu"), g.busy, c.tertiary, format!("{:.0}%", g.busy), "busy".into()));
            if let (Some(total), used) = (g.vram_total.filter(|t| *t > 0.0), g.vram_used.unwrap_or(0.0)) {
                all = all.kid(bar(look, ui, id.with("vram"), "Video memory", percent(used, total), format!("{} / {}", bytes(used), bytes(total)), c.tertiary));
            }
            all
        }
    };

    let speed = |sign, label, words: String, tint| {
        let top = row().gap(4.0).middle().kid(icon(sign, 16.0, 0.0, tint)).kid(text(label, SMALL, c.text_quiet));
        col().kid(top).kid(text(words, Type { size: 20.0, weight: BOLD, tabular: true, ..BODY }, c.text))
    };
    let net = card(look, if s.net.iface.starts_with('w') { "wifi" } else { "lan" }, "Network", &s.net.iface);
    let net = net.kid(row().gap(16.0).kid(speed("south", "Down", rate(s.net.rx), c.primary)).kid(speed("north", "Up", rate(s.net.tx), c.tertiary)));
    let net = net.kid(small([Some((&m.past.down, c.primary)), Some((&m.past.up, c.tertiary))], 0.0));
    let net = net.kid(quiet(format!("Since start  ↓ {}   ↑ {}", bytes(s.net.rx_total), bytes(s.net.tx_total))));

    // What is below gets the rest of the window, or as much as it needs
    let head = header(look, m, s);
    let top = 110.0 + CARDS + GAP * 2.0;
    let disks_need = 32.0 + 44.0 + s.disks.len() as f32 * 39.0;
    let rest = (h - top).max(disks_need + GAP + 190.0);
    let low = (rest - GAP) / 2.0;
    let disks_h = disks_need.max(low);

    let load: Vec<String> = s.load.iter().map(|l| format!("{l:.2}")).collect();
    let mut cores = card(look, "grid_view", "Cores", format!("{:.0} threads · load {}", s.cpu.count, load.join("  ")));
    let columns = s.cpu.cores.len().div_ceil(2).max(1);
    let mut lines = col().fill_w().fill_h().gap(8.0);
    for (r, line) in s.cpu.cores.chunks(columns).enumerate() {
        let mut cells = row().fill_w().fill_h().gap(8.0);
        for (k, v) in line.iter().enumerate() {
            let n = r * columns + k;
            let level = ui.glide(id.with(("core", n)), *v, Tween::new(500.0, Curve::OutCubic));
            let tint = load_ink(look, *v).alpha(0.30 + v / 200.0);
            let fill = move |p: &mut najm_ui::paint::Painter, r: Rect| {
                let most = r.h - 6.0;
                let high = (most * level / 100.0).max(if level > 0.5 { 6.0 } else { 0.0 }).min(most);
                p.boxed(Rect::new(r.x + 3.0, r.bottom() - 3.0 - high, r.w - 6.0, high), [13.0f32.min(high / 2.0); 4], tint, None);
            };
            let words = col().middle().kid(text(format!("{v:.0}%"), Type { weight: BOLD, tabular: true, ..BODY }, c.text)).kid(text(format!("core {n}"), Type { size: 10.0, ..BODY }, c.text_quiet));
            let cell = stack().fill_w().fill_h().round(16.0).bg(c.surface_container_high).centered();
            cells = cells.kid(cell.kid(draw(fill).fill_w().fill_h()).kid(words));
        }
        lines = lines.kid(cells);
    }
    cores = cores.kid(lines);

    let mut note = format!("read {} · write {}", rate(s.io.read), rate(s.io.write));
    if let Some(t) = s.disk_temp {
        note += &format!(" · {t:.0} °C");
    }
    let mut disks = card(look, "hard_drive", "Disks", note);
    for d in &s.disks {
        let full = percent(d.used, d.total);
        let name = format!("{}   {}", d.mount, d.dev.trim_start_matches("/dev/"));
        let tint = if full > 90.0 { c.error } else { c.primary };
        disks = disks.kid(bar(look, ui, id.with(("disk", &d.mount)), &name, full, format!("{} / {}", bytes(d.used), bytes(d.total)), tint));
    }

    let mut top_ones = card(look, "local_fire_department", "Busiest now", format!("{} processes · {} threads", s.tasks, s.threads));
    let fit = ((rest - 32.0 - 34.0 - 50.0) / 52.0).max(1.0) as usize;
    for p in s.procs.iter().take(fit.min(8)) {
        top_ones = top_ones.kid(process(look, ui, id.with(("busy", p.pid)), p, true, (false, false)).click(act(Do::Inspect(p.pid))));
    }
    let all = id.with("all");
    let bg = ui.tint(all.with("bg"), if ui.hot(all) { c.primary_container } else { c.surface_container_high }, look.m.fast_ms());
    let ink = ui.tint(all.with("ink"), if ui.hot(all) { c.on_primary_container } else { c.text }, look.m.fast_ms());
    let more = row().fill_w().h(40.0).centered().round(20.0).bg(bg).id(all).click(act(Do::Page(1))).kid(text("All processes  →", Type { weight: DEMI, ..BODY }, ink));
    top_ones = top_ones.kid(space(1.0, 0.0).fill_h()).kid(more);

    let cards = row().fill_w().h(CARDS).gap(GAP).kids([cpu, mem, gpu, net]);
    let left = col().fill_w().fill_h().gap(GAP).kid(cores.fill_h()).kid(disks.h(disks_h));
    let page = col().fill_w().gap(GAP).kid(head).kid(cards).kid(row().fill_w().h(rest).gap(GAP).kid(left).kid(top_ones));
    scroll(id.with("overview"), Axis::Y, page).link_ink(c.outline)
}

// ── Processes ───────────────────────────────────────────────────────────

fn processes(look: &Look, ui: &mut Ui<Act>, id: Id, m: &Monitor, (_, h): (f32, f32), turn: f32) -> El<Act> {
    let c = &look.c;
    let field = id.with("search");
    if m.searching {
        ui.focus(field);
    }
    let ty = FieldLook { text: BODY, ink: c.text, hint: "Name, command, PID or user".into(), hint_ink: c.text_quiet, accent: c.primary };
    let line = input(look, ui, field, &m.query, ty, |t| act(Do::Query(t)));
    let search = row().fill_w().h(46.0).pad([16.0, 0.0, 10.0, 0.0]).gap(5.0).middle().round(23.0).bg(c.surface_container_high);
    let search = search.kid(icon("search", 20.0, 0.0, c.primary)).kid(line).kid(text(m.rows.len().to_string(), SMALL, c.text_quiet));
    let mut top = row().fill_w().gap(8.0).middle().kid(search);
    for (sort, name) in [(Sort::Cpu, "CPU"), (Sort::Memory, "Memory"), (Sort::Name, "Name"), (Sort::Pid, "PID")] {
        top = top.kid(Chip { text: name, icon: None, on: m.sort == sort, danger: false }.build(look, ui, id.with(("sort", sort)), Do::Sort(sort)));
    }
    top = top.kid(Chip { text: "By app", icon: Some("stacks"), on: m.grouped, danger: false }.build(look, ui, id.with("group"), Do::Group));

    let word = |s: &str| text(s, SMALL, c.text_quiet);
    let names = row().fill_w().pad([62.0, 0.0, 16.0, 0.0]).gap(5.0).kid(word(if m.grouped { "App" } else { "Process" }).fill_w()).kid(word("CPU").w(150.0)).kid(word("Memory").w(110.0));

    const STEP: f32 = 56.0;
    let view = id.with("list");
    let from = ui.scrolled(view);
    let mut rows = stack().fill_w().h((m.rows.len() as f32 * STEP).max(1.0));
    let (first, last) = (((from - 100.0) / STEP).max(0.0) as usize, ((from + h) / STEP) as usize + 1);
    for (i, p) in m.rows.iter().enumerate().take(last).skip(first) {
        let on = !m.grouped && m.selected == Some(p.pid);
        let row = process(look, ui, id.with(("row", p.pid)), p, false, (m.grouped, on));
        rows = rows.kid(row.click(act(Do::Select(p.pid))).float((0.0, 0.0), (0.0, i as f32 * STEP)));
    }
    let list = scroll(view, Axis::Y, rows).fill_w().fill_h().link_ink(c.outline);
    let list = stack().fill_w().fill_h().id(id.with("over")).enter(act(Do::Hold(true))).leave(act(Do::Hold(false))).kid(list);
    let left = col().fill_w().fill_h().gap(10.0).kid(top).kid(names).kid(list);
    row().gap(GAP).kid(left).kids(m.chosen().map(|p| chosen(look, ui, id, m, p, turn).w(300.0).fill_h()))
}

fn chosen(look: &Look, ui: &mut Ui<Act>, id: Id, m: &Monitor, p: &Proc, turn: f32) -> El<Act> {
    let c = &look.c;
    let plate = ui.shape(id.with("chosen"), Shape::Cookie6Sided, 52.0, c.primary_container, look.m.island()).turn(turn);
    let own = face(look, &p.name, 30.0).unwrap_or_else(|| icon("terminal", 24.0, 0.0, c.on_primary_container));
    let name = col().fill_w().kid(text(&p.name, Type { size: 18.0, weight: BOLD, ..BODY }, c.text).fill_w()).kid(text(format!("PID {} · {}", p.pid, p.user), SMALL, c.text_quiet));
    let head = row().fill_w().gap(12.0).middle().kid(stack().sized(52.0, 52.0).centered().kid(plate).kid(own)).kid(name);

    let state = match p.state.as_str() {
        "R" => "Running",
        "S" => "Sleeping",
        "D" => "Waiting on disk",
        "Z" => "Zombie",
        "T" => "Stopped",
        "I" => "Idle",
        other => other,
    };
    let started = jiff::Timestamp::from_second(p.start as i64).map(|t| t.to_zoned(jiff::tz::TimeZone::system()).strftime("%a %H:%M").to_string()).unwrap_or_default();
    let fact = |name: &str, value: String| col().fill_w().kid(text(name, Type { size: 10.0, ..BODY }, c.text_quiet)).kid(text(value, Type { weight: DEMI, ..SMALL }, c.text));
    let facts = col().fill_w().gap(4.0);
    let facts = facts.kid(row().fill_w().gap(12.0).kid(fact("State", state.into())).kid(fact("Threads", p.threads.to_string())));
    let facts = facts.kid(row().fill_w().gap(12.0).kid(fact("Parent", p.ppid.to_string())).kid(fact("Started", started)));

    let command = if p.cmd.is_empty() { "(none)" } else { &p.cmd };
    let command = text(command, Type { face: Face::Mono, lines: 0, ..SMALL }, c.text).w(244.0);
    let command = scroll(id.with(("command", p.pid)), Axis::Y, command).fill_w().fill_h().link_ink(c.outline);
    let paused = p.state == "T";
    let button = |ui: &mut Ui<Act>, text, sign, danger, d| Chip { text, icon: Some(sign), on: false, danger }.build(look, ui, id.with(("do", sign)), d).pad_xy(6.0, 0.0).fill_w();
    let (word, sign) = if paused { ("Resume", "play_circle") } else { ("Pause", "pause_circle") };
    let buttons = row().fill_w().gap(8.0);
    let buttons = buttons.kid(button(ui, word, sign, false, Do::Pause)).kid(button(ui, "End", "stop_circle", false, Do::End));
    let buttons = buttons.kid(button(ui, if m.armed { "Sure?" } else { "Kill" }, "dangerous", true, Do::Kill));

    let all = col().pad_all(18.0).gap(12.0).round(26.0).bg(c.surface_container).kid(head);
    let all = all.kid(bar(look, ui, id.with(("own cpu", p.pid)), "CPU", p.cpu, format!("{:.1}%", p.cpu), load_ink(look, p.cpu)));
    let all = all.kid(bar(look, ui, id.with(("own mem", p.pid)), "Memory", p.mem_pct * 4.0, format!("{} · {:.1}%", bytes(p.mem), p.mem_pct), c.secondary));
    let all = all.kid(facts).kid(text("Command", SMALL, c.text_quiet));
    all.kid(stack().fill_w().fill_h().pad_all(10.0).round(14.0).bg(c.surface_container_high).kid(command)).kid(buttons)
}

// ── Resources ───────────────────────────────────────────────────────────

fn resources(look: &Look, m: &Monitor, s: &Stats) -> El<Act> {
    let (c, past) = (&look.c, &m.past);
    let mut cores = col().fill_w().gap(4.0);
    for line in past.cores.chunks(6) {
        let cell = |p: &Past| {
            let g = Graph { lines: [Some((p, c.secondary)), None], top: 100.0, slots: 60, grid: false }.build(look);
            stack().fill_w().h(30.0).round(8.0).clip().bg(c.surface_container_high).kid(g)
        };
        cores = cores.kid(row().fill_w().gap(4.0).kids(line.iter().map(cell)).kids((line.len()..6).map(|_| space(0.0, 30.0).fill_w())));
    }
    let cpu = card(look, "memory", "CPU", format!("{:.0}% · {:.2} GHz", s.cpu.total, s.cpu.freq / 1000.0)).kid(graph(&past.cpu, c.primary).build(look)).kid(cores);

    let two = |a, b, top| Graph { lines: [Some(a), Some(b)], top, slots: 120, grid: true }.build(look);
    let mem = card(look, "memory_alt", "Memory & swap", format!("{} of {}", bytes(s.mem.used), bytes(s.mem.total)));
    let mem = mem.kid(two((&past.mem, c.secondary), (&past.swap, c.error), 100.0)).kid(legend(look, [("Memory", c.secondary), ("Swap", c.error)]));

    let gpu = s.gpu.as_ref();
    let graphics = card(look, "developer_board", "Graphics", format!("{:.0}% busy", gpu.map_or(0.0, |g| g.busy))).kid(graph(&past.gpu, c.tertiary).build(look));

    let mut note = format!("CPU {:.0} °C", s.cpu.temp.unwrap_or(0.0));
    for (name, t) in [("GPU", gpu.and_then(|g| g.temp)), ("disk", s.disk_temp)] {
        if let Some(t) = t.filter(|t| *t > 0.0) {
            note += &format!(" · {name} {t:.0} °C");
        }
    }
    let heat = card(look, "thermostat", "Temperature", note).kid(graph(&past.temp, c.error).build(look));

    let net = card(look, "swap_vert", "Network", format!("↓ {}  ↑ {}", rate(s.net.rx), rate(s.net.tx)));
    let net = net.kid(two((&past.down, c.primary), (&past.up, c.tertiary), 0.0)).kid(legend(look, [("Down", c.primary), ("Up", c.tertiary)]));
    let disk = card(look, "hard_drive", "Disk activity", format!("read {} · write {}", rate(s.io.read), rate(s.io.write)));
    let disk = disk.kid(two((&past.read, c.secondary), (&past.write, c.tertiary), 0.0)).kid(legend(look, [("Read", c.secondary), ("Write", c.tertiary)]));

    let pair = |a, b| row().fill_w().fill_h().gap(GAP).kid(a).kid(b);
    col().gap(GAP).kid(pair(cpu, mem)).kid(pair(graphics, heat)).kid(pair(net, disk))
}
