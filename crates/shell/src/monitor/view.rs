use super::chart::{band_ink, chart, rest_ink, seconds, spark, system_ink, top};
use super::who::{Group, SERVICES};
use super::{Do, Moment, Monitor, Topic, Use, act, percent, share, warning};
use crate::act::Act;
use crate::app::{Look, Shape};
use crate::services::system::{Proc, Stats, bytes, duration, rate};
use crate::theme::{BODY, SMALL};
use crate::widgets::input;
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{Axis, El, FieldLook, Ui, col, draw, filler, icon, image, row, scroll, space, stack, text};
use najm_ui::images::Fit;
use najm_ui::paint::{Color, Painter, Rect};
use najm_ui::text::{BOLD, DEMI, Face, MEDIUM, Type};
use std::sync::Arc;

const NUMBER: Type = Type { tabular: true, weight: MEDIUM, ..BODY };
const TINY: Type = Type { size: 11.0, ..BODY };
const GAP: f32 = 10.0;
const ROW: f32 = 52.0;
const PROC: f32 = 30.0;
const PROCS: usize = 6;
const COLUMNS: [(Topic, &str, f32); 4] = [(Topic::Cpu, "CPU", 76.0), (Topic::Memory, "Memory", 92.0), (Topic::Graphics, "Graphics", 92.0), (Topic::Disk, "Disk", 96.0)];

fn columns(m: &Monitor) -> impl Iterator<Item = (Topic, &'static str, f32)> + use<> {
    let card = m.now.as_ref().is_some_and(|s| s.gpu.is_some());
    COLUMNS.into_iter().filter(move |c| card || c.0 != Topic::Graphics)
}

pub fn view(look: &Look, ui: &mut Ui<Act>) -> El<Act> {
    let (c, m, id, (w, h)) = (&look.c, &look.s.monitor, Id::new("monitor"), ui.size);
    let page = col().sized(w, h).pad_all(14.0).gap(GAP).bg(c.surface);
    let Some(s) = &m.now else {
        let plate = ui.shape(id.with("wait"), Shape::SoftBurst, 72.0, c.primary_container, look.m.island());
        let turn = ui.cycle(6000.0) * 360.0;
        return page.centered().kid(plate.turn(turn));
    };
    let tall = (h * 0.36).clamp(232.0, 380.0);
    let (graph, back) = chart(look, ui, id.with("chart"), m);
    let hero = hero(look, ui, id, m, s, graph, back);
    page.kid(tiles(look, ui, id, m, s, w - 28.0)).kid(hero.h(tall)).kid(apps(look, ui, id, m, s, back, h - tall))
}

fn brief(t: Topic, s: &Stats) -> (&'static str, String, String) {
    let heat = |v: Option<f32>| v.filter(|t| *t > 0.0).map(|t| format!("{t:.0}°"));
    let free = |d: &crate::services::system::Disk| format!("{} free", bytes(d.total - d.used));
    match t {
        Topic::Cpu => ("memory", format!("{:.0}%", s.cpu.total), heat(s.cpu.temp).unwrap_or_default()),
        Topic::Memory => ("memory_alt", bytes(s.mem.used), format!("of {}", bytes(s.mem.total))),
        Topic::Graphics => ("developer_board", format!("{:.0}%", s.gpu.as_ref().map_or(0.0, |g| g.busy)), heat(s.gpu.as_ref().and_then(|g| g.temp)).unwrap_or_default()),
        Topic::Network => (if s.net.iface.starts_with('w') { "wifi" } else { "lan" }, rate(s.net.rx), format!("↑ {}", rate(s.net.tx))),
        Topic::Disk => ("hard_drive", rate(s.io.read + s.io.write), s.disks.iter().find(|d| d.mount == "/").map(free).unwrap_or_default()),
    }
}

fn tiles(look: &Look, ui: &mut Ui<Act>, id: Id, m: &Monitor, s: &Stats, w: f32) -> El<Act> {
    let c = &look.c;
    let all = Topic::all(s);
    const WIDER: f32 = 1.45;
    let one = (w - GAP * (all.len() - 1) as f32) / (all.len() as f32 - 1.0 + WIDER);
    let mut out = row().fill_w().h(98.0).gap(GAP);
    let mut left = w - GAP * (all.len() - 1) as f32;
    for (i, t) in all.iter().copied().enumerate() {
        let (id, on) = (id.with(("tile", t)), m.topic == t);
        let (sign, value, sub) = brief(t, s);
        let warn = warning(s, t);
        let wide = ui.glide(id.with("w"), if on { one * WIDER } else { one }, look.m.spatial(0.8));
        let wide = if i + 1 == all.len() { left } else { wide };
        left -= wide;
        let bg = if on { c.primary_container } else if ui.hot(id) { c.surface_container_high } else { c.surface_container };
        let bg = ui.tint(id.with("bg"), bg, look.m.fast_ms());
        let r = ui.glide(id.with("r"), if on { 32.0 } else if ui.held(id) { 14.0 } else { 22.0 }, look.m.island());
        let (ink, quiet) = if on { (c.on_primary_container, c.on_primary_container.fade(0.75)) } else { (c.text, c.text_quiet) };
        let (sub, sub_ink) = warn.map_or((sub, quiet), |w| (w, c.error));

        let name = row().gap(6.0).middle().kid(icon(sign, 17.0, if on { 1.0 } else { 0.0 }, quiet)).kid(text(t.name(), Type { weight: DEMI, ..SMALL }, quiet));
        let value = text(value, Type { size: 23.0, weight: BOLD, tabular: true, ..BODY }, ink);
        let words = col().fill_h().pad_xy(16.0, 12.0).gap(1.0).kid(name).kid(filler()).kid(value).kid(text(sub, Type { tabular: true, ..SMALL }, sub_ink));
        let tint = if on { c.on_primary_container } else { c.primary };
        let full = percent(s.mem.used, s.mem.total) / 100.0;
        let line = match t {
            Topic::Memory => row().fill_w().fill_h().pad([0.0, 0.0, 18.0, 0.0]).middle().kid(track(full, 8.0, tint, tint.alpha(0.22))),
            t => spark(m, t, tint),
        };
        let line = stack().w((wide - 138.0).clamp(0.0, 240.0)).h(52.0).opacity(if on { 0.9 } else { 0.7 }).kid(line).float((1.0, 1.0), (0.0, 0.0));
        let line = if wide < 185.0 { space(0.0, 0.0) } else { line };
        out = out.kid(stack().w(wide).fill_h().round(r).clip().bg(bg).id(id).click(act(Do::About(t))).kid(line).kid(words));
    }
    out
}

fn swatch(ink: Color, words: String, look: &Look) -> El<Act> {
    row().gap(7.0).middle().kid(space(10.0, 10.0).round(4.0).bg(ink)).kid(text(words, Type { tabular: true, ..SMALL }, look.c.text_quiet))
}
fn short(name: &str) -> String {
    if name.chars().count() > 20 { name.chars().take(18).collect::<String>().trim_end().to_string() + "…" } else { name.into() }
}
fn amount(t: Topic, u: &Use) -> String {
    match t {
        Topic::Memory => bytes(u.mem),
        Topic::Disk => rate(u.io),
        Topic::Graphics => share(u.gpu),
        _ => share(u.cpu),
    }
}
fn ago(back: f64) -> String {
    match back.round() as usize {
        0 => "Right now".into(),
        s if s < 60 => format!("{s} seconds ago"),
        s => format!("{} min {} s ago", s / 60, s % 60),
    }
}

fn hero(look: &Look, ui: &mut Ui<Act>, id: Id, m: &Monitor, s: &Stats, graph: El<Act>, back: Option<usize>) -> El<Act> {
    let c = &look.c;
    let then: Option<&Moment> = m.past.len().checked_sub(1 + back.unwrap_or(0)).map(|i| &m.past[i]);
    let big = Type { size: 21.0, weight: BOLD, ..BODY };
    let title = match (back, then) {
        (Some(_), Some(p)) => {
            let v = p.total(m.topic);
            let value = match m.topic {
                Topic::Cpu | Topic::Graphics => format!("{v:.0}%"),
                Topic::Memory => bytes(v as f64),
                Topic::Network => format!("↓ {}  ↑ {}", rate(p.down as f64), rate(p.up as f64)),
                Topic::Disk => rate(v as f64),
            };
            row().fill_w().gap(10.0).kid(text(value, Type { tabular: true, ..big }, c.primary)).kid(text(ago(m.past.back().map_or(0.0, |l| l.at - p.at)), big, c.text_quiet))
        }
        _ => row().fill_w().kid(text(m.headline(s), big, c.text).fill_w()),
    };
    let mut legend = row().fill_w().h(18.0).gap(16.0).middle().clip();
    match (m.topic, then) {
        (Topic::Network, _) => legend = legend.kid(swatch(c.primary, "Down".into(), look)).kid(swatch(c.tertiary, "Up".into(), look)),
        (t, Some(p)) => {
            let mut seen = 0.0;
            for (i, key) in m.bands.iter().enumerate() {
                let Some((key, (name, _))) = key.as_ref().and_then(|k| Some((k, m.known.get(k)?))) else { continue };
                let u = p.of(key);
                seen += u.of(t) as f32;
                legend = legend.kid(swatch(band_ink(look, i), if Moment::worth(t, &u) { format!("{}  {}", short(name), amount(t, &u)) } else { short(name) }, look));
            }
            let all = p.total(t);
            let apps = if t == Topic::Memory { (p.all_apps() as f32).min(all) } else { all };
            let rest = (apps - seen).max(0.0);
            legend = legend.kid(swatch(rest_ink(look), format!("Others  {}", amount(t, &Use { cpu: rest, gpu: rest, mem: rest as f64, io: rest as f64 })), look));
            if t == Topic::Memory {
                legend = legend.kid(swatch(system_ink(look), format!("System  {}", bytes((all - apps) as f64)), look));
            }
        }
        _ => {}
    }

    let label = match m.topic {
        Topic::Cpu | Topic::Graphics => format!("{:.0}%", top(m)),
        Topic::Memory => bytes(top(m) as f64),
        _ => rate(top(m) as f64),
    };
    let label = text(label, TINY, c.text_quiet).float((1.0, 0.0), (-6.0, 6.0));
    let long = seconds(m).max(24.0).round() as usize;
    let time = row().fill_w().kid(text(if long < 60 { format!("{long} s ago") } else { format!("{:.0} min ago", long as f32 / 60.0) }, TINY, c.text_quiet)).kid(filler()).kid(text("now", TINY, c.text_quiet));
    let graph = stack().fill_w().fill_h().kid(graph).kid(label);
    let left = col().fill_w().fill_h().gap(8.0).kid(col().fill_w().gap(4.0).kid(title).kid(legend)).kid(graph).kid(time);
    let facts = stack().w(236.0).fill_h().pad_all(16.0).round(20.0).bg(c.surface_container_high).kid(facts(look, ui, id, m, s).fill_w().fill_h());
    row().fill_w().pad([20.0, 14.0, 14.0, 14.0]).gap(18.0).round(28.0).bg(c.surface_container).kid(left).kid(facts)
}

fn track(k: f32, h: f32, tint: Color, back: Color) -> El<Act> {
    let full = move |p: &mut Painter, r: Rect| {
        let w = (r.w * k.clamp(0.0, 1.0)).max(if k > 0.0 { r.h } else { 0.0 });
        p.boxed(Rect::new(r.x, r.y, w, r.h), [r.h / 2.0; 4], tint, None);
    };
    stack().fill_w().h(h).round(h / 2.0).bg(back).kid(draw(full).fill_w().h(h))
}
fn fact(look: &Look, name: &str, value: String) -> El<Act> {
    let c = &look.c;
    row().fill_w().gap(8.0).kid(text(name, SMALL, c.text_quiet).fill_w()).kid(text(value, Type { weight: DEMI, tabular: true, ..SMALL }, c.text))
}
fn measure(look: &Look, ui: &mut Ui<Act>, id: Id, name: &str, value: String, full: f32, tint: Color) -> El<Act> {
    let k = ui.glide(id, full / 100.0, Tween::new(500.0, Curve::OutCubic));
    col().fill_w().gap(5.0).kid(fact(look, name, value)).kid(track(k, 6.0, tint, look.c.surface_container_highest.mix(look.c.text, 0.06)))
}

fn facts(look: &Look, ui: &mut Ui<Act>, id: Id, m: &Monitor, s: &Stats) -> El<Act> {
    let c = &look.c;
    let id = id.with(("fact", m.topic));
    let title = |t: &str| text(t, Type { weight: DEMI, ..SMALL }, c.text).fill_w();
    let heat = |now: Option<f32>, i: usize| now.filter(|t| *t > 0.0).map(|t| fact(look, "Temperature", format!("{t:.0}°  · highest {:.0}°", m.most_heat[i])));
    let all = col().gap(10.0);
    match m.topic {
        Topic::Cpu => {
            let levels: Vec<f32> = s.cpu.cores.iter().enumerate().map(|(i, v)| ui.glide(id.with(("core", i)), *v / 100.0, Tween::new(400.0, Curve::OutCubic))).collect();
            let (back, low, high) = (c.surface_container_highest.mix(c.text, 0.05), c.primary, c.error);
            let cores = move |p: &mut Painter, r: Rect| {
                let lines = if levels.len() > 16 { 2 } else { 1 };
                let columns = levels.len().div_ceil(lines).max(1);
                let (w, h) = ((r.w + 4.0) / columns as f32 - 4.0, (r.h + 6.0) / lines as f32 - 6.0);
                for (i, k) in levels.iter().enumerate() {
                    let cell = Rect::new(r.x + (i % columns) as f32 * (w + 4.0), r.y + (i / columns) as f32 * (h + 6.0), w, h);
                    let round = (w / 2.0).min(6.0);
                    p.boxed(cell, [round; 4], back, None);
                    let tall = (h * k.clamp(0.0, 1.0)).max(w.min(4.0));
                    p.boxed(Rect::new(cell.x, cell.bottom() - tall, w, tall), [round.min(tall / 2.0); 4], low.mix(high, ((k - 0.8) * 5.0).clamp(0.0, 1.0)), None);
                }
            };
            all.kid(title(&s.cpu.name)).kid(draw(cores).fill_w().fill_h()).kid(fact(look, &format!("{:.0} threads at", s.cpu.count), format!("{:.2} GHz", s.cpu.freq / 1000.0))).kids(heat(s.cpu.temp, 0)).kid(fact(look, "Running for", duration(s.uptime)))
        }
        Topic::Memory => {
            let apps = m.past.back().map_or(0.0, Moment::all_apps).min(s.mem.used);
            let shared = (s.mem.used - apps - s.mem.graphics - s.mem.kernel - s.mem.zram).max(0.0);
            let mut all = all.gap(7.0).kid(measure(look, ui, id.with("used"), "In use", bytes(s.mem.used), percent(s.mem.used, s.mem.total), c.primary)).kid(space(1.0, 1.0));
            for (name, v) in [("Apps", apps), ("Shared between apps", shared), ("Graphics", s.mem.graphics), ("Linux itself", s.mem.kernel), ("Swap, packed small", s.mem.zram)] {
                if v > 1e6 {
                    all = all.kid(fact(look, name, bytes(v)));
                }
            }
            if s.mem.zram == 0.0 && s.mem.swap_used > 0.0 {
                all = all.kid(fact(look, "Moved to disk (swap)", bytes(s.mem.swap_used)));
            }
            all.kid(filler()).kid(fact(look, "Free for apps", bytes((s.mem.total - s.mem.used).max(0.0))))
        }
        Topic::Graphics => {
            let Some(g) = &s.gpu else { return all };
            let mut all = all.gap(14.0).kid(title(if g.name.is_empty() { "Graphics" } else { &g.name })).kid(measure(look, ui, id.with("busy"), "Busy", format!("{:.0}%", g.busy), g.busy, c.primary));
            if let (Some(total), used) = (g.vram_total.filter(|t| *t > 0.0), g.vram_used.unwrap_or(0.0)) {
                all = all.kid(measure(look, ui, id.with("vram"), "Video memory", format!("{} of {}", bytes(used), bytes(total)), percent(used, total), c.tertiary));
            }
            all.kid(filler()).kids(heat(g.temp, 1))
        }
        Topic::Network => {
            let speed = |sign, words: String, tint| row().gap(8.0).middle().kid(icon(sign, 20.0, 0.0, tint)).kid(text(words, Type { size: 19.0, weight: BOLD, tabular: true, ..BODY }, c.text));
            let most = |f: fn(&Moment) -> f32| m.past.iter().map(f).fold(0.0, f32::max) as f64;
            all.kid(speed("south", rate(s.net.rx), c.primary)).kid(speed("north", rate(s.net.tx), c.tertiary)).kid(filler()).kid(fact(look, "Fastest down", rate(most(|p| p.down)))).kid(fact(look, "Since start", format!("↓ {}  ↑ {}", bytes(s.net.rx_total), bytes(s.net.tx_total)))).kid(fact(look, "Through", s.net.iface.clone()))
        }
        Topic::Disk => {
            let mut disks = col().fill_w().gap(12.0);
            for d in &s.disks {
                let full = percent(d.used, d.total);
                let tint = if full >= 90.0 { c.error } else { c.primary };
                disks = disks.kid(measure(look, ui, id.with(("disk", &d.mount)), &d.mount, format!("{} free", bytes(d.total - d.used)), full, tint));
            }
            let speed = fact(look, "Read · write", format!("{} · {}", rate(s.io.read), rate(s.io.write)));
            all.kid(scroll(id.with("disks"), Axis::Y, disks).fill_w().fill_h().link_ink(c.outline)).kid(speed).kids(heat(s.disk_temp, 2))
        }
    }
}

fn face(look: &Look, key: &str, name: Option<&str>, size: f32) -> El<Act> {
    let own = name.and_then(|i| look.s.icons.find(i)).map(|s| image(s, Fit::Contain).sized(size, size));
    own.unwrap_or_else(|| {
        let c = &look.c;
        let first = key.chars().find(|k| k.is_alphanumeric()).map(|k| k.to_uppercase().to_string());
        let sign = match first.filter(|_| key != SERVICES) {
            Some(letter) => text(letter, Type { size: size * 0.5, weight: BOLD, ..BODY }, c.on_secondary_container),
            None => icon("settings_suggest", size * 0.65, 0.0, c.on_secondary_container),
        };
        stack().sized(size, size).round(size * 0.32).bg(c.secondary_container).centered().kid(sign)
    })
}

fn small_button(look: &Look, ui: &mut Ui<Act>, id: Id, words: &str, danger: bool, d: Do) -> El<Act> {
    let (c, hot) = (&look.c, ui.hot(id));
    let (bg, ink) = match (danger, hot) {
        (true, true) => (c.error, c.surface),
        (true, false) => (c.surface_container_highest, c.error),
        (false, true) => (c.primary, c.on_primary),
        (false, false) => (c.secondary_container, c.on_secondary_container),
    };
    let (bg, ink) = (ui.tint(id.with("bg"), bg, look.m.fast_ms()), ui.tint(id.with("ink"), ink, look.m.fast_ms()));
    let r = ui.glide(id.with("r"), if ui.held(id) { 8.0 } else { 15.0 }, look.m.fast());
    row().h(30.0).pad_xy(14.0, 0.0).centered().round(r).bg(bg).id(id).click(act(d)).kid(text(words, Type { weight: DEMI, ..SMALL }, ink))
}

fn apps(look: &Look, ui: &mut Ui<Act>, id: Id, m: &Monitor, s: &Stats, back: Option<usize>, h: f32) -> El<Act> {
    let c = &look.c;
    let field = id.with("search");
    if m.searching {
        ui.focus(field);
    } else if m.leaving_field {
        ui.unfocus();
    }
    let ty = FieldLook { text: BODY, ink: c.text, hint: format!("Find among {} processes", s.tasks), hint_ink: c.text_quiet, accent: c.primary };
    let line = input(look, ui, field, &m.query, ty, |t| act(Do::Query(t)));
    let search = row().w(300.0).h(38.0).pad([14.0, 0.0, 8.0, 0.0]).gap(8.0).middle().round(19.0).bg(c.surface_container_high).kid(icon("search", 18.0, 0.0, c.text_quiet)).kid(line);
    let mut head = row().fill_w().h(38.0).pad([0.0, 0.0, 12.0, 0.0]).middle().kid(search);
    if m.topic == Topic::Network {
        head = head.kid(text("By CPU: Linux doesn't say which app uses the network", SMALL, c.text_quiet).pad([14.0, 0.0, 8.0, 0.0]).fill_w());
    } else {
        head = head.kid(filler());
    }
    for (t, name, w) in columns(m) {
        let (id, on) = (id.with(("column", t)), m.topic == t || m.topic == Topic::Network && t == Topic::Cpu);
        let ink = if on { c.primary } else if ui.hot(id) { c.text } else { c.text_quiet };
        let words = row().gap(2.0).middle().kids(on.then(|| icon("arrow_drop_down", 18.0, 1.0, ink))).kid(text(name, Type { weight: if on { BOLD } else { MEDIUM }, ..SMALL }, ink));
        head = head.kid(row().w(w).fill_h().middle().id(id).click(act(Do::About(t))).kid(filler()).kid(words));
    }

    let then = back.filter(|b| *b > 0).and_then(|b| m.past.get(m.past.len().checked_sub(1 + b)?));
    let list: Vec<(Arc<str>, Use)> = match (then, m.past.back()) {
        (Some(p), _) => m.sorted(p),
        (None, Some(p)) => m.order.iter().map(|k| (k.clone(), p.of(k))).collect(),
        _ => vec![],
    };
    let most = list.iter().map(|a| a.1.of(m.topic)).fold(match m.topic { Topic::Memory => 1e8, Topic::Disk => 1e6, _ => 4.0 }, f64::max);
    let view = id.with("list");
    let from = ui.scrolled(view);
    let mut rows = stack().fill_w();
    let mut y = 0.0;
    for (key, u) in &list {
        let id = id.with(("app", key));
        let group = m.groups.get(key).filter(|_| then.is_none());
        let open = ui.glide(id.with("open"), if group.is_some() && m.unfolded.as_ref() == Some(key) { 1.0 } else { 0.0 }, look.m.emphasized());
        let more = group.filter(|_| open > 0.0).map_or(0.0, |g| detail_height(g) * open);
        if y + ROW + more > from - 80.0 && y < from + h {
            let app = App { key, u, group, picked: m.picked.as_ref() == Some(key), share: (u.of(m.topic) / most) as f32 };
            let e = app.build(look, ui, id, m, open, more);
            rows = rows.kid(e.float((0.0, 0.0), (0.0, y)).settle(id.with("at"), if then.is_some() { Tween::new(0.0, Curve::Linear) } else { look.m.emphasized() }));
        }
        if m.picked.as_ref() == Some(key) && ui.now_at(id.with("found")).is_none() {
            ui.reveal(view, y, y + ROW + more);
        }
        if m.picked.as_ref() == Some(key) {
            ui.glide(id.with("found"), 1.0, look.m.fast());
        }
        y += ROW + more + 3.0;
    }
    let rows = scroll(view, Axis::Y, rows.h(y.max(1.0))).fill_w().fill_h().link_ink(c.outline);
    let nothing = col().gap(6.0).middle().kid(icon("search_off", 30.0, 0.0, c.text_quiet)).kid(text("Nothing by that name is running", BODY, c.text_quiet));
    let body = if list.is_empty() { stack().fill_w().fill_h().centered().kid(nothing) } else { rows };
    let body = stack().fill_w().fill_h().id(id.with("over")).enter(act(Do::Hold(true))).leave(act(Do::Hold(false))).kid(body);
    col().fill_w().fill_h().pad([12.0, 12.0, 8.0, 0.0]).gap(8.0).round(28.0).clip().bg(c.surface_container).kid(head).kid(body)
}

fn detail_height(g: &Group) -> f32 {
    g.procs.len().min(PROCS) as f32 * PROC + if g.procs.len() > PROCS { 24.0 } else { 0.0 } + 62.0
}

struct App<'a> {
    key: &'a Arc<str>,
    u: &'a Use,
    group: Option<&'a Group>,
    picked: bool,
    share: f32,
}
impl App<'_> {
    fn build(&self, look: &Look, ui: &mut Ui<Act>, id: Id, m: &Monitor, open: f32, more: f32) -> El<Act> {
        let c = &look.c;
        let (name, sign) = m.known.get(self.key).cloned().unwrap_or_default();
        let hot = ui.hot(id);
        let band = m.bands.iter().position(|b| b.as_ref() == Some(self.key)).filter(|_| m.topic.has_apps());
        let bg = if open > 0.0 || self.picked { c.surface_container_high } else { c.surface_container_high.fade(if hot { 1.0 } else { 0.0 }) };
        let bg = ui.tint(id.with("bg"), bg, look.m.fast_ms());
        let k = ui.glide(id.with("share"), if self.share.is_finite() { self.share } else { 0.0 }, Tween::new(500.0, Curve::OutCubic));
        let tint = band.map_or(c.text.alpha(0.05), |b| band_ink(look, b).alpha(0.20));
        let part = move |p: &mut Painter, r: Rect| {
            let w = r.w * k.clamp(0.0, 1.0);
            if w > 1.0 {
                p.boxed(Rect::new(r.x, r.y, w, r.h), [3.0f32.min(w / 2.0); 4], tint, None);
            }
        };

        let count = m.groups.get(self.key).map_or(0, |g| g.procs.len());
        let paused = self.group.is_some_and(Group::paused);
        let ending = m.stuck(self.key);
        let sub = match (ending, paused, count) {
            (Some(true), ..) => "Doesn't answer".into(),
            (Some(false), ..) => "Closing…".into(),
            (_, true, _) => "Paused".into(),
            (.., 0 | 1) => String::new(),
            (.., n) => format!("{n} processes"),
        };
        let dot = band.map(|b| space(10.0, 10.0).round(4.0).bg(band_ink(look, b)));
        let title = row().gap(8.0).middle().kid(text(name, Type { weight: DEMI, ..BODY }, c.text)).kids(dot);
        let mut words = col().fill_w().kid(title);
        if !sub.is_empty() {
            words = words.kid(text(sub, TINY, if ending == Some(true) { c.error } else { c.text_quiet }));
        }
        let plate = stack().sized(34.0, 34.0).centered().kid(face(look, self.key, sign.as_deref(), 28.0));
        let mut line = row().fill_w().h(ROW).pad([12.0, 0.0, 12.0, 0.0]).middle().kid(plate).kid(space(12.0, 1.0)).kid(words);
        if let Some(g) = self.group.filter(|g| (hot || self.picked || ending.is_some()) && m.can_end(g)) {
            let words = if ending == Some(true) { "Force it" } else { "End" };
            if ending != Some(false) {
                line = line.kid(small_button(look, ui, id.with("end"), words, true, Do::End(g.key.clone())));
            }
        }
        for (t, _, w) in columns(m) {
            let value = match t {
                Topic::Disk | Topic::Graphics if !Moment::worth(t, self.u) => "–".into(),
                t => amount(t, self.u),
            };
            let on = t == m.topic || t == Topic::Cpu && !m.topic.has_apps();
            line = line.kid(row().w(w).kid(filler()).kid(text(value, Type { weight: if on { BOLD } else { MEDIUM }, ..NUMBER }, if on { c.text } else { c.text_quiet })));
        }
        let line = line.id(id.with("row")).click(act(Do::Unfold(self.key.clone())));
        let mut all = col().fill_w().h(ROW + more).round(16.0).clip().bg(bg).id(id).kid(stack().fill_w().h(ROW).kid(draw(part).fill_w().fill_h()).kid(line));
        if let Some(g) = self.group.filter(|_| more > 0.0) {
            all = all.kid(detail(look, ui, id, m, g).opacity(open));
        }
        all
    }
}

fn detail(look: &Look, ui: &mut Ui<Act>, id: Id, m: &Monitor, g: &Group) -> El<Act> {
    let c = &look.c;
    let me = std::env::var("USER").unwrap_or_default();
    let mut all = col().fill_w().h(detail_height(g)).pad([58.0, 4.0, 12.0, 12.0]);
    for p in g.procs.iter().take(PROCS) {
        all = all.kid(process(look, ui, id.with(("proc", p.pid)), g, p, p.user == me && !g.is_core() || &*g.key == SERVICES && p.user == me));
    }
    if let Some(more) = g.procs.len().checked_sub(PROCS).filter(|n| *n > 0) {
        all = all.kid(row().h(24.0).middle().kid(text(format!("and {more} smaller ones"), SMALL, c.text_quiet)));
    }
    let started = g.procs.iter().map(|p| p.start).fold(f64::MAX, f64::min);
    let running = m.now.as_ref().map(|_| jiff::Timestamp::now().as_second() as f64 - started).filter(|s| *s > 0.0);
    let threads: u32 = g.procs.iter().map(|p| p.threads).sum();
    let about = format!("{}{threads} threads", running.map_or(String::new(), |s| format!("Open for {}  ·  ", if s < 60.0 { "less than a minute".into() } else { duration(s) })));
    let mut foot = row().fill_w().h(42.0).gap(8.0).middle().kid(text(about, SMALL, c.text_quiet).fill_w());
    if m.can_end(g) {
        foot = foot.kid(small_button(look, ui, id.with("pause"), if g.paused() { "Resume" } else { "Pause" }, false, Do::Pause(g.key.clone())));
    } else {
        foot = foot.kid(text(if g.is_core() { "Part of your desktop: it stays" } else { "Belongs to the system" }, SMALL, c.text_quiet));
    }
    all.kid(filler()).kid(foot)
}

fn process(look: &Look, ui: &mut Ui<Act>, id: Id, g: &Group, p: &Proc, mine: bool) -> El<Act> {
    let c = &look.c;
    let hot = ui.hot(id);
    let (first, rest) = p.cmd.split_once(' ').unwrap_or((&p.cmd, ""));
    let name = if p.name.starts_with('.') || p.name == "MainThread" { first.rsplit('/').next().unwrap_or(&p.name).trim_start_matches('.') } else { &p.name };
    let command: String = if rest.is_empty() { first.into() } else { rest.into() };
    let quiet = |w: f32, s: String| row().w(w).kid(filler()).kid(text(s, Type { tabular: true, ..SMALL }, c.text_quiet));
    let mut line = row().fill_w().h(PROC).middle().id(id);
    line = line.kid(text(name, Type { weight: MEDIUM, ..SMALL }, c.text)).kid(text(p.pid.to_string(), Type { tabular: true, ..TINY }, c.text_quiet).pad([8.0, 0.0, 12.0, 0.0]));
    line = line.kid(text(command, Type { face: Face::Mono, ..TINY }, c.text_quiet.fade(0.7)).fill_w());
    if hot && mine && g.procs.len() > 1 {
        let id = id.with("end");
        let ink = if ui.hot(id) { c.error } else { c.text_quiet };
        line = line.kid(stack().sized(26.0, 26.0).centered().round(13.0).id(id).click(act(Do::EndOne(p.pid))).kid(icon("close", 16.0, 0.0, ink)));
    }
    let cores = look.s.monitor.now.as_ref().map_or(1.0, |s| s.cpu.count.max(1.0));
    let io: String = if p.io < 1024.0 { "–".into() } else { rate(p.io) };
    line.kids(columns(&look.s.monitor).map(|(t, _, w)| {
        let words = match t {
            Topic::Memory => bytes(p.own),
            Topic::Disk => io.clone(),
            Topic::Graphics if p.gpu < 0.05 => "–".into(),
            Topic::Graphics => share(p.gpu),
            _ => share(p.cpu / cores),
        };
        quiet(w, words)
    }))
}
