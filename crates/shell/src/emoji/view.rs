//! What the picker looks like: `modules/emoji/EmojiPicker.qml`

use super::{Do, Picker, Row, SECTIONS, Tab, WAYS, act, places, usual_way};
use crate::act::Act;
use crate::app::{Look, Shape};
use crate::panel::{Drawer, From, Hang};
use crate::services::gifs;
use crate::theme::{BODY, SMALL};
use crate::widgets::input;
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{Axis, El, FieldLook, Ui, col, filler, flow, icon, image, row, scroll, space, stack, text};
use najm_ui::images::{Fit, Source};
use najm_ui::paint::Color;
use najm_ui::text::{BOLD, DEMI, Type};

const TINY: Type = Type { size: 11.0, ..BODY };

pub fn view(look: &Look, ui: &mut Ui<Act>) -> Option<(El<Act>, Hang)> {
    let (id, p) = (Id::new("emoji"), &look.s.emoji);
    let size = ((ui.size.0 - 160.0).min(860.0), (ui.size.1 - 140.0).min(540.0));
    let drawer = Drawer { id, from: From::Bottom, size, radius: 30.0, amount: 0.1, beyond: 20.0, open: p.open };
    drawer.build(look, ui, |ui| {
        let (id, inner) = (id.with(p.turn), (size.0 - 36.0, size.1 - 36.0 - 46.0 - 12.0));
        let top = top(look, ui, id, p);
        let under = if p.tab == Tab::Gifs { gif_page(look, ui, id, p, inner) } else { emoji_page(look, ui, id, p, inner) };
        col().pad_all(18.0).gap(12.0).kid(top).kid(under.sized(inner.0, inner.1))
    })
}

fn spin(ui: &mut Ui<Act>) -> f32 {
    ui.cycle(24_000.0) * 360.0
}

fn top(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Picker) -> El<Act> {
    let (c, m, gif) = (&look.c, &look.m, p.tab == Tab::Gifs);
    let conf = &look.s.settings.emoji;
    let field = id.with("field");
    if p.open {
        ui.focus(field);
    }
    let hint = match gif {
        true if gifs::key(conf).is_empty() => "GIF search needs a key, see below".into(),
        true => "Search GIFs".into(),
        false => format!("Search {} emoji, or :shortcode", p.all().len()),
    };
    let ty = FieldLook { text: BODY, ink: c.text, hint, hint_ink: c.text_quiet, accent: c.primary };
    let line = input(look, ui, field, &p.query, ty, |t| act(Do::Query(t)));
    let mut search = row().fill_w().h(46.0).pad([16.0, 0.0, 12.0, 0.0]).gap(10.0).middle().round(23.0).bg(c.surface_container_high);
    search = search.kid(icon(if gif { "gif_box" } else { "search" }, 20.0, 0.0, c.primary)).kid(line);
    if !gif && !p.query.is_empty() {
        search = search.kid(text(p.shown.len().to_string(), SMALL, c.text_quiet));
    }

    let mut tabs = row().h(46.0).pad_xy(4.0, 0.0).gap(2.0).middle().round(23.0).bg(c.surface_container_high);
    for (tab, name, sign) in [(Tab::Emoji, "Emoji", "mood"), (Tab::Gifs, "GIFs", "gif")] {
        let (id, on) = (id.with(("tab", tab)), p.tab == tab);
        let bg = if on { c.primary } else { c.surface_container_highest.fade(if ui.hot(id) { 1.0 } else { 0.0 }) };
        let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
        let ink = if on { c.on_primary } else { c.text };
        let tab = row().h(38.0).pad_xy(14.0, 0.0).gap(6.0).middle().round(19.0).bg(bg).id(id).click(act(Do::Tab(tab)));
        tabs = tabs.kid(tab.kid(icon(sign, 18.0, if on { 1.0 } else { 0.0 }, ink)).kid(text(name, Type { weight: DEMI, ..BODY }, ink)));
    }
    let mut all = row().fill_w().gap(10.0).kid(search).kid(tabs);
    if !gif {
        let turn = spin(ui);
        let mut tones = row().h(46.0).pad_xy(6.0, 0.0).gap(3.0).middle().round(23.0).bg(c.surface_container_high);
        for (i, tone) in ["#f7c843", "#f7dcc3", "#e3b993", "#c18a64", "#93603f", "#5a3c2c"].into_iter().enumerate() {
            let (id, on) = (id.with(("tone", i)), conf.skin as usize == i);
            let size = ui.glide(id.with("size"), if on { 26.0 } else { 18.0 }, m.island());
            let shape = if on { Shape::Cookie6Sided } else { Shape::Circle };
            let dot = ui.shape(id.with("shape"), shape, size, Color::hex(tone).unwrap_or_default(), m.island()).turn(if on { turn } else { 0.0 });
            tones = tones.kid(stack().sized(30.0, 36.0).centered().id(id).click(act(Do::Skin(i as u32))).kid(dot));
        }
        all = all.kid(tones);
    }
    all
}

// ── Emoji ───────────────────────────────────────────────────────────────

fn emoji_page(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Picker, (w, h): (f32, f32)) -> El<Act> {
    let grid = w - 52.0 - 200.0 - 24.0;
    let columns = ((grid / 52.0) as usize).max(6);
    if p.columns != columns {
        ui.emit(act(Do::Columns(columns)));
    }
    let list = id.with("list");
    let (cell, from) = (grid / columns as f32, ui.scrolled(list));
    let high = |r: &Row| if matches!(r, Row::Head(..)) { 34.0 } else { cell };
    let mut tops = Vec::with_capacity(p.rows.len());
    let long = p.rows.iter().fold(0.0, |y, r| {
        tops.push(y);
        y + high(r)
    });
    let at = tops.partition_point(|t| *t <= from + 12.0).saturating_sub(1);
    let here = p.rows.get(at).map_or("", Row::key);
    row().gap(12.0).kid(sections(look, ui, id, p, here, h)).kid(signs(look, ui, id, p, &tops, long, (cell, h)).sized(grid, h)).kid(preview(look, ui, id, p).sized(200.0, h))
}

fn sections(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Picker, here: &str, h: f32) -> El<Act> {
    let (c, m) = (&look.c, &look.m);
    let each = ((h - 40.0) / SECTIONS.len() as f32).min(40.0);
    let mut all = col().sized(52.0, h).centered().gap(2.0).round(26.0).bg(c.surface_container);
    for s in &SECTIONS {
        let (id, on) = (id.with(("section", s.key)), here == s.key);
        let there = p.rows.iter().any(|r| r.key() == s.key);
        let bg = if on { c.secondary_container } else { c.surface_container_highest.fade(if ui.hot(id) { 1.0 } else { 0.0 }) };
        let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
        let ink = if on { c.on_secondary_container } else { c.text_quiet };
        let size = each.min(38.0);
        let plate = stack().sized(38.0, size).round(size / 2.0).bg(bg).centered().kid(icon(s.icon, 20.0, if on { 1.0 } else { 0.0 }, ink));
        let mut e = stack().sized(44.0, each).centered().opacity(if there { 1.0 } else { 0.35 }).kid(plate);
        if there && p.query.is_empty() {
            e = e.id(id).click(act(Do::ToSection(s.key)));
        }
        all = all.kid(e);
    }
    all
}

fn signs(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Picker, tops: &[f32], long: f32, (cell, h): (f32, f32)) -> El<Act> {
    let (c, m, skin) = (&look.c, &look.m, look.s.settings.emoji.skin);
    let list = id.with("list");
    if p.shown.is_empty() && p.emojis.is_some() {
        return stack().centered().kid(text(format!("No emoji for “{}”", p.query), BODY, c.text_quiet));
    }
    // Bring the chosen one into view when it is another, and a section when it is asked for
    let still = Tween::new(0.0, Curve::Linear);
    if ui.now_at(id.with("last")).is_some_and(|l| l != p.current as f32) {
        let top = tops.get(p.row_of(p.current)).copied().unwrap_or(0.0);
        ui.reveal(list, top, top + cell);
    }
    ui.glide(id.with("last"), p.current as f32, still);
    if ui.now_at(id.with("jump")).is_some_and(|j| j != p.jump.0 as f32)
        && let Some(i) = p.rows.iter().position(|r| r.key() == p.jump.1)
    {
        ui.scroll_to(list, tops[i]);
    }
    ui.glide(id.with("jump"), p.jump.0 as f32, still);

    let (from, turn) = (ui.scrolled(list), spin(ui));
    let mut all = stack().fill_w().h(long.max(1.0));
    for (r, top) in p.rows.iter().zip(tops) {
        if top + cell < from - 200.0 || *top > from + h + 200.0 {
            continue;
        }
        let items = match r {
            Row::Head(name, _) => {
                let name = text(name, Type { weight: BOLD, ..SMALL }, c.primary);
                all = all.kid(col().h(34.0).pad([6.0, 0.0, 0.0, 6.0]).kid(filler()).kid(name).float((0.0, 0.0), (0.0, *top)));
                continue;
            }
            Row::Signs(s, _) => s,
        };
        for (k, i) in items.clone().enumerate() {
            let e = &p.all()[p.shown[i]];
            let id = id.with(("sign", i));
            let (on, hot) = (p.current == i, ui.hot(id));
            let size = ui.glide(id.with("size"), if ui.held(id) { 0.85 } else if on || hot { 1.18 } else { 1.0 }, m.island());
            let mut e1 = stack().sized(cell, cell).centered().id(id).enter(act(Do::Current(i))).click(act(Do::Pick(i, false))).right_click(act(Do::Pick(i, true)));
            if on || hot {
                let (shape, tone) = if on { (Shape::Cookie9Sided, c.primary_container) } else { (Shape::Circle, c.surface_container_highest) };
                e1 = e1.kid(ui.shape(id.with("shape"), shape, cell - 4.0, tone, m.island()).turn(if on { turn } else { 0.0 }));
            }
            let sign = text(e.glyph(skin), Type { size: (cell * 0.56).round(), ..BODY }, c.text).scale(size);
            all = all.kid(e1.kid(sign).float((0.0, 0.0), (k as f32 * cell, *top)));
        }
    }
    scroll(list, Axis::Y, all).link_ink(c.outline)
}

fn keys(look: &Look, all: &[(&str, &str)]) -> El<Act> {
    let c = &look.c;
    flow().fill_w().gap(6.0).kids(all.iter().map(|(key, what)| {
        let key = row().h(20.0).pad_xy(5.0, 0.0).middle().round(6.0).bg(c.surface_container_highest).kid(text(*key, Type { weight: DEMI, ..TINY }, c.text));
        row().gap(4.0).middle().kid(key).kid(text(*what, TINY, c.text_quiet))
    }))
}

fn preview(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Picker) -> El<Act> {
    let (c, skin) = (&look.c, look.s.settings.emoji.skin);
    let mut all = col().pad_all(16.0).gap(8.0).middle().round(24.0).bg(c.surface_container);
    if let Some(e) = p.focused() {
        let mut name = e.name.chars();
        let name: String = name.next().map(|f| f.to_uppercase().chain(name).collect()).unwrap_or_default();
        all = all.kid(stack().fill_w().h(112.0).centered().kid(text(e.glyph(skin), Type { size: 84.0, ..BODY }, c.text)));
        all = all.kid(text(name, Type { weight: DEMI, lines: 0, centered: true, ..BODY }, c.text).w(168.0));
        if !e.codes.is_empty() {
            let codes = e.codes.iter().map(|c| format!(":{c}:")).collect::<Vec<_>>().join("  ");
            all = all.kid(text(codes, Type { centered: true, ..SMALL }, c.text_quiet).w(168.0));
        }
        if !e.tones.is_empty() {
            all = all.kid(row().kids(e.tones.iter().enumerate().map(|(i, t)| {
                let id = id.with(("other", i));
                let bg = if skin as usize == i + 1 { c.secondary_container } else if ui.hot(id) { c.surface_container_highest } else { Color::CLEAR };
                let plate = stack().sized(30.0, 32.0).round(10.0).bg(bg).centered().kid(text(t, Type { size: 20.0, ..BODY }, c.text));
                stack().sized(32.0, 34.0).centered().id(id).click(act(Do::PickSign(t.clone()))).kid(plate)
            })));
        }
    }
    all.kid(space(1.0, 0.0).fill_h()).kid(keys(look, &[("↵", "copy"), ("⇧↵", "copy, stay"), ("Tab", "GIFs"), ("^T", "skin tone")]))
}

// ── GIFs ────────────────────────────────────────────────────────────────

fn pill(look: &Look, ui: &mut Ui<Act>, id: Id, sign: &'static str, name: &str, strong: bool, d: Do) -> El<Act> {
    let c = &look.c;
    let bg = if strong { c.primary } else if ui.hot(id) { c.surface_container_highest } else { c.surface_container_high };
    let ink = if strong { c.on_primary } else { c.text };
    let e = row().h(40.0).pad_xy(14.0, 0.0).gap(8.0).middle().round(20.0).bg(bg).id(id).click(act(d));
    e.kid(icon(sign, 18.0, 0.0, ink)).kid(text(name, Type { weight: DEMI, ..BODY }, ink))
}

fn no_key(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let c = &look.c;
    let turn = spin(ui);
    let plate = ui.shape(id.with("key"), Shape::Cookie9Sided, 72.0, c.primary_container, look.m.island()).turn(turn);
    let sign = stack().sized(72.0, 72.0).centered().kid(plate).kid(icon("gif", 36.0, 0.0, c.on_primary_container));
    let why = "Google closed Tenor's API in 2026. Make a free key at Klipy (or GIPHY), then paste it in Settings › Emoji & GIFs.";
    let buttons = row().gap(8.0).kid(pill(look, ui, id.with("get"), "key", "Get a Klipy key", false, Do::Link("https://partner.klipy.com/api-keys")));
    let buttons = buttons.kid(pill(look, ui, id.with("set"), "tune", "Settings", true, Do::Link("emoji")));
    let words = text(why, Type { lines: 0, centered: true, ..BODY }, c.text_quiet).w(460.0);
    let all = col().gap(12.0).middle().kid(sign).kid(text("GIF search needs a free key", Type { size: 16.0, weight: DEMI, ..BODY }, c.text));
    stack().centered().kid(all.kid(words).kid(buttons))
}

fn gif_page(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Picker, (w, h): (f32, f32)) -> El<Act> {
    let (c, m, conf) = (&look.c, &look.m, &look.s.settings.emoji);
    if gifs::key(conf).is_empty() {
        return no_key(look, ui, id);
    }
    let list = id.with(("gifs", p.query.as_str()));
    let (at, long) = places(&p.gifs, w);
    let from = ui.scrolled(list);
    if ui.now_at(id.with("last gif")).is_some_and(|l| l != p.gif as f32)
        && let Some(q) = at.get(p.gif)
    {
        ui.reveal(list, q.y, q.y + q.h + 8.0);
    }
    ui.glide(id.with("last gif"), p.gif as f32, Tween::new(0.0, Curve::Linear));
    // more before the end is reached
    if !p.gifs.is_empty() && from + h > long - 400.0 && !p.loading && !p.next.is_empty() {
        ui.emit(act(Do::MoreGifs));
    }

    let mut all = stack().fill_w().h(long + 20.0);
    for (i, (g, q)) in p.gifs.iter().zip(&at).enumerate() {
        if q.y + q.h < from - 200.0 || q.y > from + h + 200.0 {
            continue;
        }
        let id = id.with(("gif", &g.id));
        let size = ui.glide(id.with("size"), if ui.held(id) { 0.96 } else { 1.0 }, m.island());
        let mut e = stack().sized(q.w, q.h).round(16.0).bg(c.surface_container_high).scale(size).id(id);
        e = e.enter(act(Do::Gif(i))).click(act(Do::PickGif(false))).right_click(act(Do::Menu(Some(i))));
        if let Some(t) = p.thumbs.get(&g.id) {
            e = e.kid(image(Source::Moving(t.clone()), Fit::Cover).sized(q.w, q.h).round(16.0));
        }
        if p.gif == i {
            e = e.kid(stack().sized(q.w, q.h).round(16.0).edge(3.0, c.primary));
        }
        let (busy, done) = (p.busy.as_ref().is_some_and(|b| b.0 == g.id), p.done.as_ref() == Some(&g.id));
        let seen = ui.glide(id.with("veil"), if busy || done { 1.0 } else { 0.0 }, m.fast());
        if seen > 0.0 {
            let (shape, tone, ink, sign) = if done { (Shape::Cookie9Sided, c.primary, c.on_primary, "check") } else { (Shape::SoftBurst, c.primary_container, c.on_primary_container, "hourglass_top") };
            let turn = spin(ui) * 4.0;
            let plate = ui.shape(id.with("mark"), shape, 56.0, tone, m.island()).turn(turn);
            e = e.kid(stack().sized(q.w, q.h).round(16.0).bg(c.surface.fade(0.72)).opacity(seen).centered().kid(plate).kid(icon(sign, 26.0, 1.0, ink)));
        }
        let more = id.with("more");
        let shown = ui.glide(more.with("seen"), if ui.hot(id) || p.menu == Some(i) { 1.0 } else { 0.0 }, m.fast());
        if shown > 0.0 {
            let (bg, ink) = if ui.hot(more) { (c.primary, c.on_primary) } else { (c.surface.fade(0.85), c.text) };
            let b = stack().sized(34.0, 34.0).round(17.0).bg(bg).opacity(shown).centered().id(more).click(act(Do::Menu(Some(i))));
            e = e.kid(b.kid(icon("more_horiz", 20.0, 0.0, ink)).float((1.0, 0.0), (-8.0, 8.0)));
        }
        all = all.kid(e.float((0.0, 0.0), (q.x, q.y)));
    }
    let mut page = stack().kid(scroll(list, Axis::Y, all).sized(w, h).link_ink(c.outline));
    if p.gifs.is_empty() {
        let none = format!("No GIFs for “{}”", p.query);
        let say = if p.loading { "Looking…" } else if !p.error.is_empty() { &p.error } else if p.query.is_empty() { "" } else { &none };
        page = page.kid(text(say, BODY, if p.error.is_empty() { c.text_quiet } else { c.error }).float((0.5, 0.5), (0.0, 0.0)));
    }
    if !p.gifs.is_empty() || !p.status.is_empty() {
        let by = if conf.gif_provider == "giphy" { "Powered by GIPHY" } else { "Powered by KLIPY" };
        let hint = format!("↵ {}  ·  right-click or Alt+↵ for stickers, video, link…  ·  {by}", WAYS[usual_way(conf)].name.to_lowercase());
        let (bg, ink) = if p.failed {
            (c.error_container, c.on_error_container)
        } else if !p.status.is_empty() {
            (c.primary_container, c.on_primary_container)
        } else {
            (c.surface_container_highest.fade(0.94), c.text_quiet)
        };
        let bg = ui.tint(id.with("say"), bg, m.fast_ms());
        let (say, weight) = if p.status.is_empty() { (hint.as_str(), BODY.weight) } else { (p.status.as_str(), DEMI) };
        let line = row().h(32.0).pad_xy(14.0, 0.0).middle().round(16.0).bg(bg).kid(text(say, Type { weight, ..SMALL }, ink).max_w(w - 48.0));
        page = page.kid(line.float((0.5, 1.0), (0.0, 0.0)));
    }
    if let Some(q) = p.menu.and_then(|i| at.get(i)) {
        // beside it where there is room, and never outside
        const W: f32 = 290.0;
        const H: f32 = WAYS.len() as f32 * 48.0 + 10.0;
        let right = q.x + q.w + 8.0;
        let x = if right + W <= w { right } else if q.x >= W + 8.0 { q.x - W - 8.0 } else { (q.x + (q.w - W) / 2.0).clamp(0.0, w - W) };
        let y = (q.y - from).clamp(0.0, (h - H).max(0.0));
        page = page.kid(stack().sized(w, h).click(act(Do::Menu(None))).scroll(|_| act(Do::Menu(None))));
        page = page.kid(menu(look, ui, id.with(("menu", p.menu)), p, W).float((0.0, 0.0), (x, y)));
    }
    page
}

fn menu(look: &Look, ui: &mut Ui<Act>, id: Id, p: &Picker, w: f32) -> El<Act> {
    let (c, usual) = (&look.c, usual_way(&look.s.settings.emoji));
    let size = ui.glide_in(id.with("size"), 0.9, 1.0, look.m.island());
    let mut all = col().w(w).pad_all(6.0).gap(2.0).round(22.0).bg(c.surface_container_highest).scale(size).solid();
    for (i, way) in WAYS.iter().enumerate() {
        let on = p.menu_at == i;
        let (ink, quiet) = if on { (c.on_secondary_container, c.on_secondary_container) } else { (c.text, c.text_quiet) };
        let name = if i == usual { format!("{}  ·  ↵", way.name) } else { way.name.into() };
        let words = col().fill_w().kid(text(name, Type { weight: DEMI, ..BODY }, ink).fill_w()).kid(text(way.note, TINY, quiet).fill_w());
        let line = row().fill_w().h(46.0).pad_xy(12.0, 0.0).gap(12.0).middle().round(16.0).bg(if on { c.secondary_container } else { Color::CLEAR });
        let line = line.id(id.with(i)).enter(act(Do::MenuAt(i))).click(act(Do::Act(Some(i), false)));
        let sign = icon(way.icon, 20.0, if on { 1.0 } else { 0.0 }, if on { c.on_secondary_container } else { c.primary });
        all = all.kid(line.kid(sign).kid(words).kid(text((i + 1).to_string(), SMALL, c.text_quiet)));
    }
    all
}
