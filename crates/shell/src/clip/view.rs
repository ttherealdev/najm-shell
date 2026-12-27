//! What the clipboard looks like: `modules/clip/ClipBoard.qml`

use super::{Clips, Do, FILTERS, Filter, act};
use crate::act::Act;
use crate::app::{Look, Shape};
use crate::notifs::ago;
use crate::panel::{Drawer, From, Hang};
use crate::services::clip::{Entry, Kind};
use crate::theme::{BODY, SMALL};
use crate::widgets::input;
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{Axis, El, FieldLook, Ui, col, filler, flow, icon, image, row, scroll, stack, text};
use najm_ui::images::{Fit, Source};
use najm_ui::paint::Color;
use najm_ui::text::{BOLD, DEMI, Face, Type};

const MONO: Type = Type { face: Face::Mono, ..BODY };

pub fn view(look: &Look, ui: &mut Ui<Act>) -> Option<(El<Act>, Hang)> {
    let id = Id::new("clip");
    let size = ((ui.size.0 - 160.0).min(1040.0), (ui.size.1 - 160.0).min(560.0));
    let drawer = Drawer { id, from: From::Bottom, size, radius: 30.0, amount: 0.1, beyond: 20.0, open: look.s.clips.open };
    drawer.build(look, ui, |ui| {
        let c = &look.s.clips;
        row().pad_all(18.0).gap(16.0).kid(list(look, ui, id.with(c.turn), c).w(400.0).fill_h()).kid(one(look, ui, id, c, size.0 - 452.0).fill_w().fill_h())
    })
}

/// How each kind looks: icon, shape, name, colours
fn kind(look: &Look, k: Kind) -> (&'static str, Shape, &'static str, Color, Color) {
    let c = &look.c;
    match k {
        Kind::Image => ("image", Shape::Square, "Image", c.tertiary_container, c.on_tertiary_container),
        Kind::Link => ("link", Shape::Clover4Leaf, "Link", c.primary, c.on_primary),
        Kind::Colour => ("palette", Shape::Sunny, "Colour", c.secondary_container, c.on_secondary_container),
        Kind::Code => ("code", Shape::Cookie6Sided, "Code", c.tertiary_container, c.on_tertiary_container),
        Kind::File => ("folder", Shape::Arch, "File", c.secondary_container, c.on_secondary_container),
        Kind::Text => ("notes", Shape::Circle, "Text", c.primary_container, c.on_primary_container),
    }
}
// ── The list ────────────────────────────────────────────────────────────

fn list(look: &Look, ui: &mut Ui<Act>, id: Id, s: &Clips) -> El<Act> {
    let (c, m) = (&look.c, &look.m);
    let field = id.with("field");
    if s.open {
        ui.focus(field);
    }
    let ty = FieldLook { text: BODY, ink: c.text, hint: format!("Search {} clips", s.all.len()), hint_ink: c.text_quiet, accent: c.primary };
    let line = input(look, ui, field, &s.query, ty, |t| act(Do::Query(t)));
    let mut search = row().fill_w().h(46.0).pad([16.0, 0.0, 10.0, 0.0]).gap(10.0).middle().round(23.0).bg(c.surface_container_high);
    search = search.kid(icon("content_paste_search", 20.0, 0.0, c.primary)).kid(line);
    if s.results.len() != s.all.len() {
        search = search.kid(text(s.results.len().to_string(), SMALL, c.text_quiet));
    }

    let mut chips = flow().fill_w().gap(6.0);
    for (f, name, sign) in FILTERS {
        if f != Filter::All && s.count(f) == 0 {
            continue;
        }
        let (id, on) = (id.with(("filter", f)), s.filter == f);
        let r = ui.glide(id.with("r"), if on { 10.0 } else { 16.0 }, m.island());
        let bg = if on { c.secondary_container } else if ui.hot(id) { c.surface_container_highest } else { c.surface_container_high };
        let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
        let (ink, quiet) = if on { (c.on_secondary_container, c.on_secondary_container) } else { (c.text, c.text_quiet) };
        let chip = row().h(32.0).pad_xy(10.0, 0.0).gap(5.0).middle().round(r).bg(bg).id(id).click(act(Do::Filter(f)));
        chips = chips.kid(chip.kid(icon(sign, 16.0, 0.0, quiet)).kid(text(name, Type { weight: DEMI, ..SMALL }, ink)));
    }

    // Only those that can be seen are made: there may be hundreds
    const ROW: f32 = 58.0;
    const STEP: f32 = ROW + 4.0;
    let view = id.with(("list", s.filter));
    let (from, room) = (ui.scrolled(view), ui.place(view).map_or(400.0, |r| r.h));
    if ui.now_at(id.with("last")) != Some(s.current as f32) {
        ui.reveal(view, s.current as f32 * STEP, s.current as f32 * STEP + ROW);
    }
    ui.glide(id.with("last"), s.current as f32, Tween::new(0.0, Curve::Linear));
    let mut rows = stack().fill_w().h((s.results.len() as f32 * STEP).max(1.0));
    if !s.results.is_empty() {
        let y = ui.glide(id.with(("light", s.filter)), s.current as f32 * STEP, m.fast());
        rows = rows.kid(stack().fill_w().h(ROW).round(18.0).bg(c.secondary_container).float((0.0, 0.0), (0.0, y)));
    }
    let first = ((from - 200.0) / STEP).max(0.0) as usize;
    let last = ((from + room + 200.0) / STEP) as usize + 1;
    for (i, n) in s.results.iter().enumerate().take(last).skip(first) {
        let e = &s.all[*n];
        rows = rows.kid(entry(look, ui, id.with(("entry", e.id)), e, i, i == s.current).h(ROW).float((0.0, 0.0), (0.0, i as f32 * STEP)));
    }
    col().gap(10.0).kid(search).kid(chips).kid(scroll(view, Axis::Y, rows).fill_w().fill_h().link_ink(c.outline))
}

fn entry(look: &Look, ui: &mut Ui<Act>, id: Id, e: &Entry, i: usize, on: bool) -> El<Act> {
    let c = &look.c;
    let (sign, shape, name, tone, ink) = kind(look, e.kind);
    let face = if e.kind == Kind::Image {
        let picture = image(Source::File((&e.path).into()), Fit::Cover).sized(40.0, 40.0).round(12.0);
        stack().sized(40.0, 40.0).round(12.0).bg(c.surface_container_highest).kid(picture)
    } else {
        let colour = e.colour().filter(|_| e.kind == Kind::Colour);
        let plate = ui.shape(id.with("shape"), shape, 40.0, colour.unwrap_or(tone), look.m.island());
        stack().sized(40.0, 40.0).centered().kid(plate).kids(colour.is_none().then(|| icon(sign, 18.0, 0.0, ink)))
    };
    let (ink, quiet) = if on { (c.on_secondary_container, c.on_secondary_container) } else { (c.text, c.text_quiet) };
    let words = if e.kind == Kind::Image { format!("Image  {} × {}", e.w, e.h) } else { e.text.split_whitespace().collect::<Vec<_>>().join(" ") };
    let ty = Type { weight: if on { DEMI } else { BODY.weight }, ..if e.kind == Kind::Code { MONO } else { BODY } };
    let about = text(format!("{name}  ·  {}", ago(e.time)), Type { size: 11.0, ..BODY }, quiet.fade(0.8));
    let words = col().fill_w().gap(1.0).kid(text(words, ty, ink).fill_w()).kid(about);
    let bg = if ui.hot(id) && !on { c.surface_container_high } else { Color::CLEAR };
    let line = row().fill_w().pad([10.0, 0.0, 12.0, 0.0]).gap(12.0).middle().round(18.0).bg(bg).id(id).click(act(Do::Click(i))).middle_click(act(Do::Forget(Some(i))));
    line.kid(face).kid(words).kids(e.pinned.then(|| icon("push_pin", 16.0, 1.0, c.primary)))
}

// ── The one that is looked at ───────────────────────────────────────────

fn size(b: u64) -> String {
    match b {
        0..1024 => format!("{b} B"),
        1024..1_048_576 => format!("{:.0} KB", b as f64 / 1024.0),
        _ => format!("{:.1} MB", b as f64 / 1_048_576.0),
    }
}
fn hex(c: Color) -> String {
    let [r, g, b, _] = c.0.map(|v| (v * 255.0).round() as u8);
    format!("#{r:02X}{g:02X}{b:02X}")
}

fn one(look: &Look, ui: &mut Ui<Act>, id: Id, s: &Clips, width: f32) -> El<Act> {
    let (c, m) = (&look.c, &look.m);
    let spin = ui.cycle(30_000.0) * 360.0;
    let card = stack().round(24.0).clip().bg(c.surface_container);
    let Some(e) = s.entry() else {
        let on = look.s.settings.clip.enabled;
        let words = if !on { "Clipboard history is off (Settings → Notifications)" } else if !s.query.is_empty() { "Nothing matches" } else { "Copy something and it lands here" };
        let sign = icon(if on { "content_paste_off" } else { "block" }, 48.0, 0.0, c.text_quiet.fade(0.6));
        return card.kid(col().gap(10.0).middle().kid(sign).kid(text(words, BODY, c.text_quiet)).float((0.5, 0.5), (0.0, 0.0)));
    };
    let (sign, shape, name, tone, ink) = kind(look, e.kind);
    let colour = e.colour().filter(|_| e.kind == Kind::Colour);
    let faded = ui.tint(id.with("behind"), tone, m.medium_ms());
    let behind = ui.shape(id.with("big"), shape, 360.0, faded, m.island()).turn(spin).opacity(0.08).float((1.0, 1.0), (90.0, 90.0));

    let plate = ui.shape(id.with("sign"), shape, 44.0, colour.unwrap_or(tone), m.island()).turn(spin);
    let plate = stack().sized(44.0, 44.0).centered().kid(plate).kids(colour.is_none().then(|| icon(sign, 20.0, 0.0, ink)));
    let about = match e.kind {
        Kind::Image => format!("{} × {}  ·  {}", e.w, e.h, size(e.bytes)),
        Kind::Link => e.host().into(),
        Kind::Colour => colour.map_or(String::new(), hex),
        _ if e.lines > 1 => format!("{} characters  ·  {} lines", e.chars, e.lines),
        _ => format!("{} characters", e.chars),
    };
    let title = col().fill_w().kid(text(name, Type { size: 16.0, weight: BOLD, ..BODY }, c.text)).kid(text(format!("{about}  ·  {}", ago(e.time)), SMALL, c.text_quiet).fill_w());
    let head = row().fill_w().gap(12.0).middle().kid(plate).kid(title);

    let inner = width - 40.0;
    let middle = match e.kind {
        Kind::Image => image(Source::File((&e.path).into()), Fit::Contain).fill_w().fill_h(),
        Kind::Colour => {
            let c1 = colour.unwrap_or_default();
            let sun = ui.shape(id.with("sun"), Shape::Sunny, 150.0, c1, m.island()).turn(spin);
            let [r, g, b, _] = c1.0.map(|v| (v * 255.0).round() as u8);
            let words = text(format!("{}   ·   rgb({r}, {g}, {b})", hex(c1)), MONO, c.text_quiet);
            col().fill_w().fill_h().centered().gap(14.0).kid(sun).kid(words)
        }
        Kind::Link => {
            let host = text(e.host(), Type { size: 30.0, weight: BOLD, centered: true, ..BODY }, c.primary).w(inner);
            let whole = text(s.text(), Type { lines: 4, centered: true, ..BODY }, c.text_quiet).w(inner);
            col().fill_w().fill_h().centered().gap(8.0).kid(host).kid(whole)
        }
        kind => {
            let code = kind == Kind::Code;
            let size = if code { 12.0 } else if e.chars < 80 { 22.0 } else { 14.0 };
            let face = if kind == Kind::Text { Face::Sans } else { Face::Mono };
            let pad = if code { 14.0 } else { 2.0 };
            // A novel would take long to lay out, and nobody reads it here
            let shown: String = s.text().chars().take(20_000).collect();
            let words = text(shown, Type { size, face, lines: 0, line_height: 1.15, ..BODY }, c.text).w(inner - pad * 2.0);
            let page = stack().pad_all(pad).round(14.0).bg(if code { c.surface_container_highest.fade(0.6) } else { Color::CLEAR }).kid(words);
            scroll(id.with(("page", e.id)), Axis::Y, page).fill_w().fill_h().link_ink(c.outline)
        }
    };

    let mut button = |sign, name: &str, hint: &str, filled: bool, d: Do| {
        let id = id.with(("button", hint));
        let bg = if filled { c.primary } else if ui.hot(id) { c.surface_container_highest } else { c.surface_container_high };
        let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
        let r = ui.glide(id.with("r"), if ui.held(id) { 12.0 } else { 20.0 }, m.fast());
        let (ink, quiet) = if filled { (c.on_primary, c.on_primary) } else { (c.text, c.text_quiet) };
        let b = row().h(40.0).pad_xy(13.0, 0.0).gap(7.0).middle().round(r).bg(bg).id(id).click(act(d));
        b.kid(icon(sign, 18.0, 0.0, ink)).kid(text(name, Type { weight: DEMI, ..BODY }, ink)).kid(text(hint, Type { size: 10.0, ..BODY }, quiet.fade(0.6)))
    };
    let mut buttons = row().fill_w().gap(8.0).middle().kid(button("content_copy", "Copy", "Enter", true, Do::Pick));
    buttons = match e.kind {
        Kind::Image => buttons.kid(button("edit", "Edit", "Ctrl+O", false, Do::Use)),
        Kind::Link | Kind::File => buttons.kid(button("open_in_new", "Open", "Ctrl+O", false, Do::Use)),
        _ => buttons,
    };
    buttons = buttons.kid(button("push_pin", if e.pinned { "Unpin" } else { "Pin" }, "Ctrl+P", false, Do::Pin)).kid(filler().h(1.0));
    buttons = buttons.kid(button("delete", "Forget", "Del", false, Do::Forget(None)));
    card.kid(behind).kid(col().fill_w().fill_h().pad_all(20.0).gap(14.0).kid(head).kid(middle).kid(buttons))
}
