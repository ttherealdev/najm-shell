use super::pages::{Group, Kind, Row, Slide, TABS};
use super::{Do, Prefs, act, in_tab};
use crate::act::Act;
use crate::app::{Look, Shape};
use crate::controls::{Slider, switch};
use crate::theme::{BODY, SMALL};
use crate::widgets::{IconButton, input};
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{Axis, El, FieldLook, Ui, col, cut, filler, flow, icon, image, row, scroll, space, stack, text};
use najm_ui::images::{Fit, Source};
use najm_ui::paint::{Color, Rect, rounded};
use najm_ui::text::{BOLD, DEMI, MEDIUM, Type};

const RAIL: f32 = 300.0;
const MD: f32 = 12.0;
const PAD: f32 = 24.0;
const NOTCH: f32 = 68.0;
const LARGE: Type = Type { size: 16.0, ..BODY };
const SHAPES: [Shape; 8] = [Shape::Cookie9Sided, Shape::Sunny, Shape::Clover4Leaf, Shape::Flower, Shape::SoftBurst, Shape::Puffy, Shape::Gem, Shape::Cookie6Sided];

pub fn view(look: &Look, ui: &mut Ui<Act>) -> El<Act> {
    let (c, p, id, size) = (&look.c, &look.s.prefs, Id::new("prefs"), ui.size);
    let wide = size.0 - RAIL - MD * 3.0;
    let inner = wide - PAD * 2.0;
    let (head, body) = page(look, ui, id, p, inner);
    let view = id.with(("page", p.turn));

    if let Some(title) = &p.seek
        && let (Some(r), Some(v)) = (ui.place(id.with(("row", title.as_str()))), ui.place(view))
    {
        ui.scroll_to(view, (ui.scrolled(view) + r.y - v.y - v.h * 0.3).max(0.0));
        ui.emit(act(Do::There));
    }
    // NOTE: The heading stays where it is, or the page would go under the close button.
    let page = scroll(view, Axis::Y, body.pad([PAD, 4.0, PAD, PAD])).fill_w().fill_h().link_ink(c.outline).id(view);
    let panel = stack().w(wide).fill_h().round(24.0).clip().bg(c.surface_container_low).kid(col().fill_w().fill_h().kid(head.pad([PAD, PAD, 0.0, 16.0])).kid(page));
    let flare = |at, shift| stack().sized(20.0, 20.0).bg(c.surface).kid(space(20.0, 20.0).radii([0.0, 20.0, 0.0, 0.0]).bg(c.surface_container_low)).float(at, shift);
    let bite = space(NOTCH, NOTCH).radii([0.0, 0.0, 0.0, 30.0]).bg(c.surface).float((1.0, 0.0), (0.0, 0.0));
    let panel = stack().w(wide).fill_h().id(id.with("panel")).kid(panel).kid(bite).kid(flare((1.0, 0.0), (-NOTCH, 0.0))).kid(flare((1.0, 0.0), (0.0, NOTCH))).kid(close(look, ui, id.with("close")));
    let glass = look.s.settings.look.settings_glass;
    let see = ui.glide(id.with("glass"), if glass { look.s.settings.look.settings_opacity as f32 } else { 1.0 }, look.m.fast());
    // NOTE: Behind the page it stays solid: the notch of the close button is painted in this colour.
    let sheet = stack().sized(size.0 - RAIL - MD * 2.0, size.1).radii([24.0, 0.0, 0.0, 24.0]).bg(c.surface).float((1.0, 0.0), (0.0, 0.0));
    let back = stack().sized(size.0, size.1).kid(stack().sized(size.0, size.1).bg(c.surface.alpha(see))).kids((see < 0.999).then_some(sheet));
    let all = row().sized(size.0, size.1).pad_all(MD).gap(MD).kid(rail(look, ui, id, p).w(RAIL).fill_h()).kid(panel);
    stack().sized(size.0, size.1).kid(back).kid(all).kids(search(look, ui, id, p))
}

fn close(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let (c, m, hot, held) = (&look.c, &look.m, ui.hot(id), ui.held(id));
    let shape = if held { Shape::Circle } else if hot { Shape::Cookie9Sided } else { Shape::Cookie6Sided };
    let bg = ui.tint(id.with("bg"), if hot { c.error_container } else { c.surface_container_high }, m.fast_ms());
    let turn = ui.glide(id.with("turn"), if hot { 60.0 } else { 0.0 }, m.island());
    let k = ui.glide(id.with("k"), if held { 0.86 } else { 1.0 }, m.fast());
    let plate = ui.shape(id.with("shape"), shape, 56.0, bg, m.island()).turn(turn);
    let sign = icon("close", 24.0, 0.0, if hot { c.on_error_container } else { c.text });
    stack().sized(56.0, 56.0).centered().scale(k).id(id).click(act(Do::Close)).kid(plate).kid(sign).float((1.0, 0.0), (-2.0, 2.0))
}

fn rail(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Prefs) -> El<Act> {
    let (c, m) = (&look.c, &look.m);
    let pill = id.with("pill");
    let hot = ui.hot(pill);
    let turn = ui.cycle(24_000.0) * 360.0;
    let star = ui.shape(pill.with("star"), if hot { Shape::Cookie9Sided } else { Shape::SoftBurst }, 44.0, c.primary, m.island()).turn(turn);
    let star = stack().sized(44.0, 44.0).centered().kid(star).kid(icon(if hot { "search" } else { "tune" }, 22.0, 1.0, c.on_primary));
    let words = col().fill_w().kid(text("Your shell", Type { size: 17.0, weight: BOLD, ..BODY }, c.text)).kid(text("Search settings", SMALL, c.text_quiet));
    let key = stack().sized(26.0, 26.0).round(8.0).bg(c.surface_container).centered().kid(text("/", Type { weight: BOLD, ..BODY }, c.text_quiet));
    let bg = ui.tint(pill.with("bg"), if hot { c.surface_container_highest } else { c.surface_container_high }, m.fast_ms());
    let seen = ui.glide(pill.with("seen"), if p.searching { 0.0 } else { 1.0 }, Tween::new(if p.searching { 60.0 } else { 260.0 }, Curve::Linear));
    let k = ui.glide(pill.with("k"), if ui.held(pill) { 0.96 } else { 1.0 }, m.fast());
    let pill = row().fill_w().h(56.0).pad([6.0, 0.0, 14.0, 0.0]).gap(12.0).middle().round(28.0).bg(bg).scale(k).opacity(seen).id(pill).click(act(Do::Search(String::new()))).kid(star).kid(words).kid(key);

    let mut all = col().fill_w().gap(3.0).kid(row().h(32.0).pad([8.0, 12.0, 0.0, 0.0]).kid(text("Settings", SMALL, c.text_quiet)));
    for (i, t) in TABS.iter().enumerate() {
        let id = id.with(("tab", t.key));
        let (on, hot) = (p.tab() == i, ui.hot(id));
        let end = |last: bool| if on { 30.0 } else if last { 20.0 } else { 5.0 };
        let squish = if ui.held(id) { 0.45 } else { 1.0 };
        let (top, low) = (ui.glide(id.with("top"), end(i == 0) * squish, m.emphasized()), ui.glide(id.with("low"), end(i + 1 == TABS.len()) * squish, m.emphasized()));
        let bg = if on { c.secondary_container } else if hot { c.surface_container.mix(c.text, 0.06) } else { c.surface_container.fade(if look.s.settings.look.settings_glass { 0.5 } else { 1.0 }) };
        let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
        let (ink, quiet) = if on { (c.on_secondary_container, c.on_secondary_container) } else { (c.text, c.text_quiet) };
        let k = ui.glide(id.with("k"), if hot && !on { 1.08 } else { 1.0 }, m.island());
        let plate = ui.shape(id.with("shape"), if on { t.shape } else { Shape::Circle }, 42.0, if on { c.primary_container } else { c.surface_container_high }, m.island());
        let sign = stack().sized(42.0, 42.0).centered().scale(k).kid(plate).kid(icon(t.icon, 22.0, if on { 1.0 } else { 0.0 }, if on { c.on_primary_container } else { c.primary }));
        let title = text(t.title, Type { size: 15.0, weight: if on { DEMI } else { MEDIUM }, ..BODY }, ink).fill_w();
        let words = col().fill_w().kid(title).kid(text(t.about, SMALL, quiet).fill_w());
        let line = row().fill_w().h(60.0).pad([8.0, 0.0, 10.0, 0.0]).gap(12.0).middle().radii([top, top, low, low]).bg(bg).id(id).click(act(Do::Tab(i))).kid(sign).kid(words);
        all = all.kid(line);
    }
    col().gap(MD).kid(pill).kid(scroll(id.with("rail"), Axis::Y, all).fill_w().fill_h().link_ink(c.outline))
}

fn page(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Prefs, w: f32) -> (El<Act>, El<Act>) {
    let (c, m, s) = (&look.c, &look.m, &look.s.settings);
    let (tab, now) = (&TABS[p.tab()], p.page());
    let siblings = in_tab(tab.key, s);
    let one = p.plugin.as_ref().and_then(|id| p.plugin_info(id));
    if now.key == "plugins" {
        return plugins(look, ui, id, p, one, w);
    }
    let (title, about, sign, shape) = if p.hub { (tab.title, tab.about, tab.icon, tab.shape) } else { (now.title, now.about, now.icon, now.shape) };

    let mut head = row().w(w - NOTCH + 12.0).gap(16.0).middle();
    if !p.hub && siblings.len() > 1 {
        head = head.kid(IconButton { tonal: true, ..IconButton::new(id.with("back"), "arrow_back") }.build(look, ui).click(act(Do::Back)));
    }
    let turn = ui.cycle(30_000.0) * 360.0;
    let plate = ui.shape(id.with("head"), shape, 64.0, c.primary_container, m.island()).turn(turn);
    let mut words = col().fill_w().gap(2.0);
    if !p.hub && siblings.len() > 1 {
        words = words.kid(text(tab.title.to_uppercase(), Type { weight: BOLD, spacing: 1.5, ..SMALL }, c.primary).id(id.with("crumb")).click(act(Do::Back)));
    }
    words = words.kid(text(title, Type { size: 30.0, weight: BOLD, ..BODY }, c.text)).kid(text(about, BODY, c.text_quiet).fill_w());
    head = head.kid(stack().sized(64.0, 64.0).centered().kid(plate).kid(icon(sign, 30.0, 1.0, c.on_primary_container))).kid(words);

    let mut all = col().w(w).gap(24.0);
    if p.hub {
        let rows = siblings.iter().map(|q| Row { icon: q.icon, title: q.title.into(), about: q.about.into(), on: true, dots: vec![], kind: Kind::Go(act(Do::Page(q.key))) }).collect();
        let g = if tab.key == "connect" { p.now(look.s).connections() } else { Group { title: "Pages", note: String::new(), presets: false, rows } };
        if tab.key == "connect" {
            let (sign, title, about) = p.now(look.s).online();
            let on = sign != "cloud_off";
            all = all.kid(hero(look, ui, id.with("online"), Hero { sign, title, about, on, level: None }, w));
        }
        all = all.kid(group(look, ui, id, p, g, w));
    } else {
        match now.key {
            "night" => all = all.kid(evening(look, w)),
            "emoji" => {
                let show = text("😀 🔥 👍 ❤️ 🎉 🐱 🍕 🚀", Type { size: 40.0, ..BODY }, c.text);
                all = all.kid(col().w(w).h(130.0).centered().round(24.0).bg(c.surface_container).kid(show));
            }
            "tablet" => all = all.kid(beside(look, w)),
            "wallpaper" => all = all.kid(tiles(look, ui, id, w)),
            "colours" => all = all.kid(palette(look, w)),
            "screens" => all = all.kid(desk(look, p, w)),
            "frame" | "bar" | "windows" => all = all.kid(screen(look, ui, id, p, w)),
            "glass" => all = all.kid(glass(look, p, w)),
            "bluetooth" => {
                all = all.kids(look.s.question.as_ref().map(|q| question(look, ui, id.with("question"), p, q, w)));
                let now = p.now(look.s);
                if let Some(d) = now.blue_device() {
                    let h = Hero { sign: d.icon, title: &d.name, about: now.blue_state(d), on: d.connected, level: d.battery.filter(|_| d.connected) };
                    all = all.kid(hero(look, ui, id.with(("device", &d.path)), h, w));
                }
            }
            _ => {}
        }
        for g in p.now(look.s).page(now.key) {
            all = all.kid(group(look, ui, id, p, g, w));
        }
    }
    let t = ui.glide_in(id.with(("in", p.turn)), 0.0, 1.0, m.emphasized());
    let come = |e: El<Act>| e.opacity(t).shift(p.from.0 * (1.0 - t), p.from.1 * (1.0 - t));
    (come(head), come(all))
}

struct Hero<'a> {
    sign: &'static str,
    title: &'a str,
    about: String,
    on: bool,
    level: Option<u8>,
}
fn hero(look: &Look, ui: &mut Ui<Act>, id: Id, h: Hero, w: f32) -> El<Act> {
    let (c, m) = (&look.c, &look.m);
    let bg = ui.tint(id.with("bg"), if h.on { c.primary_container } else { c.surface_container_high }, m.medium_ms());
    let (ink, quiet) = if h.on { (c.on_primary_container, c.on_primary_container.fade(0.85)) } else { (c.text, c.text_quiet) };
    let turn = if h.on { ui.cycle(24_000.0) * 360.0 } else { 0.0 };
    let plate = ui.shape(id.with("shape"), if h.on { Shape::Cookie9Sided } else { Shape::Circle }, 72.0, if h.on { c.primary } else { c.surface_container_highest }, m.island()).turn(turn);
    let plate = stack().sized(72.0, 72.0).centered().kid(plate).kid(icon(h.sign, 34.0, 1.0, if h.on { c.on_primary } else { c.text_quiet }));
    let mut words = col().fill_w().gap(4.0).kid(text(h.title, Type { size: 23.0, weight: BOLD, ..BODY }, ink).fill_w()).kid(text(h.about, Type { lines: 3, ..BODY }, quiet).fill_w());
    if let Some(n) = h.level {
        let k = ui.glide(id.with("level"), n as f32 / 100.0, Tween::new(700.0, Curve::OutCubic));
        let (rest, tint) = (ink.alpha(0.16), if n <= 20 { c.error } else { c.primary });
        let bar = najm_ui::el::draw(move |p, r| {
            p.boxed(r, [r.h / 2.0; 4], rest, None);
            p.boxed(Rect::new(r.x, r.y, (r.w * k).max(r.h), r.h), [r.h / 2.0; 4], tint, None);
        });
        words = words.kid(row().fill_w().pad([0.0, 6.0, 0.0, 0.0]).kid(bar.sized(220.0, 8.0)));
    }
    row().w(w).pad([22.0, 20.0, 22.0, 20.0]).gap(20.0).middle().round(28.0).bg(bg).kid(plate).kid(words)
}

fn question(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Prefs, q: &crate::services::links::Question, w: f32) -> El<Act> {
    use crate::services::links::{Do as Link, Wants};
    let c = &look.c;
    let b = &look.s.links.bluetooth;
    let name = b.devices.iter().chain(&b.nearby).find(|d| d.path == q.path).map_or("the device", |d| d.name.as_str());
    let (title, about, code) = match &q.wants {
        Wants::Same(code) => (format!("Does {name} show this code?"), "Only say yes when both are the same", Some(code)),
        Wants::Typed(code) => (format!("Type this on {name}"), "Then press Enter there", Some(code)),
        Wants::Code { digits: true } => (format!("Which code does {name} show?"), "Type it here and press Enter", None),
        Wants::Code { .. } => (format!("The PIN of {name}"), "Often 0000 or 1234; it is in its manual", None),
        Wants::Yes => (format!("Pair with {name}?"), "It asks to connect to this computer", None),
    };
    let ink = c.on_tertiary_container;
    let words = col().fill_w().gap(2.0).kid(text(title, Type { size: 19.0, weight: BOLD, ..BODY }, ink).fill_w()).kid(text(about, BODY, ink.fade(0.8)).fill_w());
    let mut all = col().w(w).pad_all(22.0).gap(16.0).round(28.0).bg(c.tertiary_container).kid(row().fill_w().gap(16.0).middle().kid(icon("bluetooth_connected", 30.0, 1.0, ink)).kid(words));
    if let Some(code) = code {
        let mut line = row().gap(8.0);
        for (i, d) in code.chars().enumerate() {
            let k = ui.glide_in(id.with((code, i)), 0.0, 1.0, Tween::new(420.0, Curve::OutBack(1.8)).after(i as f32 * 45.0));
            line = line.kid(stack().sized(44.0, 56.0).centered().round(16.0).bg(c.surface.alpha(0.55)).scale(k).kid(text(d.to_string(), Type { size: 28.0, weight: BOLD, tabular: true, ..BODY }, c.text)));
        }
        all = all.kid(line);
    }
    if matches!(q.wants, Wants::Code { .. }) {
        all = all.kid(field(look, ui, id, "find.btcode", p.typed("find.btcode").unwrap_or_default().into(), "Code".into()).fill_w());
    }
    let mut say = |words: &str, sign, strong, a: Link| {
        let id = id.with(sign);
        let (bg, ink) = if strong { (c.tertiary, c.surface) } else { (c.surface.alpha(0.45), c.text) };
        let bg = ui.tint(id.with("bg"), if ui.hot(id) { bg.mix(ink, 0.12) } else { bg }, look.m.fast_ms());
        row().h(42.0).pad_xy(18.0, 0.0).gap(8.0).middle().round(21.0).bg(bg).id(id).click(Act::Link(a)).kid(icon(sign, 19.0, 1.0, ink)).kid(text(words, Type { weight: DEMI, ..BODY }, ink))
    };
    let mut line = row().fill_w().gap(8.0);
    if matches!(q.wants, Wants::Same(_) | Wants::Yes) {
        line = line.kid(say("Yes, pair", "check", true, Link::Answer(Some(String::new()))));
    }
    line = line.kid(say(if matches!(q.wants, Wants::Same(_)) { "No, they differ" } else { "Cancel" }, "close", false, Link::Refuse(q.path.clone())));
    all.kid(line)
}

fn group(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Prefs, g: Group, w: f32) -> El<Act> {
    let c = &look.c;
    let mut all = col().w(w).gap(8.0);
    if !g.title.is_empty() {
        let note = row().fill_w().kid(filler()).kid(text(g.note, SMALL, c.text_quiet));
        all = all.kid(row().fill_w().pad_xy(16.0, 0.0).gap(16.0).middle().kid(text(g.title, Type { weight: DEMI, ..BODY }, c.primary)).kid(note));
    }
    if g.rows.is_empty() && !g.presets {
        return all;
    }
    if g.presets {
        return all.kid(presets(look, ui, id));
    }
    let (n, mut rows) = (g.rows.len(), col().fill_w().gap(3.0));
    for (i, r) in g.rows.into_iter().enumerate() {
        rows = rows.kid(line(look, ui, id.with(("row", r.title.as_str())), p, r, (i == 0, i + 1 == n), w));
    }
    all.kid(rows)
}

fn line(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Prefs, r: Row, (first, last): (bool, bool), w: f32) -> El<Act> {
    let (c, m) = (&look.c, &look.m);
    let hot = r.on && ui.hot(id);
    let swell = ui.glide(id.with("swell"), if hot { 1.0 } else { 0.0 }, m.island());
    let bg = ui.tint(id.with("bg"), if hot { c.surface_container_highest } else { c.surface_container_high }, m.fast_ms());
    let plate_bg = ui.tint(id.with("plate"), if hot { c.primary_container } else { c.surface_container_highest }, m.medium_ms());
    let ink = ui.tint(id.with("ink"), if hot { c.on_primary_container } else { c.text_quiet }, m.medium_ms());
    let shape = if hot { SHAPES[id.0 as usize % SHAPES.len()] } else { Shape::Circle };
    let plate = ui.shape(id.with("shape"), shape, 40.0, plate_bg, m.island()).turn(35.0 * swell);
    let sign = stack().sized(40.0, 40.0).centered().scale(1.0 + 0.1 * swell).kid(plate).kid(icon(r.icon, 20.0, 1.0, ink));

    let mut press = match &r.kind {
        Kind::Switch(_, a) | Kind::Go(a) | Kind::Open(a, ..) if r.on => Some(a.clone()),
        _ => None,
    };
    let mut below = None;
    let control = match r.kind {
        Kind::Switch(on, a) => Some(switch(look, ui, id.with("switch"), on, a)),
        Kind::Go(_) => Some(icon("chevron_right", 22.0, 0.0, if hot { c.primary } else { c.text_quiet.fade(0.5) })),
        Kind::Choose(all) => Some(segments(look, ui, id, all)),
        Kind::Slide(s) => {
            let (control, slider) = slide(look, ui, id, s);
            below = Some(slider);
            Some(control)
        }
        Kind::Styles => {
            below = Some(styles(look, ui, id, w - 32.0 - 56.0));
            None
        }
        Kind::One(on, a) => {
            if !on {
                press = Some(a);
            }
            on.then(|| icon("check_circle", 22.0, 1.0, c.primary))
        }
        Kind::Buttons(all) => Some(row().gap(8.0).kids(all.into_iter().enumerate().map(|(i, (sign, main, a))| {
            let id = id.with(("button", i));
            IconButton { filled: main, tonal: !main, ..IconButton::new(id, sign) }.build(look, ui).click(a)
        }))),
        Kind::Open(_, all, on) => {
            let mut line = row().gap(10.0).middle();
            for (i, (sign, main, a)) in all.into_iter().enumerate() {
                line = line.kid(IconButton { filled: main, tonal: !main, ..IconButton::new(id.with(("button", i)), sign) }.build(look, ui).click(a));
            }
            let on = on.map(|(on, a)| switch(look, ui, id.with("switch"), on, a.clone()).id(id.with("its switch")).click(a));
            Some(line.kids(on).kid(icon("chevron_right", 22.0, 0.0, if hot { c.primary } else { c.text_quiet.fade(0.5) })))
        }
        Kind::Chips(all) => {
            below = Some(chips(look, ui, id, all));
            None
        }
        Kind::Text(name, text, hint) => Some(field(look, ui, id, name, text, hint).w(220.0)),
        Kind::Wide(name, text, hint) => {
            below = Some(field(look, ui, id, name, text, hint).fill_w());
            None
        }
        Kind::Reset => {
            press = Some(act(Do::Reset));
            let r = ui.glide(id.with("reset r"), if p.armed { 10.0 } else { 16.0 }, m.island());
            let bg = ui.tint(id.with("reset bg"), if p.armed { c.error } else { c.error_container }, m.fast_ms());
            let ink = if p.armed { c.surface } else { c.on_error_container };
            Some(row().h(32.0).pad_xy(12.0, 0.0).middle().round(r).bg(bg).kid(text(if p.armed { "Sure?" } else { "Reset" }, Type { weight: DEMI, ..BODY }, ink)))
        }
        Kind::Keys(name, all, changed, free) => Some(keys(look, ui, id, p, name, all, changed, free)),
        Kind::Plain => None,
    };
    let mut words = col().fill_w().gap(2.0).pad([4.0 * swell, 0.0, 0.0, 0.0]).kid(text(r.title.as_str(), Type { weight: MEDIUM, ..LARGE }, c.text).fill_w());
    if !r.about.is_empty() {
        words = words.kid(text(r.about, Type { lines: 3, ..SMALL }, c.text_quiet).fill_w());
    }
    let mut e = col().fill_w().pad_all(16.0).gap(12.0).kid(row().fill_w().gap(16.0).middle().kid(sign).kid(words).kids(control));
    e = e.kids(below.map(|b| row().fill_w().pad([56.0, 0.0, 0.0, 0.0]).kid(b)));

    if !r.dots.is_empty() {
        let dots = r.dots.iter().filter_map(|d| Color::hex(d)).map(|c| space(20.0, 20.0).round(10.0).bg(c));
        e = e.kid(flow().fill_w().pad([56.0, 0.0, 0.0, 0.0]).gap(6.0).kids(dots));
    }
    let (top, low) = (if first { 24.0 } else { 6.0 }, if last { 24.0 } else { 6.0 });
    let radii = [top, top, low, low];
    let k = ui.glide(id.with("k"), if press.is_some() && ui.held(id) { 0.985 } else { 1.0 }, m.fast());
    let mark = space(4.0, 36.0 * swell.clamp(0.0, 1.0)).round(2.0).bg(c.primary).opacity(swell.clamp(0.0, 1.0)).float((0.0, 0.5), (5.0, 0.0));
    let mut all = stack().fill_w().radii(radii).bg(bg).scale(k).opacity(if r.on { 1.0 } else { 0.5 }).id(id).kid(e).kid(mark);
    if p.glow.as_ref() == Some(&r.title) {
        let t = ui.glide_in(id.with(("glow", p.turn)), 1.0, 0.0, Tween::new(2600.0, Curve::InCubic));
        all = all.edge(3.0 * t, c.primary);
    }
    if !r.on {
        return stack().fill_w().kid(all).kid(stack().fill_w().fill_h().solid());
    }
    match press {
        Some(a) => all.click(a),
        None => all,
    }
}

fn segments(look: &Look, ui: &mut Ui<Act>, id: Id, all: Vec<super::pages::Choice>) -> El<Act> {
    let (c, m, n) = (&look.c, &look.m, all.len());
    let mut line = row().gap(3.0);
    for (i, o) in all.into_iter().enumerate() {
        let id = id.with(("choice", i));
        let l = ui.glide(id.with("l"), if i == 0 || o.on { 19.0 } else { 6.0 }, m.island());
        let r = ui.glide(id.with("r"), if i + 1 == n || o.on { 19.0 } else { 6.0 }, m.island());
        let bg = if o.on { c.primary } else if ui.hot(id) { c.surface_container_highest } else { c.surface_container };
        let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
        let ink = if o.on { c.on_primary } else { c.text };
        let sign = (!o.icon.is_empty()).then(|| icon(o.icon, 18.0, if o.on { 1.0 } else { 0.0 }, ink));
        let name = text(o.name, Type { weight: if o.on { BOLD } else { MEDIUM }, ..BODY }, ink);
        line = line.kid(row().h(38.0).pad_xy(14.0, 0.0).gap(6.0).middle().radii([l, r, r, l]).bg(bg).id(id).click(o.act).kids(sign).kid(name));
    }
    line
}

fn chips(look: &Look, ui: &mut Ui<Act>, id: Id, all: Vec<super::pages::Choice>) -> El<Act> {
    let (c, m) = (&look.c, &look.m);
    let mut line = flow().fill_w().gap(6.0);
    for (i, o) in all.into_iter().enumerate() {
        let id = id.with(("chip", i));
        let r = ui.glide(id.with("r"), if o.on { 12.0 } else { 17.0 }, m.island());
        let bg = if o.on { c.primary } else if ui.hot(id) { c.surface_container_highest } else { c.surface_container };
        let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
        let ink = if o.on { c.on_primary } else { c.text };
        let name = text(o.name, Type { weight: DEMI, ..SMALL }, ink);
        let app = look.s.icons.find(&o.app).filter(|_| !o.app.is_empty()).map(|s| image(s, Fit::Contain).sized(20.0, 20.0));
        let sign = (!o.icon.is_empty()).then(|| icon(o.icon, 14.0, 0.0, ink));
        let dots = (!o.dots.is_empty()).then(|| row().gap(3.0).kids(o.dots.iter().filter_map(|d| Color::hex(d)).map(|c| space(16.0, 16.0).round(8.0).bg(c))));
        line = line.kid(row().h(if o.app.is_empty() { 34.0 } else { 40.0 }).pad_xy(12.0, 0.0).gap(8.0).middle().round(r).bg(bg).id(id).click(o.act).kids(app).kids(dots).kid(name).kids(sign));
    }
    line
}

fn field(look: &Look, ui: &mut Ui<Act>, id: Id, name: &'static str, words: String, hint: String) -> El<Act> {
    let (c, id) = (&look.c, id.with("field"));
    // NOTE: A password is typed right away and must not end up in the search.
    if ["find.wifi", "find.btcode"].contains(&name) && !look.s.prefs.searching {
        ui.focus(id);
    }
    let edge = if ui.focused(id) { 2.0 } else { 0.0 };
    let ty = FieldLook { text: BODY, ink: c.text, hint, hint_ink: c.text_quiet, accent: c.primary };
    let line = input(look, ui, id, &words, ty, move |t| act(Do::Type(name, t)));
    row().h(40.0).pad([16.0, 0.0, 10.0, 0.0]).middle().round(20.0).bg(c.surface_container_highest).edge(edge, c.primary).kid(line)
}

fn slide(look: &Look, ui: &mut Ui<Act>, id: Id, s: Slide) -> (El<Act>, El<Act>) {
    let (c, m, slider) = (&look.c, &look.m, id.with("slider"));
    let held = ui.held(slider);
    let bg = ui.tint(id.with("value"), if held { c.primary } else { c.secondary_container }, m.fast_ms());
    let r = ui.glide(id.with("value r"), if held { 10.0 } else { 16.0 }, m.island());
    let k = ui.glide(id.with("value k"), if held { 1.08 } else { 1.0 }, m.island());
    let ink = if held { c.on_primary } else { c.on_secondary_container };
    let value = row().h(32.0).min_w(60.0).pad_xy(12.0, 0.0).centered().round(r).bg(bg).scale(k).kid(text(s.words(), Type { weight: DEMI, tabular: true, ..BODY }, ink));
    let mut control = row().gap(8.0).middle();
    if let Some(to) = s.reset.filter(|r| (r - s.value).abs() > 1e-4) {
        control = control.kid(IconButton { size: 32.0, icon_size: 17.0, ..IconButton::new(id.with("reset"), "restart_alt") }.build(look, ui).click((s.set)(to)));
    }
    let at = (s.value - s.from) / (s.to - s.from);
    let e = Slider { id: slider, value: at as f32, tint: c.primary, track: 14.0, height: 32.0, mark: None };
    let e = e.build(look, ui, move |v| (s.set)(s.at(v as f64)));
    (control.kid(value), e.fill_w())
}

fn key_name(k: &str) -> String {
    let known = match k {
        "SUPER" => "Super", "SHIFT" => "Shift", "CTRL" => "Ctrl", "ALT" => "Alt", "TAB" => "Tab", "mouse:272" => "Left drag", "mouse:273" => "Right drag", "mouse_down" => "Scroll down", "mouse_up" => "Scroll up",
        "{ws}" => "1…0", "Return" => "Enter", "Escape" => "Esc", "Page_Down" => "PgDn", "Page_Up" => "PgUp", "bracketleft" => "[", "bracketright" => "]", "Backslash" => "\\", "Slash" => "/", "Comma" => ",",
        "Period" | "period" => ".", "Minus" => "−", "Equal" => "=", "grave" => "`", "Left" => "←", "Right" => "→", "Up" => "↑", "Down" => "↓", "XF86AudioRaiseVolume" => "Vol +", "XF86AudioLowerVolume" => "Vol −",
        "XF86AudioMute" => "Mute", "XF86AudioMicMute" => "Mic mute", "XF86MonBrightnessUp" => "Bright +", "XF86MonBrightnessDown" => "Bright −",
        k => k.trim_start_matches("XF86Audio").trim_start_matches("XF86"),
    };
    known.to_string()
}

#[allow(clippy::too_many_arguments)]
fn keys(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Prefs, name: String, all: Vec<String>, changed: bool, free: bool) -> El<Act> {
    let c = &look.c;
    let slot = p.recording.as_ref().filter(|r| r.0 == name).map(|r| r.1);
    let mut line = row().gap(6.0).middle();
    let count = all.len().max(slot.map_or(0, |s| s + 1));
    for i in 0..count {
        let (id, live) = (id.with(("keys", i)), slot == Some(i));
        let bg = if live { c.primary_container } else if ui.hot(id) { c.surface_container_highest } else { c.surface_container };
        let bg = ui.tint(id.with("bg"), bg, look.m.fast_ms());
        let mut chip = row().h(34.0).pad_xy(5.0, 0.0).gap(4.0).middle().round(12.0).bg(bg);
        let names = if live { vec!["…".to_string()] } else { all[i].split('+').map(|k| key_name(k.trim())).collect() };
        for k in names {
            chip = chip.kid(row().h(24.0).min_w(24.0).pad_xy(7.0, 0.0).centered().round(7.0).bg(c.surface_container_high).edge(1.0, c.outline_quiet).kid(text(k, Type { weight: DEMI, ..SMALL }, if live { c.primary } else { c.text })));
        }
        if free && !live {
            let mut less = all.clone();
            less.remove(i);
            chip = chip.id(id).click(act(Do::Record(name.clone(), i))).right_click(act(Do::Keys(name.clone(), less)));
        }
        line = line.kid(chip);
    }
    let small = |ui: &mut Ui<Act>, sign| IconButton { size: 30.0, icon_size: 16.0, ..IconButton::new(id.with(sign), sign) }.build(look, ui);
    if changed && slot.is_none() {
        line = line.kid(small(ui, "undo").click(act(Do::Cli(vec!["hypr".into(), "bind".into(), name.clone(), "--reset".into()], "binds"))));
    }
    if free && slot.is_none() {
        line = line.kid(small(ui, "add").click(act(Do::Record(name, all.len()))));
    }
    line
}

struct Button<'a> {
    icon: &'static str,
    text: &'a str,
    strong: bool,
    danger: bool,
    busy: bool,
}
impl Button<'_> {
    fn build(self, look: &Look, ui: &mut Ui<Act>, id: Id, d: Do) -> El<Act> {
        let (c, m, hot) = (&look.c, &look.m, ui.hot(id));
        let (bg, ink) = if self.danger { (c.error_container, c.on_error_container) } else if self.strong { (c.primary, c.on_primary) } else if hot { (c.surface_container_highest, c.text) } else { (c.surface_container, c.text) };
        let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
        let r = ui.glide(id.with("r"), if ui.held(id) { 10.0 } else { 18.0 }, m.fast());
        let sign = if self.busy { icon("progress_activity", 17.0, 0.0, ink).turn(ui.cycle(900.0) * 360.0) } else { icon(self.icon, 17.0, 0.0, ink) };
        let e = row().h(36.0).pad_xy(13.0, 0.0).gap(7.0).middle().round(r).bg(bg).id(id).kid(sign).kid(text(self.text, Type { weight: DEMI, ..BODY }, ink));
        if self.busy { e } else { e.click(act(d)) }
    }
}
fn button<'a>(icon: &'static str, text: &'a str, strong: bool) -> Button<'a> {
    Button { icon, text, strong, danger: false, busy: false }
}

fn word<'a>(v: &'a serde_json::Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or_default()
}
fn is_on(look: &Look, v: &serde_json::Value) -> bool {
    let s = &look.s.settings.plugins;
    match word(v, "id") {
        "emoji" => s.emoji,
        "eq" => s.eq,
        "night" => s.night,
        "tablet" => s.tablet,
        "rgb" => s.rgb,
        _ => v["enabled"] == true,
    }
}
fn state(look: &Look, p: &Prefs, v: &serde_json::Value) -> (String, bool) {
    let missing: Vec<&str> = v["missing"].as_array().into_iter().flatten().filter_map(|m| m.as_str()).collect();
    let id = word(v, "id");
    if p.busy.contains(id) {
        ("Working…".into(), false)
    } else if let Some(Err(why)) = p.notes.get(id) {
        (why.clone(), true)
    } else if let Some(why) = v["broken"].as_str() {
        (format!("Broken: {why}"), true)
    } else if v["installed"] != true {
        ("Not installed".into(), false)
    } else if is_on(look, v) && !missing.is_empty() {
        (format!("Needs {}", missing.join(", ")), true)
    } else {
        (if is_on(look, v) { "On" } else { "Off" }.into(), false)
    }
}

fn plugins(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Prefs, one: Option<&serde_json::Value>, w: f32) -> (El<Act>, El<Act>) {
    let (c, m) = (&look.c, &look.m);
    let turn = ui.cycle(30_000.0) * 360.0;
    let t = ui.glide_in(id.with(("in", p.turn)), 0.0, 1.0, m.emphasized());
    let come = |e: El<Act>| e.opacity(t).shift(p.from.0 * (1.0 - t), p.from.1 * (1.0 - t));
    let mut head = row().w(w - NOTCH + 12.0).gap(16.0).middle();
    if one.is_some() {
        head = head.kid(IconButton { tonal: true, ..IconButton::new(id.with("back"), "arrow_back") }.build(look, ui).click(act(Do::Back)));
    }
    let (sign, title, about) = one.map_or(("extension", "Plugins".to_string(), "Search, install, switch, or add one from a link".to_string()), |v| (crate::plugins::sign(word(v, "icon"), "extension"), word(v, "name").into(), word(v, "what").into()));
    let shape = if one.is_some_and(|v| is_on(look, v)) { Shape::Cookie9Sided } else { Shape::Puffy };
    let plate = ui.shape(id.with("head"), shape, 64.0, c.primary_container, m.island()).turn(turn);
    let words = col().fill_w().gap(2.0).kid(text(title, Type { size: 30.0, weight: BOLD, ..BODY }, c.text)).kid(text(about, Type { lines: 3, ..BODY }, c.text_quiet).fill_w());
    head = head.kid(stack().sized(64.0, 64.0).centered().kid(plate).kid(icon(sign, 30.0, 1.0, c.on_primary_container))).kid(words);
    let mut all = col().w(w).gap(20.0);

    if let Some(v) = one {
        let (me, there) = (word(v, "id").to_string(), v["installed"] == true);
        let id = id.with(("one", me.as_str()));
        let busy = p.busy.contains(&me);
        let (say, bad) = state(look, p, v);
        let mut bar = row().fill_w().pad_all(16.0).gap(12.0).middle().round(24.0).bg(c.surface_container_high);
        let on = is_on(look, v);
        bar = if there { bar.kid(switch(look, ui, id.with("switch"), on, act(Do::SwitchPlugin(me.clone(), !on)))) } else { bar.kid(Button { busy, ..button("download", "Install", true) }.build(look, ui, id.with("install"), Do::Install(me.clone()))) };
        bar = bar.kid(text(say, Type { weight: DEMI, ..BODY }, if bad { c.error } else { c.text }).fill_w());
        if !v["update"].is_null() {
            bar = bar.kid(Button { busy, ..button("upgrade", "Update", true) }.build(look, ui, id.with("update"), Do::Update(me)));
        }
        bar = bar.kid(text(format!("v{}", word(v, "version")), SMALL, c.text_quiet));
        all = all.kid(bar);
        for g in p.now(look.s).page("plugins").into_iter().filter(|g| !g.rows.is_empty()) {
            all = all.kid(group(look, ui, id, p, g, w));
        }
        return (come(head), come(all));
    }

    let typed = p.typed("find.plugins").unwrap_or_default();
    let link = super::is_link(typed);
    let ty = FieldLook { text: BODY, ink: c.text, hint: "Search, or paste a git link to install".into(), hint_ink: c.text_quiet, accent: c.primary };
    let line = input(look, ui, id.with("find plugins"), typed, ty, |t| act(Do::Type("find.plugins", t)));
    let looking = p.busy.contains("");
    let check = Button { busy: looking, ..button("refresh", if looking { "Looking…" } else { "Check for updates" }, false) }.build(look, ui, id.with("check"), Do::CheckPlugins);
    all = all.kid(row().fill_w().h(54.0).pad([20.0, 0.0, 9.0, 0.0]).gap(12.0).middle().round(27.0).bg(c.surface_container_high).kid(icon(if link { "link" } else { "search" }, 20.0, 0.0, c.primary)).kid(line).kid(check));

    if link {
        let busy = p.busy.contains(typed);
        let (say, bad) = match p.notes.get(typed) {
            Some(Err(why)) => (why.as_str(), true),
            _ => ("A plugin runs with your rights, like any program. Install ones you trust.", false),
        };
        let words = col().fill_w().gap(2.0).kid(text(typed, Type { weight: DEMI, ..BODY }, c.on_secondary_container).fill_w()).kid(text(say, Type { lines: 3, ..SMALL }, if bad { c.error } else { c.on_secondary_container }).fill_w());
        let go = Button { busy, ..button("download", if busy { "Installing…" } else { "Install" }, true) }.build(look, ui, id.with("paste"), Do::Install(typed.into()));
        all = all.kid(row().fill_w().pad_all(18.0).gap(14.0).middle().round(24.0).bg(c.secondary_container).kid(icon("download", 24.0, 0.0, c.on_secondary_container)).kid(words).kid(go));
    }
    let list = p.plugins();
    let has = |f: &str, v: &serde_json::Value| match f {
        "on" => is_on(look, v) && v["installed"] == true,
        "off" => !is_on(look, v) && v["installed"] == true,
        "updates" => !v["update"].is_null(),
        "more" => v["installed"] != true,
        _ => true,
    };
    let news: Vec<&str> = list.iter().filter(|v| has("updates", v)).map(|v| word(v, "name")).collect();
    if !news.is_empty() {
        let go = Button { busy: list.iter().any(|v| has("updates", v) && p.busy.contains(word(v, "id"))), ..button("upgrade", if news.len() > 1 { "Update all" } else { "Update" }, true) }.build(look, ui, id.with("all"), Do::UpdateAll);
        let words = text(format!("New version of {}", news.join(", ")), Type { weight: DEMI, ..BODY }, c.on_primary_container).fill_w();
        all = all.kid(row().fill_w().h(58.0).pad([20.0, 0.0, 11.0, 0.0]).gap(12.0).middle().round(24.0).bg(c.primary_container).kid(icon("upgrade", 22.0, 0.0, c.on_primary_container)).kid(words).kid(go));
    }
    let mut chips = row().gap(8.0);
    for (key, name, sign) in [("all", "All", "apps"), ("on", "On", "toggle_on"), ("off", "Off", "toggle_off"), ("updates", "Updates", "upgrade"), ("more", "Get more", "add_circle")] {
        let (id, on, n) = (id.with(("filter", key)), p.filter == key, list.iter().filter(|v| has(key, v)).count());
        if key == "updates" && n == 0 && !on {
            continue;
        }
        let bg = ui.tint(id.with("bg"), if on { c.primary } else if ui.hot(id) { c.surface_container_highest } else { c.surface_container_high }, m.fast_ms());
        let r = ui.glide(id.with("r"), if on { 12.0 } else { 18.0 }, m.island());
        let ink = if on { c.on_primary } else { c.text };
        chips = chips.kid(row().h(36.0).pad_xy(13.0, 0.0).gap(7.0).middle().round(r).bg(bg).id(id).click(act(Do::Filter(key))).kid(icon(sign, 17.0, if on { 1.0 } else { 0.0 }, ink)).kid(text(format!("{name}  {n}"), Type { weight: DEMI, ..BODY }, ink)));
    }
    all = all.kid(chips);

    let q = typed.trim().to_lowercase();
    let fits = |v: &&serde_json::Value| {
        let adds: Vec<&str> = v["adds"].as_array().into_iter().flatten().filter_map(|a| a.as_str()).collect();
        let text = format!("{} {} {} {} {}", word(v, "name"), word(v, "what"), word(v, "category"), word(v, "author"), adds.join(" ")).to_lowercase();
        has(p.filter, v) && (link || q.split_whitespace().all(|w| text.contains(w)))
    };
    let shown: Vec<_> = list.iter().filter(fits).collect();
    if shown.is_empty() {
        let say = if list.is_empty() { "Looking…".into() } else if q.is_empty() { "Nothing here".into() } else { format!("No plugin matches “{typed}”. Have its git link? Paste it above.") };
        return (come(head), come(all.kid(row().fill_w().h(120.0).centered().kid(text(say, BODY, c.text_quiet)))));
    }
    let columns = if w > 760.0 { 2 } else { 1 };
    let each = (w - 10.0 * (columns - 1) as f32) / columns as f32;
    let mut grid = col().fill_w().gap(10.0);
    for (r, pair) in shown.chunks(columns).enumerate() {
        grid = grid.kid(row().gap(10.0).kids(pair.iter().enumerate().map(|(k, v)| card(look, ui, id, p, v, each, r * columns + k))));
    }
    (come(head), come(all.kid(grid)))
}

fn card(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Prefs, v: &serde_json::Value, w: f32, order: usize) -> El<Act> {
    let (c, m) = (&look.c, &look.m);
    let me = word(v, "id").to_string();
    let id = id.with(("card", me.as_str()));
    let (on, there, busy, hot) = (is_on(look, v), v["installed"] == true, p.busy.contains(&me), ui.hot(id));
    let t = ui.glide_in(id.with(("in", p.turn)), 0.0, 1.0, Tween::new((420.0 + 45.0 * order.min(8) as f32) * m.pace, najm_ui::anim::EXPRESSIVE));
    let bg = ui.tint(id.with("bg"), if hot { c.surface_container_highest } else { c.surface_container_high }, m.fast_ms());
    let turn = ui.glide(id.with("turn"), if hot { 40.0 } else { 0.0 }, m.island());
    let shape = if busy { Shape::SoftBurst } else if on { Shape::Cookie9Sided } else { Shape::Circle };
    let (tone, ink) = if on { (c.primary_container, c.on_primary_container) } else { (c.surface_container_highest, c.text_quiet) };
    let plate = ui.shape(id.with("shape"), shape, 46.0, tone, m.island()).turn(turn);
    let sign = stack().sized(46.0, 46.0).centered().kid(plate).kid(icon(crate::plugins::sign(word(v, "icon"), "extension"), 23.0, if on { 1.0 } else { 0.0 }, ink));
    let (say, bad) = state(look, p, v);
    let words = col().fill_w().gap(1.0).kid(text(word(v, "name"), Type { weight: BOLD, ..LARGE }, c.text).fill_w()).kid(text(say, SMALL, if bad { c.error } else { c.text_quiet }).fill_w());
    let mut head = row().fill_w().gap(13.0).middle().kid(sign).kid(words);
    head = if there { head.kid(switch(look, ui, id.with("switch"), on, act(Do::SwitchPlugin(me.clone(), !on)))) } else { head.kid(Button { busy, ..button("download", "Install", true) }.build(look, ui, id.with("install"), Do::Install(me.clone()))) };
    let by = if v["builtin"] == true { "part of najm".into() } else { format!("by {}", word(v, "author")) };
    let mut foot = row().fill_w().h(36.0).gap(8.0).middle().kid(text(format!("v{}  ·  {by}", word(v, "version")), SMALL, c.text_quiet).fill_w());
    if !v["update"].is_null() {
        foot = foot.kid(Button { busy, ..button("upgrade", "Update", true) }.build(look, ui, id.with("update"), Do::Update(me.clone())));
    }
    foot = foot.kid(button("tune", if there { "Settings" } else { "Details" }, false).build(look, ui, id.with("more"), Do::Plugin(me.clone())));
    let what = text(word(v, "what"), Type { lines: 2, ..BODY }, c.text_quiet).w(w - 36.0);
    let body = col().sized(w, 178.0).pad_all(18.0).gap(12.0).round(24.0).bg(bg).opacity(t.clamp(0.0, 1.0)).shift(0.0, (1.0 - t) * 32.0).id(id).click(act(Do::Plugin(me)));
    body.kid(head).kid(what).kid(space(1.0, 0.0).fill_h()).kid(foot)
}

fn little_bar(c: &crate::theme::Palette, style: &str, w: f32, t: f32, h: f32, dots: bool) -> Vec<El<Act>> {
    let ink = c.surface;
    if style == "band" {
        return vec![space(w, t + h).bg(ink).float((0.0, 0.0), (0.0, 0.0))];
    }
    let (y, radii) = if style == "pills" { (t + 3.0, [h / 2.0; 4]) } else { (0.0, [0.0, 0.0, h * 0.45, h * 0.45]) };
    let high = if style == "pills" { h } else { t + h };
    let edge = if style == "pills" { t + 3.0 } else { 0.0 };
    [(edge, w * 0.26), (w * 0.39, w * 0.22), (w * 0.74 - edge, w * 0.26)]
        .into_iter()
        .enumerate()
        .map(|(i, (x, wide))| {
            let mark = space(if i == 0 { 12.0 } else { 22.0 }, 4.0).round(2.0).bg(if i == 0 { c.primary } else { c.outline });
            let piece = stack().sized(wide, high).radii(radii).bg(ink);
            let piece = if dots { piece.kid(mark.float((0.5, 1.0), (0.0, -h / 2.0 + 2.0))) } else { piece };
            piece.float((0.0, 0.0), (x, y))
        })
        .collect()
}

fn styles(look: &Look, ui: &mut Ui<Act>, id: Id, w: f32) -> El<Act> {
    let (c, m) = (&look.c, &look.m);
    let mut all = row().gap(12.0);
    let each = (w - 24.0) / 3.0;
    let high = (each - 20.0) * 0.62;
    for (key, name, about) in [("islands", "Islands", "Melt out of the frame"), ("band", "Band", "The frame's top is the bar"), ("pills", "Pills", "Float off the frame")] {
        let (id, on) = (id.with(key), look.s.settings.bar.style == key);
        let bg = if on { c.secondary_container } else if ui.hot(id) { c.surface_container_highest } else { c.surface_container };
        let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
        let k = ui.glide(id.with("k"), if ui.held(id) { 0.96 } else { 1.0 }, m.island());
        let wide = each - 20.0;
        let art = stack().sized(wide, high).round(16.0).clip().bg(c.primary_container).bg_to(c.tertiary_container);
        let art = art.kids(little_bar(c, key, wide, 5.0, 15.0, false)).kid(space(wide, high).round(16.0).edge(5.0, c.surface));
        let (ink, quiet) = if on { (c.on_secondary_container, c.on_secondary_container) } else { (c.text, c.text_quiet) };
        let words = col().fill_w().gap(1.0).kid(text(name, Type { weight: DEMI, ..BODY }, ink)).kid(text(about, SMALL, quiet).fill_w());
        let seen = ui.glide(id.with("tick"), if on { 1.0 } else { 0.0 }, m.island());
        let tick = ui.shape(id.with("tick shape"), Shape::Cookie9Sided, 26.0, c.primary, m.island()).turn(-90.0 * (1.0 - seen));
        let tick = stack().sized(26.0, 26.0).centered().scale(seen.max(0.01)).opacity(seen.clamp(0.0, 1.0)).kid(tick).kid(icon("check", 16.0, 0.0, c.on_primary));
        let card = col().w(each).pad_all(10.0).gap(10.0).round(24.0).bg(bg).edge(if on { 2.0 } else { 0.0 }, c.primary).scale(k).id(id).click(act(Do::Set("bar", "style", key.into())));
        all = all.kid(card.kid(art).kid(row().fill_w().pad([4.0, 0.0, 2.0, 4.0]).gap(8.0).middle().kid(words).kid(tick)));
    }
    all
}

fn presets(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let (c, m) = (&look.c, &look.m);
    let mut all = flow().fill_w().gap(8.0);
    for (key, name, sign, about) in [
        ("crisp", "Crisp", "crop_square", "Sharp and clear, no glass"),
        ("soft", "Soft", "rounded_corner", "Round, calm, a little glass"),
        ("glass", "Glass", "blur_on", "See-through windows, deep blur"),
        ("minimal", "Minimal", "grid_on", "No gaps, no corners, all screen"),
        ("fast", "Performance", "speed", "Everything that costs frames off"),
    ] {
        let id = id.with(("preset", key));
        let hot = ui.hot(id);
        let bg = ui.tint(id.with("bg"), if hot { c.secondary_container } else { c.surface_container_high }, m.fast_ms());
        let r = ui.glide(id.with("r"), if hot { 26.0 } else { 20.0 }, m.island());
        let k = ui.glide(id.with("k"), if ui.held(id) { 0.96 } else { 1.0 }, m.fast());
        let turn = ui.glide(id.with("turn"), if hot { 40.0 } else { 0.0 }, m.island());
        let plate = ui.shape(id.with("shape"), if hot { Shape::Cookie9Sided } else { Shape::Circle }, 40.0, if hot { c.primary } else { c.primary_container }, m.island()).turn(turn);
        let sign = stack().sized(40.0, 40.0).centered().kid(plate).kid(icon(sign, 20.0, 1.0, if hot { c.on_primary } else { c.on_primary_container }));
        let words = col().fill_w().gap(1.0).kid(text(name, Type { weight: BOLD, ..BODY }, c.text)).kid(text(about, Type { size: 11.0, lines: 2, ..BODY }, c.text_quiet).fill_w());
        all = all.kid(row().sized(196.0, 76.0).pad_all(12.0).gap(10.0).middle().round(r).bg(bg).scale(k).id(id).click(act(Do::Preset(key))).kid(sign).kid(words));
    }
    all
}

fn screen(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Prefs, w: f32) -> El<Act> {
    let (c, m, s) = (&look.c, &look.m, &look.s.settings);
    let n = p.now(look.s);
    const K: f32 = 0.42;
    let (wide, high) = (w - 28.0, 280.0);
    let get = |k: &'static str| n.number(("look", k)) as f32;
    let mut soft = |name: &'static str, v: f32| ui.glide(id.with(("little", name)), v, m.fast());
    let frame = soft("frame", if s.frame.enabled { s.frame.size as f32 * K } else { 0.0 });
    let corner = soft("corner", s.frame.radius as f32 * K);
    let bar = soft("bar", s.bar.height as f32 * K);
    let (out, gap) = (soft("out", get("gapsOut") * K), soft("in", get("gapsIn") * K));
    let round = soft("round", get("rounding") * K * 1.4);
    let (edge, range) = (soft("border", get("border")), soft("range", if n.yes(("look", "shadow")) { get("shadowRange") * 0.6 } else { 0.0 }));

    let mut desk = stack().sized(wide, high).round(18.0).clip().bg(c.primary_container).bg_to(c.tertiary_container);
    if let Some(f) = look.s.walls.still() {
        desk = desk.kid(image(Source::File(f), Fit::Cover).sized(wide, high));
    }
    let top = frame + bar + 4.0 + if s.bar.style == "pills" { 6.0 } else { 0.0 };
    let (x, y) = (frame + out + 2.0, top + out);
    let full = wide - x * 2.0 - gap;
    let tall = high - y - frame - out - 2.0;
    for (i, (x, wide)) in [(x, full * 0.55), (x + full * 0.55 + gap, full * 0.45)].into_iter().enumerate() {
        let own = i == 0;
        let see = get(if own { "activeOpacity" } else { "inactiveOpacity" });
        let dots = row().gap(4.0).kids([c.error, c.tertiary, c.primary].map(|t| space(6.0, 6.0).round(3.0).bg(t)));
        let lines = [0.8, 0.55, 0.7, 0.4, 0.6].map(|k| space((wide - 20.0).max(0.0) * k, 5.0).round(2.5).bg(c.text.alpha(0.25)));
        let mut win = stack().sized(wide, tall).round(round).bg(c.surface.alpha(see)).edge(edge, if own { c.primary } else { c.outline.alpha(0.4) });
        if range > 0.0 {
            win = win.shadow(range, Color::BLACK.alpha(0.5));
        }
        win = win.kid(col().pad_all(10.0).gap(6.0).kid(dots).kids(lines));
        if !own && n.yes(("look", "dimInactive")) {
            win = win.kid(space(wide, tall).round(round).bg(Color::BLACK.alpha(get("dimStrength"))));
        }
        desk = desk.kid(win.float((0.0, 0.0), (x, y)));
    }
    desk = desk.kids(little_bar(c, &s.bar.style, wide, frame, bar, true));
    if frame > 0.0 {
        desk = desk.kid(space(wide + corner, high + corner).round(corner + frame).edge(frame + corner / 2.0, c.surface).float((0.5, 0.5), (0.0, 0.0)));
    }
    let words = if s.look.managed { "Live · najm sets these" } else { "Live · windows from your Hyprland config" };
    let tag = row().h(28.0).pad_xy(10.0, 0.0).middle().round(14.0).bg(c.surface.alpha(0.85)).kid(text(words, Type { weight: DEMI, ..SMALL }, c.text));
    stack().w(w).pad_all(14.0).round(24.0).bg(c.surface_container).kid(desk.kid(tag.float((1.0, 1.0), (-10.0 - frame, -10.0 - frame))))
}

fn glass(look: &Look, p: &Prefs, w: f32) -> El<Act> {
    const H: f32 = 220.0;
    let (c, s) = (&look.c, &look.s.settings);
    let n = p.now(look.s);
    let (blur, see) = (n.yes(("look", "blur")), n.number(("look", "activeOpacity")) as f32);
    let (frost, round) = (blur && s.look.shell_blur, n.number(("look", "rounding")) as f32);
    let mut all = stack().sized(w, H).round(24.0).clip().bg(c.primary_container).bg_to(c.tertiary_container);
    let (bar, win) = (Rect::new(24.0, 18.0, w - 48.0, 40.0), Rect::new(w * 0.3, 76.0, w * 0.4, 120.0));
    let radius = (s.bar.radius as f32).min(20.0);
    if let Some(f) = look.s.walls.still() {
        all = all.kid(image(Source::File(f.clone()), Fit::Cover).sized(w, H));
        for (r, k, yes) in [(bar, radius, frost), (win, round, blur && see < 1.0)] {
            if yes {
                let line = move |a: Rect| rounded(Rect::new(a.x + r.x, a.y + r.y, r.w, r.h), k);
                all = all.kid(cut(Source::Blurred(f.clone()), ((w / 2.0) as u32, (H / 2.0) as u32), line).sized(w, H));
            }
        }
    }
    let mut dots = row().gap(8.0).middle();
    for i in 0..5 {
        dots = dots.kid(space(if i == 0 { 26.0 } else { 12.0 }, 12.0).round(6.0).bg(if i == 0 { c.primary } else { c.outline_quiet }));
    }
    let words = format!("{:.0}% · {}", s.frame.opacity * 100.0, if frost { "frosted" } else { "clear" });
    let panel = stack().sized(bar.w, bar.h).round(radius).centered().bg(c.surface.alpha(s.frame.opacity)).kid(dots);
    let panel = panel.kid(text(words, Type { weight: DEMI, ..SMALL }, c.text).float((0.0, 0.5), (16.0, 0.0)));
    let edge = n.number(("look", "border")) as f32;
    let window = stack().sized(win.w, win.h).round(round).centered().bg(c.surface.alpha(see)).edge(edge, c.primary).kid(text(format!("Window · {:.0}%", see * 100.0), SMALL, c.text_quiet));
    all.kid(panel.float((0.0, 0.0), (bar.x, bar.y))).kid(window.float((0.0, 0.0), (win.x, win.y)))
}

fn evening(look: &Look, w: f32) -> El<Act> {
    let (c, s) = (&look.c, look.s);
    let (n, now) = (&s.settings.night, s.warmth());
    let warm = |k: u32| {
        let t = ((6500.0 - k as f32) / 4500.0).clamp(0.0, 1.0);
        Color([1.0, 1.0 - t * 0.35, 1.0 - t * 0.75, 1.0])
    };
    let (on, tone, wide) = (now.amount > 0.0, warm(n.temperature), w - 44.0);
    let mut head = row().gap(10.0).middle().kid(icon(if on { "nightlight" } else { "light_mode" }, 28.0, 1.0, if on { tone } else { c.primary }));
    head = head.kid(text(now.label(n, s.night_force), Type { size: 22.0, weight: BOLD, ..BODY }, c.text));
    if on {
        head = head.kid(text(format!("{} K", now.kelvin), BODY, c.text_quiet));
    }
    let day = wide / 1440.0;
    let parts = match (n.schedule.as_str(), now.from, now.to) {
        ("always", ..) => vec![(0, 1440)],
        (_, a, b) if a < b => vec![(a, b)],
        (_, a, b) => vec![(a, 1440), (0, b)],
    };
    let mut strip = stack().sized(wide, 34.0).round(17.0).bg(c.surface_container_highest);
    for (a, b) in parts {
        let part = space((b - a) as f32 * day, 34.0).round(17.0).bg(tone.fade(0.55)).bg_to(tone).opacity(if n.enabled { 1.0 } else { 0.3 });
        strip = strip.kid(part.float((0.0, 0.0), (a as f32 * day, 0.0)));
    }
    let at = (s.now.hour() as f32 * 60.0 + s.now.minute() as f32) * day;
    strip = strip.kid(space(4.0, 46.0).round(2.0).bg(c.primary).float((0.0, 0.0), (at - 2.0, -6.0)));
    let mut hours = stack().sized(wide, 14.0);
    for h in [0, 6, 12, 18, 24] {
        let x = (h as f32 * 60.0 * day - 16.0).clamp(0.0, wide - 32.0);
        hours = hours.kid(text(format!("{:02}:00", h % 24), Type { size: 11.0, ..BODY }, c.text_quiet).float((0.0, 0.0), (x, 0.0)));
    }
    col().w(w).pad_all(22.0).gap(8.0).round(24.0).bg(c.surface_container).kid(head).kid(space(1.0, 6.0)).kid(strip).kid(hours)
}

fn tiles(look: &Look, ui: &mut Ui<Act>, id: Id, w: f32) -> El<Act> {
    let (c, m, walls) = (&look.c, &look.m, &look.s.walls);
    const H: f32 = 86.0;
    const GAP: f32 = 10.0;
    let inner = w - 32.0;
    let columns = ((inner + GAP) / 150.0).floor().max(2.0);
    let wide = (inner - GAP * (columns - 1.0)) / columns;
    if walls.list.is_empty() {
        let say = if walls.listing { "Looking through your folders… (the first time makes thumbnails)" } else { "No pictures or videos in your folders yet" };
        return row().w(w).h(90.0).centered().round(24.0).bg(c.surface_container_high).kid(text(say, BODY, c.text_quiet));
    }
    let rows = (walls.list.len() as f32 / columns).ceil();
    let long = rows * (H + GAP) - GAP;
    let high = long.min(4.0 * (H + GAP) - GAP);
    let list = id.with("tiles");
    let from = ui.scrolled(list);
    let now = &look.s.settings.wallpaper.path;
    let mut all = stack().sized(inner, long);
    for (i, wall) in walls.list.iter().enumerate() {
        let (x, y) = ((i as f32 % columns) * (wide + GAP), (i as f32 / columns).floor() * (H + GAP));
        if y + H < from - 100.0 || y > from + high + 100.0 {
            continue;
        }
        let id = id.with(("tile", wall.path.as_str()));
        let k = ui.glide(id.with("k"), if ui.held(id) { 0.94 } else if ui.hot(id) { 1.04 } else { 1.0 }, m.island());
        let mut e = stack().sized(wide, H).round(14.0).bg(c.surface_container_highest).scale(k).id(id).click(Act::Wall(crate::wallpaper::Do::Set(wall.path.clone())));
        if let Some(t) = &wall.thumb {
            e = e.kid(image(Source::File(t.clone()), Fit::Cover).sized(wide, H).round(14.0));
        }
        if wall.video {
            e = e.kid(stack().sized(22.0, 22.0).round(11.0).bg(c.surface.alpha(0.8)).centered().kid(icon("play_arrow", 15.0, 1.0, c.text)).float((0.0, 1.0), (6.0, -6.0)));
        }
        if wall.path == *now {
            e = e.kid(space(wide, H).round(14.0).edge(3.0, c.primary));
        }
        all = all.kid(e.float((0.0, 0.0), (x, y)));
    }
    let view = if long > high { scroll(list, Axis::Y, all).sized(inner, high).round(14.0).link_ink(c.outline) } else { all };
    stack().w(w).pad_all(16.0).round(24.0).bg(c.surface_container_high).kid(view)
}

fn palette(look: &Look, w: f32) -> El<Act> {
    let (c, s) = (&look.c, &look.s.settings.colors);
    let from = if !s.preset.is_empty() { s.preset.replace('-', " ") } else if !s.source.is_empty() { format!("Your colour {}", s.source) } else { "From the wallpaper".into() };
    let all = [c.primary, c.secondary, c.tertiary, c.primary_container, c.secondary_container, c.surface_container_highest];
    let mut dots = row();
    for (i, tone) in all.into_iter().enumerate() {
        let dot = space(52.0, 52.0).round(26.0).bg(tone).edge(3.0, c.surface_container);
        dots = dots.kid(if i == 0 { dot } else { dot.pad([0.0; 4]) });
    }
    let own = s.per_wall && look.s.walls.own_colours(&look.s.settings.wallpaper.path).0;
    let about = format!("{}{}", if c.dark() { "Dark" } else { "Light" }, if own { " · this wallpaper's own" } else if s.per_wall { " · your default" } else { "" });
    let words = col().kid(text(from, Type { weight: BOLD, ..LARGE }, c.text)).kid(text(about, SMALL, c.text_quiet));
    row().w(w).h(96.0).pad_xy(20.0, 0.0).gap(20.0).middle().round(24.0).bg(c.surface_container).kid(dots).kid(filler()).kid(words)
}

fn desk(look: &Look, p: &Prefs, w: f32) -> El<Act> {
    let c = &look.c;
    let now = p.monitor(&look.s.focused_output()).map(|m| m["name"].clone());
    let spots: Vec<(Rect, &serde_json::Value)> = p.monitors().into_iter().filter(|m| m["disabled"] != true).map(|m| {
        let n = |k: &str| m[k].as_f64().unwrap_or(0.0) as f32;
        let k = n("scale").max(0.1);
        let (w, h) = (n("width") / k, n("height") / k);
        let (w, h) = if n("transform") as i32 % 2 == 1 { (h, w) } else { (w, h) };
        (Rect::new(n("x"), n("y"), w, h), m)
    }).collect();
    let mut all = stack().sized(w, 230.0).round(24.0).bg(c.surface_container);
    let Some(area) = spots.iter().map(|s| s.0).reduce(|a, b| a.join(&b)) else { return all };
    let k = ((w - 60.0) / area.w).min(182.0 / area.h);
    let (ox, oy) = ((w - area.w * k) / 2.0, (230.0 - area.h * k) / 2.0);
    for (r, m) in spots {
        let name = m["name"].as_str().unwrap_or_default();
        let on = now.as_ref().is_some_and(|n| n == name);
        let (bg, ink) = if on { (c.primary_container, c.on_primary_container) } else { (c.surface_container_highest, c.text) };
        let size = format!("{} × {} · {:.0} Hz", m["width"], m["height"], m["refreshRate"].as_f64().unwrap_or(0.0));
        let model = format!("{} {}", m["make"].as_str().unwrap_or_default(), m["model"].as_str().unwrap_or_default());
        let words = col().middle().gap(2.0).kid(text(name, Type { weight: BOLD, ..LARGE }, ink)).kid(text(size, SMALL, ink)).kid(text(model.trim(), SMALL, ink.fade(0.8)));
        let dim = (1.0 - look.s.lamps.level(&look.s.settings.display, name)) * 0.6;
        let (sw, sh) = (r.w * k - 6.0, r.h * k - 6.0);
        let e = stack().sized(sw, sh).round(14.0).clip().bg(bg).edge(2.0, if on { c.primary } else { c.outline_quiet }).centered().id(Id::new(("desk", name))).click(act(Do::Monitor(name.into())));
        all = all.kid(e.kid(words).kid(space(sw, sh).round(14.0).bg(Color::BLACK.alpha(dim))).float((0.0, 0.0), (ox + (r.x - area.x) * k + 3.0, oy + (r.y - area.y) * k + 3.0)));
    }
    all
}

fn beside(look: &Look, w: f32) -> El<Act> {
    const K: f32 = 0.085;
    let (c, s) = (&look.c, look.s);
    let t = &s.settings.tablet;
    let on = s.desk.output(crate::services::tablet::OUTPUT).is_some();
    let main = s.desk.outputs.iter().find(|o| o.name != crate::services::tablet::OUTPUT);
    let (mw, mh) = main.map_or((1920.0, 1080.0), |o| (o.area.2 as f32, o.area.3 as f32));
    let ink = if on { c.on_primary_container } else { c.text_quiet };
    let pc = col().sized(mw * K, mh * K).centered().round(10.0).bg(c.surface_container_high).kid(icon("desktop_windows", 26.0, 0.0, c.text_quiet)).kid(text(main.map_or("Screen", |o| &o.name), SMALL, c.text_quiet));
    let (tw, th) = (t.width as f32 / t.scale as f32 * K, t.height as f32 / t.scale as f32 * K);
    let pad = col().sized(tw, th).centered().gap(2.0).round(14.0).bg(if on { c.primary_container } else { Color::CLEAR }).edge(2.0, if on { c.primary } else { c.outline_quiet });
    let pad = pad.kid(icon("tablet_android", 30.0, if on { 1.0 } else { 0.0 }, ink)).kid(text(format!("{} × {}", t.width, t.height), SMALL, ink));
    let both = match t.side.as_str() {
        "left" => row().gap(10.0).middle().kid(pad).kid(pc),
        "above" => col().gap(10.0).middle().kid(pad).kid(pc),
        "below" => col().gap(10.0).middle().kid(pc).kid(pad),
        _ => row().gap(10.0).middle().kid(pc).kid(pad),
    };
    stack().sized(w, 230.0).centered().round(24.0).bg(c.surface_container).kid(both)
}

fn marked(title: &str, q: &str) -> String {
    let clean = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;");
    let low = title.to_lowercase();
    match low.find(q).filter(|_| !q.is_empty() && low.len() == title.len()) {
        Some(i) if title.is_char_boundary(i) && title.is_char_boundary(i + q.len()) => {
            format!("{}<b><a href=\"#\">{}</a></b>{}", clean(&title[..i]), clean(&title[i..i + q.len()]), clean(&title[i + q.len()..]))
        }
        _ => clean(title),
    }
}

fn search(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Prefs) -> Vec<El<Act>> {
    let (c, m, id) = (&look.c, &look.m, id.with("search"));
    let how = if p.searching { Tween::new(560.0 * m.pace, Curve::Bezier(0.3, 1.18, 0.4, 1.0)) } else { Tween::new(300.0 * m.pace, Curve::Bezier(0.4, 0.0, 0.6, 1.0)) };
    let t = ui.glide(id.with("t"), if p.searching { 1.0 } else { 0.0 }, how);
    let (Some(a), Some(b)) = (ui.place(Id::new("prefs").with("pill")), ui.place(Id::new("prefs").with("panel"))) else { return vec![] };
    if t <= 0.001 && !p.searching {
        return vec![];
    }
    let mix = |a: f32, b: f32| a + (b - a) * t;
    let (w, h) = (mix(a.w, b.w).max(a.w), mix(a.h, b.h).max(a.h));
    let r = (a.h / 2.0 + (24.0 - a.h / 2.0) * t.min(1.0)).min(h / 2.0);
    let shade = space(b.w, b.h).round(24.0).bg(Color::BLACK.alpha(0.35 * t.clamp(0.0, 1.0))).float((0.0, 0.0), (b.x, b.y));

    let q = p.query.trim().to_lowercase();
    let hits = p.hits(look.s);
    let none = !q.is_empty() && hits.is_empty();
    let shape = if none { Shape::Ghostish } else if q.is_empty() { Shape::SoftBurst } else { Shape::Cookie9Sided };
    let tone = ui.tint(id.with("lens bg"), if none { c.error_container } else { c.primary }, m.medium_ms());
    let turn = ui.glide(id.with("lens turn"), q.chars().count() as f32 * 24.0, m.island());
    let lens = ui.shape(id.with("lens"), shape, 48.0, tone, m.island()).turn(turn);
    let lens = stack().sized(48.0, 48.0).centered().kid(lens).kid(icon(if none { "search_off" } else { "search" }, 24.0, 1.0, if none { c.on_error_container } else { c.on_primary }));
    let field = id.with("field");
    if p.searching {
        ui.focus(field);
    }
    let big = Type { size: 22.0, ..BODY };
    let ty = FieldLook { text: big, ink: c.text, hint: "Search settings".into(), hint_ink: c.text_quiet.fade(0.7), accent: c.primary };
    let line = ui.field(field, &p.query, ty, |t| act(Do::Search(t))).fill_w().h(40.0);
    let count = match hits.len() {
        _ if q.is_empty() => String::new(),
        0 => "no match".into(),
        1 => "1 match".into(),
        n => format!("{n} matches"),
    };
    let esc = id.with("esc");
    let bg = ui.tint(esc.with("bg"), if ui.hot(esc) { c.surface_container_highest } else { c.surface_container_high }, m.fast_ms());
    let esc = row().h(26.0).pad_xy(8.0, 0.0).middle().round(8.0).bg(bg).id(esc).click(act(Do::Stop)).kid(text("Esc", Type { weight: DEMI, ..SMALL }, c.text_quiet));
    let first = ((t - 0.25) / 0.5).clamp(0.0, 1.0);
    let head = row().fill_w().h(76.0).pad_xy(16.0, 0.0).gap(16.0).middle().opacity(first).kid(lens).kid(line).kid(text(count, SMALL, c.text_quiet)).kid(esc);
    let rule = row().fill_w().pad_xy(16.0, 0.0).kid(space(1.0, 1.0).fill_w().bg(c.outline_quiet).opacity(first * 0.6));

    let below = if q.is_empty() { places(look, ui, id) } else { found(look, ui, id, p, &q, hits, w - 24.0, h - 77.0) };
    let sheet = col().sized(w, h).round(r).clip().bg(c.surface_container).edge(1.0, c.outline_quiet.alpha(0.6)).solid();
    let sheet = sheet.kid(head).kid(rule).kid(below.opacity(((t - 0.45) / 0.55).clamp(0.0, 1.0)));
    let mut all = vec![shade];
    if p.searching {
        all.push(stack().sized(ui.size.0, ui.size.1).click(act(Do::Stop)));
    }
    all.push(sheet.float((0.0, 0.0), (mix(a.x, b.x), mix(a.y, b.y))));
    all
}

fn places(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let (c, m) = (&look.c, &look.m);
    let mut all = flow().fill_w().gap(8.0);
    for p in super::PAGES.iter().filter(|p| super::there(p, &look.s.settings)) {
        let id = id.with(("place", p.key));
        let bg = ui.tint(id.with("bg"), if ui.hot(id) { c.secondary_container } else { c.surface_container_high }, m.fast_ms());
        let k = ui.glide(id.with("k"), if ui.held(id) { 0.94 } else { 1.0 }, m.fast());
        let chip = row().h(40.0).pad_xy(12.0, 0.0).gap(8.0).middle().round(20.0).bg(bg).scale(k).id(id).click(act(Do::Jump(p.key, p.title.into())));
        all = all.kid(chip.kid(icon(p.icon, 18.0, 0.0, c.primary)).kid(text(p.title, Type { weight: MEDIUM, ..BODY }, c.text)));
    }
    col().fill_w().pad_all(20.0).gap(12.0).kid(text("Jump to", Type { weight: MEDIUM, ..SMALL }, c.text_quiet)).kid(all)
}

#[allow(clippy::too_many_arguments)]
fn found(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Prefs, q: &str, hits: Vec<super::Hit>, w: f32, h: f32) -> El<Act> {
    let (c, m) = (&look.c, &look.m);
    const ROW: f32 = 58.0;
    let (slow, view) = (Tween::new(260.0, Curve::OutCubic), id.with("list"));
    let current = p.current.min(hits.len().saturating_sub(1));
    let (mut y, mut last) = (0.0, "");
    let (mut under, mut rows) = (None, vec![]);
    for (i, hit) in hits.into_iter().enumerate() {
        if hit.page.key != last {
            last = hit.page.key;
            let at = ui.glide(id.with(("head", last)), y, slow);
            rows.push(col().h(34.0).pad([12.0, 0.0, 0.0, 6.0]).kid(filler()).kid(text(hit.page.title, Type { weight: DEMI, ..SMALL }, c.primary)).float((0.0, 0.0), (0.0, at)));
            y += 36.0;
        }
        let (id, on) = (id.with(("hit", hit.page.key, hit.title.as_str())), i == current);
        if on {
            under = Some(y);
        }
        let at = ui.glide(id.with("y"), y, slow);
        let seen = ui.glide_in(id.with("seen"), 0.0, 1.0, Tween::new(200.0, Curve::Linear));
        let k = ui.glide_in(id.with("k"), 0.94, 1.0, Tween::new(320.0, Curve::OutBack(1.7)));
        let shape = if hit.whole { Shape::Cookie9Sided } else if on { Shape::Cookie6Sided } else { Shape::Circle };
        let tone = if on { c.primary } else if hit.whole { c.tertiary_container } else { c.surface_container_high };
        let tone = ui.tint(id.with("tone"), tone, m.fast_ms());
        let ink = if on { c.on_primary } else if hit.whole { c.on_tertiary_container } else { c.primary };
        let badge = stack().sized(38.0, 38.0).centered().kid(ui.shape(id.with("badge"), shape, 38.0, tone, m.island())).kid(icon(hit.icon, 20.0, 0.0, ink));
        let (strong, quiet, link) = if on { (c.on_secondary_container, c.on_secondary_container, c.on_secondary_container) } else { (c.text, c.text_quiet, c.primary) };
        let about = if hit.whole { format!("Open page  ·  {}", hit.about) } else { hit.about.replace('\n', "  ·  ") };
        let mut words = col().fill_w().kid(text(marked(&hit.title, q), Type { weight: MEDIUM, marked: true, ..LARGE }, strong).link_ink(link).fill_w());
        if !about.is_empty() {
            words = words.kid(text(about, SMALL, quiet).fill_w());
        }
        let go = ui.glide(id.with("go"), if on { 1.0 } else { 0.0 }, m.fast());
        let end = if hit.whole { "arrow_forward" } else { "keyboard_return" };
        let line = row().sized(w, ROW).pad([10.0, 0.0, 14.0, 0.0]).gap(14.0).middle().opacity(seen).scale(k).id(id).over(act(Do::At(i))).click(act(Do::Jump(hit.page.key, hit.title)));
        rows.push(line.kid(badge).kid(words).kid(icon(end, 20.0, 0.0, c.on_secondary_container).opacity(go)).float((0.0, 0.0), (0.0, at)));
        y += ROW + 2.0;
    }
    let mut all = stack().sized(w, y.max(1.0));
    if let Some(to) = under {
        let at = ui.glide(id.with("light"), to, Tween::new(220.0, Curve::InOutQuad));
        all = all.kid(space(w, ROW).round(18.0).bg(c.secondary_container).float((0.0, 0.0), (0.0, at)));
        if ui.now_at(id.with("last")).is_some_and(|l| l != current as f32) {
            ui.reveal(view, to - 36.0, to + ROW);
        }
        ui.glide(id.with("last"), current as f32, Tween::new(0.0, Curve::Linear));
    }
    row().pad([12.0, 8.0, 12.0, 0.0]).kid(scroll(view, Axis::Y, all.kids(rows)).sized(w, (h - 8.0).max(1.0)).link_ink(c.outline))
}
