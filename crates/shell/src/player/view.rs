//! What the player looks like: `modules/MediaDrawer.qml` and `modules/player/`

use super::{Do, Music, act};
use crate::act::Act;
use crate::app::{Look, Shape};
use crate::panel::{Drawer, From, Hang};
use crate::services::lyrics::Lyrics;
use crate::services::media::{self, Loop, Player};
use crate::theme::{BODY, Palette, SMALL};
use najm_ui::anim::{Curve, EMPHASIZED, EXPRESSIVE, Id, SPRING, Tween};
use najm_ui::el::{Axis, El, Ui, col, draw, icon, image, row, scroll, stack, text};
use najm_ui::images::{Fit, Source};
use najm_ui::paint::{Color, Rect};
use najm_ui::text::{BOLD, DEMI, Type};

const W: f32 = 760.0;
const H: f32 = 500.0;
const R: f32 = 30.0;
const PAD: f32 = 22.0;
const ART: f32 = 230.0;
const STAGE: f32 = PAD + 44.0;
const STAGE_H: f32 = ART + 60.0;

/// What the parts of the card share
struct Card<'a> {
    look: &'a Look<'a>,
    m: &'a Music,
    /// The colours of the picture
    c: Palette,
    id: Id,
}

pub fn view(look: &Look, ui: &mut Ui<Act>) -> (El<Act>, Option<(El<Act>, Hang)>) {
    let m = &look.s.music;
    let id = Id::new("player");
    let c = m.palette.as_deref().unwrap_or(&look.c).tinted(ui, id.with("colours"), 500.0 * look.m.pace);
    let edge = edge(look, ui, &c, ui.now_at(id.with("away")).unwrap_or(1.0));
    let drawer = Drawer { id, from: From::Left, size: (W, H), radius: R, amount: 0.2, beyond: 5.0, open: m.shown() };
    let panel = drawer.build(look, ui, |ui| {
        let card = card(ui, &Card { look, m, c, id });
        card.enter(act(Do::Card(true))).leave(act(Do::Card(false))).pull(|p| act(Do::Pull(p.x.min(0.0))))
    });
    (edge, panel)
}

fn edge(look: &Look, ui: &mut Ui<Act>, c: &Palette, away: f32) -> El<Act> {
    let (m, id) = (&look.m, Id::new("player edge"));
    let hot = ui.hot(id);
    let w = ui.glide(id.with("w"), if hot { 5.0 } else { 3.0 }, m.island());
    let h = ui.glide(id.with("h"), if hot { 72.0 } else { 44.0 }, m.island());
    let playing = look.s.music.player().is_some_and(|p| p.playing);
    let seen = if hot { 0.9 } else if playing { 0.5 } else { 0.3 };
    let handle = stack().sized(w, h).round(w / 2.0).bg(c.primary).opacity(away.clamp(0.0, 1.0) * seen);
    let strip = stack().sized(m.frame + 6.0, H + m.frame_radius * 2.0).id(id).enter(act(Do::Edge(true))).leave(act(Do::Edge(false)));
    let strip = strip.click(act(Do::Pin)).pull(|p| act(Do::Pull(p.x))).scroll(|steps| act(Do::VolumeBy(0.05 * steps.signum())));
    stack().fill_w().fill_h().kid(strip.kid(handle.float((0.0, 0.5), (m.frame + 1.0, 0.0))).float((0.0, 0.5), (0.0, 0.0)))
}

fn at(x: f32, y: f32, e: El<Act>) -> El<Act> {
    e.float((0.0, 0.0), (x, y))
}

fn card(ui: &mut Ui<Act>, k: &Card) -> El<Act> {
    let (c, m) = (&k.c, k.m);
    // Only the right corners are round: the left ones lie outside
    let mut back = stack().sized(W + R, H - 2.0).round(R - 1.0).clip().bg(c.surface_container);
    if let Some(a) = &m.art {
        back = back.kid(image(Source::Blurred(a.clone()), Fit::Cover).fill_w().fill_h().opacity(0.55));
    }
    let back = back.kid(stack().fill_w().fill_h().bg(c.surface_container.fade(0.72)));
    let back = stack().sized(W - 1.0, H).clip().kid(at(-R, 1.0, back));
    let bass = 1.0 + m.bass() * 0.025;
    let progress = STAGE + STAGE_H + 16.0;
    stack()
        .kid(at(0.0, 0.0, back))
        .kid(at(PAD, PAD - 4.0, header(ui, k)))
        .kid(at(PAD, STAGE, cover(ui, k).scale(bass)))
        .kid(at(PAD, STAGE + ART + 14.0, titles(ui, k)))
        .kid(at(PAD + ART + 20.0, STAGE, words(ui, k)))
        .kid(at(W - PAD - 52.0, STAGE, volume(ui, k)))
        .kid(at(PAD, progress, song(ui, k)))
        .kid(at(PAD, progress + 38.0, dock(ui, k, H - progress - 38.0 - 18.0)))
}

// ── The line on top: who plays ──────────────────────────────────────────

fn glass(ui: &mut Ui<Act>, k: &Card, name: &'static str, on: bool, act: Act) -> El<Act> {
    let (id, c, m) = (k.id.with(("glass", name)), &k.c, &k.look.m);
    let r = ui.glide(id.with("r"), if ui.held(id) { 11.0 } else { 17.0 }, m.fast());
    let bg = if on { c.primary } else if ui.hot(id) { c.surface_container_highest } else { c.surface_container_high.fade(0.8) };
    let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
    let ink = if on { c.on_primary } else { c.text };
    stack().sized(34.0, 34.0).round(r).bg(bg).centered().id(id).click(act).kid(icon(name, 19.0, if on { 1.0 } else { 0.0 }, ink))
}

fn header(ui: &mut Ui<Act>, k: &Card) -> El<Act> {
    let (c, look) = (&k.c, k.look);
    let mut chips = row().gap(4.0);
    for (i, p) in k.m.players.iter().enumerate() {
        let id = k.id.with(("who", &p.bus));
        let on = k.m.chosen == p.bus;
        let r = ui.glide(id.with("r"), if on { 12.0 } else { 17.0 }, look.m.island());
        let bg = if on { c.secondary_container } else if ui.hot(id) { c.surface_container_highest } else { c.surface_container_high.fade(0.7) };
        let bg = ui.tint(id.with("bg"), bg, look.m.fast_ms());
        let ink = if on { c.on_secondary_container } else { c.text };
        let apps = look.s.launcher.apps();
        let own = apps.iter().find(|a| a.id == p.desktop).map_or(p.desktop.as_str(), |a| a.icon.as_str());
        let sign = match look.s.icons.find(own).filter(|_| !p.is_youtube()) {
            Some(s) => image(s, Fit::Contain).sized(18.0, 18.0),
            None => stack().sized(18.0, 18.0).centered().kid(icon(p.glyph(), 17.0, 1.0, ink)),
        };
        let name = text(p.name(apps), Type { weight: DEMI, ..SMALL }, ink).max_w(130.0);
        let mut chip = row().h(34.0).pad_xy(12.0, 0.0).gap(7.0).middle().round(r).bg(bg).id(id).click(act(Do::Select(i))).kid(sign).kid(name);
        if p.playing {
            chip = chip.kid(stack().sized(6.0, 6.0).round(3.0).bg(if on { c.on_secondary_container } else { c.primary }));
        }
        chips = chips.kid(chip);
    }
    let pinned = k.m.pinned();
    row()
        .sized(W - PAD * 2.0, 34.0)
        .gap(6.0)
        .middle()
        .kid(scroll(k.id.with("players"), Axis::X, chips).fill_w().h(34.0))
        .kid(glass(ui, k, "push_pin", pinned, act(if pinned { Do::Unpin } else { Do::Pin })))
        .kid(glass(ui, k, "close", false, act(Do::Close)))
}

// ── The picture and the names ───────────────────────────────────────────

/// How long ago the song changed while somebody was looking, in milliseconds
fn since_change(ui: &mut Ui<Act>, k: &Card) -> Option<f32> {
    const LONG: f32 = 760.0;
    if k.m.changes == k.m.opened_at {
        return None;
    }
    let t = ui.glide_in(k.id.with(("change", k.m.changes)), 0.0, LONG, Tween::new(LONG, Curve::Linear));
    (t < LONG).then_some(t)
}

fn cover(ui: &mut Ui<Act>, k: &Card) -> El<Act> {
    let (c, p) = (&k.c, k.m.player());
    // the old one sinks a little, the new one drops in from above
    let drop = since_change(ui, k).map_or(0.0, |t| match t {
        t if t < 150.0 => 14.0 * Curve::InCubic.at(t / 150.0),
        t => -22.0 * (1.0 - Curve::OutBack(2.0).at(((t - 150.0) / 550.0).min(1.0))),
    });
    let mut e = stack().sized(ART, ART).round(26.0).bg(c.primary_container).shadow(26.0, Color([0.0, 0.0, 0.0, 0.35])).shift(0.0, drop);
    e = match &k.m.art {
        Some(a) => e.kid(image(Source::File(a.clone()), Fit::Cover).sized(ART, ART).round(26.0)),
        None => e.centered().kid(icon("music_note", 72.0, 1.0, c.on_primary_container)),
    };
    // light from above
    let light = |a| Color([1.0, 1.0, 1.0, a]);
    let shine = draw(move |p, r| p.gradient_down(Rect::new(r.x, r.y, r.w, r.h * 0.4), 0.0, light(0.12), light(0.0)));
    e = e.kid(stack().sized(ART, ART).round(26.0).clip().kid(shine.fill_w().fill_h()));

    let playing = p.is_some_and(|p| p.playing);
    let time = ui.time() as f32 * 1000.0;
    if playing {
        ui.cycle(1000.0);
    }
    let mut bars = row().h(12.0).gap(2.0).side(najm_ui::el::Side::End);
    for i in 0..3 {
        let (up, down) = (260.0 + i as f32 * 90.0, 300.0 + i as f32 * 70.0);
        let t = time % (up + down);
        let wave = if t < up { Curve::InOutSine.at(t / up) } else { 1.0 - Curve::InOutSine.at((t - up) / down) };
        let level = if playing { 0.3 + 0.7 * wave } else { 0.35 };
        bars = bars.kid(stack().sized(3.0, 12.0 * level).round(1.5).bg(c.primary));
    }
    let say = match p {
        None => "IDLE",
        Some(p) if p.playing => "PLAYING",
        _ => "PAUSED",
    };
    let say = text(say, Type { size: 11.0, weight: BOLD, spacing: 0.6, ..BODY }, c.text);
    let state = row().h(28.0).pad_xy(9.0, 0.0).gap(6.0).middle().round(14.0).bg(c.surface_container.fade(0.85)).kid(bars).kid(say);
    e.kid(state.float((0.0, 1.0), (12.0, -12.0)))
}

fn titles(ui: &mut Ui<Act>, k: &Card) -> El<Act> {
    let slide = since_change(ui, k).map_or(0.0, |t| match t {
        t if t < 90.0 => -14.0 * t / 90.0,
        t => 24.0 * (1.0 - EMPHASIZED.at(((t - 90.0) / 500.0).min(1.0))),
    });
    let or = |s: &str, other: &str| if s.is_empty() { other.to_string() } else { s.to_string() };
    let (title, artist) = match k.m.player() {
        Some(p) => (or(&p.title, "Unknown track"), or(&p.artist, "Unknown artist")),
        None => ("Nothing playing".into(), "Play something in any app".into()),
    };
    let title = text(title, Type { size: 18.0, weight: BOLD, ..BODY }, k.c.text).fill_w();
    let artist = text(artist, Type { weight: DEMI, ..BODY }, k.c.primary).fill_w();
    col().w(ART).gap(2.0).shift(slide, 0.0).kid(title).kid(artist)
}

// ── The words ───────────────────────────────────────────────────────────

fn words(ui: &mut Ui<Act>, k: &Card) -> El<Act> {
    const WIDE: f32 = W - PAD * 2.0 - ART - 20.0 - 52.0 - 14.0;
    let c = &k.c;
    let (levels, ink) = (k.m.levels.clone(), c.primary.fade(0.35));
    let bars = draw(move |p, r| {
        let slot = r.w / super::COUNT as f32;
        let w = slot * 0.65;
        for i in 0..super::COUNT {
            let v = levels.get(i).copied().unwrap_or(0.0);
            let h = (r.h * v).max(w);
            let bar = Rect::new(r.x + slot * 0.175 + i as f32 * slot, r.bottom() - h, w, h);
            p.boxed(bar, [w / 2.0; 4], ink.fade(0.35 + 0.65 * (v * 1.6).min(1.0)), None);
        }
    });
    let bars = bars.sized(WIDE - 28.0, STAGE_H * 0.42).float((0.5, 1.0), (0.0, -14.0));
    let room = (WIDE - 20.0, STAGE_H - 20.0);
    let inside = match (&k.m.lyrics, k.m.lyrics.timed()) {
        (_, Some(_)) => sung(ui, k, room),
        (Lyrics::Words(l), None) => {
            let all = l.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join("\n");
            let words = text(all, Type { size: 15.0, lines: 0, line_height: 1.25, centered: true, ..BODY }, c.text).w(room.0);
            scroll(k.id.with("plain"), Axis::Y, col().pad([0.0, 10.0, 0.0, 10.0]).kid(words)).sized(room.0, room.1).link_ink(c.outline)
        }
        (other, None) => excuse(ui, k, other).w(room.0),
    };
    stack().sized(WIDE, STAGE_H).round(24.0).clip().bg(c.surface_container_highest.fade(0.55)).kid(bars).kid(inside.float((0.5, 0.5), (0.0, 0.0)))
}

/// Line by line, the one that is sung in the middle and big
fn sung(ui: &mut Ui<Act>, k: &Card, (w, h): (f32, f32)) -> El<Act> {
    let (c, id) = (&k.c, k.id.with("words"));
    let (Some(lines), Some(p)) = (k.m.lyrics.timed(), k.m.player()) else { return stack() };
    // a little early: reading takes a moment
    let now = k.m.lyrics.index(p.position() + 0.3);
    let kind = |on: bool| Type { size: if on { 21.0 } else { 15.0 }, weight: if on { BOLD } else { DEMI }, lines: 0, centered: true, ..BODY };
    let said = |s: &str| if s.is_empty() { "♪".to_string() } else { s.to_string() };

    let mut tops = Vec::with_capacity(lines.len());
    let mut y = 0.0;
    for (i, l) in lines.iter().enumerate() {
        let high = (ui.text_size(&said(&l.text), &kind(now == Some(i)), w - 8.0).1 + 10.0).max(30.0);
        tops.push((y, high));
        y += high;
    }
    let (top, high) = tops[now.unwrap_or(0)];
    let to = top + high / 2.0 + k.m.nudge;
    let scrolled = ui.glide(id.with(("at", &k.m.lyrics_key)), to, Tween::new(420.0, Curve::InOutQuad));

    let mut all = stack().sized(w, h).clip().id(id).scroll(|steps| act(Do::Nudge(steps)));
    for (i, l) in lines.iter().enumerate() {
        let (top, high) = tops[i];
        let y = top - scrolled + h / 2.0;
        if y + high < 0.0 || y > h {
            continue;
        }
        let id = id.with(("line", i));
        let (on, far) = (now == Some(i), now.map_or(i + 1, |n| n.abs_diff(i)) as f32);
        // Growing is scaling: letters in every size in between would have to be drawn one by one
        let size = ui.glide(id.with("size"), if on { 21.0 } else { 15.0 }, k.look.m.fast()) / if on { 21.0 } else { 15.0 };
        let seen = ui.glide(id.with("seen"), if on { 1.0 } else { (0.75 - far * 0.13).max(0.2) }, k.look.m.fast());
        let ink = if on { c.primary } else if now.is_some_and(|n| i < n) { c.text_quiet } else { c.text };
        let ink = ui.tint(id.with("ink"), ink, k.look.m.fast_ms());
        // It fades towards both ends
        let edge = ((y + high / 2.0).min(h - y - high / 2.0) / (h * 0.12)).clamp(0.0, 1.0);
        let mut e = stack().sized(w, high).centered().opacity(seen * edge).kid(text(said(&l.text), kind(on), ink).w(w - 8.0).scale(size));
        if let (true, Some(at)) = (p.can_seek && p.length > 0.0, l.at) {
            e = e.id(id).click(act(Do::Seek((at / p.length) as f32)));
        }
        all = all.kid(e.float((0.0, 0.0), (0.0, y)));
    }
    all
}

/// Why there are no words
fn excuse(ui: &mut Ui<Act>, k: &Card, l: &Lyrics) -> El<Act> {
    let (c, loading) = (&k.c, *l == Lyrics::Loading);
    let turn = if loading { ui.cycle(2400.0) * 360.0 } else { 0.0 };
    let shape = if loading { Shape::SoftBurst } else { Shape::Cookie9Sided };
    let plate = ui.shape(k.id.with("excuse"), shape, 64.0, c.surface_container_high, k.look.m.island()).turn(turn);
    let name = match l {
        Lyrics::Loading => "lyrics",
        Lyrics::Instrumental => "piano",
        _ => "music_off",
    };
    let playing = k.m.player().is_some();
    let say = match l {
        _ if !playing => "Nothing playing",
        Lyrics::Loading => "Finding the words…",
        Lyrics::Instrumental => "Instrumental",
        Lyrics::Unreachable => "Couldn't reach lrclib.net",
        _ => "No lyrics for this one",
    };
    let sign = stack().sized(64.0, 64.0).centered().kid(plate).kid(icon(name, 28.0, 1.0, c.primary));
    let mut all = col().gap(10.0).middle().kid(sign).kid(text(say, Type { weight: DEMI, ..BODY }, c.text));
    if playing && !matches!(l, Lyrics::Loading | Lyrics::Instrumental) {
        all = all.kid(text("From lrclib.net, a free library anyone can add to", Type { size: 11.0, ..BODY }, c.text_quiet));
    }
    all
}

// ── How loud ────────────────────────────────────────────────────────────

fn volume(ui: &mut Ui<Act>, k: &Card) -> El<Act> {
    const HIGH: f32 = STAGE_H - 30.0 - 40.0 - 10.0;
    const HANDLE: f32 = 6.0;
    const GAP: f32 = 5.0;
    let (c, m, id) = (&k.c, &k.look.m, k.id.with("volume"));
    let now = k.m.volume(&k.look.s.audio);
    let (v, muted) = now.unwrap_or((0.0, false));
    let level = if muted { 0.0 } else { v };
    let held = ui.held(id);
    let eased = ui.glide(id.with("at"), level.clamp(0.0, 1.0), if held { Tween::new(0.0, Curve::Linear) } else { Tween::new(380.0, EXPRESSIVE) });
    let swell = ui.glide(id.with("swell"), if held { 1.0 } else { 0.0 }, Tween::new(420.0, SPRING));
    let (tint, rest) = (c.primary, c.surface_container_highest);
    let slider = draw(move |p, r| {
        let at = eased.clamp(0.0, 1.0);
        let wide = (24.0 + swell * 4.0).min(r.w);
        let x = r.x + (r.w - wide) / 2.0;
        let span = (r.h - HANDLE - GAP * 2.0).max(1.0);
        let (full, empty) = (span * at, span * (1.0 - at));
        let (outer, inner) = (wide / 2.0, 3.0f32);
        if full > 0.5 {
            let (o, i) = (outer.min(full / 2.0), inner.min(full / 2.0));
            p.boxed(Rect::new(x, r.bottom() - full, wide, full), [i, i, o, o], tint, None);
        }
        if empty > 0.5 {
            let (o, i) = (outer.min(empty / 2.0), inner.min(empty / 2.0));
            p.boxed(Rect::new(x, r.y, wide, empty), [o, o, i, i], rest, None);
            let dot = ((empty - outer * 2.0) / 10.0).clamp(0.0, 1.0);
            p.boxed(Rect::new(r.x + r.w / 2.0 - 2.0, r.y + outer - 2.0, 4.0, 4.0), [2.0; 4], tint.fade(dot), None);
        }
        let (w, h) = (r.w * (1.0 - swell * 0.3), HANDLE * (1.0 - swell * 0.15));
        p.boxed(Rect::new(r.x + (r.w - w) / 2.0, r.bottom() - full - GAP - HANDLE / 2.0 - h / 2.0, w, h), [h / 2.0; 4], tint, None);
    });
    let place = |y: f32| ((HIGH * (1.0 - y) - GAP - HANDLE / 2.0) / (HIGH - HANDLE - GAP * 2.0)).clamp(0.0, 1.0);
    let mut slider = slider.sized(44.0, HIGH).id(id);
    let ink = ui.tint(id.with("ink"), if held { c.primary } else { c.text }, m.fast_ms());
    let say = now.map_or("—".into(), |_| (level * 100.0).round().to_string());
    let number = text(say, Type { size: 13.0, weight: BOLD, tabular: true, ..BODY }, ink);

    let mute = id.with("mute");
    let r = ui.glide(mute.with("r"), if muted { 13.0 } else if ui.held(mute) { 12.0 } else { 20.0 }, m.island());
    let bg = if muted { c.tertiary_container } else if ui.hot(mute) { c.surface_container_highest } else { c.surface_container_high.fade(0.8) };
    let bg = ui.tint(mute.with("bg"), bg, m.fast_ms());
    let name = if muted || v <= 0.001 { "volume_off" } else if v < 0.5 { "volume_down" } else { "volume_up" };
    let mut button = stack().sized(40.0, 40.0).round(r).bg(bg).centered().id(mute).kid(icon(name, 20.0, 1.0, if muted { c.on_tertiary_container } else { c.text }));
    if now.is_some() {
        slider = slider.drag(move |_, y| act(Do::Volume(place(y)))).scroll(|steps| act(Do::VolumeBy(0.05 * steps.signum())));
        button = button.click(act(Do::Mute));
    }
    let all = stack().sized(52.0, STAGE_H).opacity(if now.is_some() { 1.0 } else { 0.4 });
    let all = all.kid(row().h(22.0).middle().kid(number).float((0.5, 0.0), (0.0, 0.0)));
    all.kid(slider.float((0.5, 0.0), (0.0, 30.0))).kid(button.float((0.5, 1.0), (0.0, 0.0)))
}

// ── Where it is ─────────────────────────────────────────────────────────

fn song(ui: &mut Ui<Act>, k: &Card) -> El<Act> {
    let (c, id, p) = (&k.c, k.id.with("song"), k.m.player());
    let (length, playing, can) = p.map_or((0.0, false, false), |p| (p.length, p.playing, p.can_seek && p.length > 0.0));
    let held = k.m.seeking.is_some();
    let value = k.m.seeking.or(k.m.sought).unwrap_or(p.map_or(0.0, Player::progress));
    let ms = if held { 90.0 } else if k.m.sought.is_some() { 220.0 } else { 0.0 };
    let shown = ui.glide(id.with("at"), value.clamp(0.0, 1.0), Tween::new(ms, Curve::OutCubic));
    let wave = ui.glide(id.with("wave"), if !playing { 0.0 } else if held { 0.45 } else { 1.0 }, Tween::new(500.0 * k.look.m.pace, EMPHASIZED));
    let phase = if playing { ui.cycle(1400.0) } else { 0.0 };
    let over = ui.hot(id) || held;
    let tall = ui.glide(id.with("tall"), if over { 1.0 } else { 0.75 }, k.look.m.fast());
    let wide = ui.glide(id.with("wide"), if held { 8.0 } else { 6.0 }, k.look.m.fast());
    let (played, rest) = (c.primary, c.outline_quiet);
    let line = draw(move |p, r| {
        const LINE: f32 = 4.0;
        const HIGH: f32 = 3.0;
        const LONG: f32 = 26.0;
        const GAP: f32 = 6.0;
        let (at, mid) = (r.x + shown * r.w, r.y + r.h / 2.0);
        let flat = |p: &mut najm_ui::paint::Painter, x: f32, w: f32, c: Color| p.boxed(Rect::new(x, mid - LINE / 2.0, w, LINE), [LINE / 2.0; 4], c, None);
        let done = (at - GAP - r.x).max(0.0);
        let seen = (wave * 3.0).min(1.0);
        flat(p, r.x, done, played.fade(1.0 - seen));
        if seen > 0.01 && done > LINE {
            // half waves like the arcs of a quadratic curve, running to the right
            let points: Vec<_> = (0..=(done / 2.0) as usize).map(|i| {
                let x = (i as f32 * 2.0).min(done);
                let half = (x / LONG - phase).rem_euclid(1.0) * 2.0;
                let t = half.fract();
                let y = 4.0 * t * (1.0 - t) * HIGH * if half < 1.0 { -1.0 } else { 1.0 };
                (r.x + x, mid + y * wave.max(0.2))
            }).collect();
            p.stroke(&points, LINE, played.fade(seen));
        }
        flat(p, at + GAP, (r.right() - at - GAP).max(0.0), rest);
        if at < r.right() - GAP * 2.0 {
            flat(p, r.right() - LINE, LINE, played);
        }
        let h = r.h * tall;
        p.boxed(Rect::new(at - wide / 2.0, mid - h / 2.0, wide, h), [wide / 2.0; 4], played, None);
    });
    let mut line = line.fill_w().h(26.0).id(id);
    if can {
        line = line.drag(|x, _| act(Do::Seeking(x))).dropped(|x, _| act(Do::Seek(x)));
    }
    let now = if held || k.m.sought.is_some() { value as f64 * length } else { p.map_or(0.0, Player::position) };
    let ty = Type { weight: DEMI, tabular: true, ..SMALL };
    let left = if length > 0.0 { format!("-{}", media::time(length - now)) } else { "live".into() };
    let started = text(media::time(now), ty, if held { c.primary } else { c.text_quiet });
    row().sized(W - PAD * 2.0, 26.0).gap(12.0).middle().kid(started).kid(line).kid(text(left, ty, c.text_quiet))
}

// ── The buttons ─────────────────────────────────────────────────────────

fn toggle(ui: &mut Ui<Act>, k: &Card, name: &'static str, on: bool, does: Option<Do>) -> El<Act> {
    let (id, c, m) = (k.id.with(("toggle", name)), &k.c, &k.look.m);
    let held = ui.held(id);
    let r = ui.glide(id.with("r"), if on { 16.0 } else if held { 14.0 } else { 26.0 }, m.island());
    let bg = if on { c.tertiary_container } else { c.surface_container_highest.fade(if ui.hot(id) { 1.0 } else { 0.0 }) };
    let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
    let size = ui.glide(id.with("size"), if held { 0.92 } else { 1.0 }, m.fast());
    let dot = ui.glide(id.with("dot"), if on { 5.0 } else { 0.0 }, m.island()).max(0.0);
    let ink = if on { c.on_tertiary_container } else { c.text };
    let e = stack().sized(52.0, 52.0).round(r).bg(bg).scale(size).centered().kid(icon(name, 24.0, if on { 1.0 } else { 0.0 }, ink));
    let e = e.kid(stack().sized(dot, dot).round(dot / 2.0).bg(c.on_tertiary_container).float((0.5, 1.0), (0.0, -6.0)));
    match does {
        Some(d) => e.id(id).click(act(d)),
        None => e.opacity(0.35),
    }
}

fn skip(ui: &mut Ui<Act>, k: &Card, name: &'static str, way: f32, does: Option<media::Do>) -> El<Act> {
    let (id, c, m) = (k.id.with(("skip", name)), &k.c, &k.look.m);
    let held = ui.held(id);
    let w = ui.glide(id.with("w"), if held { 92.0 } else { 80.0 }, m.island());
    let r = ui.glide(id.with("r"), if held { 16.0 } else { 26.0 }, m.island());
    let x = ui.glide(id.with("x"), if held { way * 6.0 } else { 0.0 }, m.island());
    let bg = c.secondary_container;
    let bg = ui.tint(id.with("bg"), if ui.hot(id) { bg.mix(Color::WHITE.alpha(bg.0[3]), 0.05) } else { bg }, m.fast_ms());
    let e = stack().sized(w, 52.0).round(r).bg(bg).centered().kid(icon(name, 28.0, 1.0, c.on_secondary_container).shift(x, 0.0));
    match does {
        Some(d) => e.id(id).click(Act::Play(d)),
        None => e.opacity(0.35),
    }
}

fn dock(ui: &mut Ui<Act>, k: &Card, h: f32) -> El<Act> {
    let (c, m, p) = (&k.c, &k.look.m, k.m.player());
    let playing = p.is_some_and(|p| p.playing);
    let id = k.id.with("play");
    let shape = if ui.hot(id) { Shape::Sunny } else if playing { Shape::Cookie9Sided } else { Shape::Square };
    let turn = if playing { ui.cycle(14_000.0) * 360.0 } else { 0.0 };
    let press = ui.glide(id.with("press"), if ui.held(id) { 0.86 } else { 1.0 }, m.island());
    let plate = ui.shape(id.with("shape"), shape, 64.0, c.primary, m.island()).turn(turn).scale(press);
    let sign = icon(if playing { "pause" } else { "play_arrow" }, 34.0, 1.0, c.on_primary).shift(if playing { 0.0 } else { 2.0 }, 0.0).scale(press);
    let play = stack().sized(64.0, 64.0).centered().scale(1.0 + k.m.bass() * 0.1).id(id).click(Act::Play(media::Do::Toggle)).kid(plate).kid(sign);

    let repeat = p.and_then(|p| p.repeat);
    let shuffle = p.and_then(|p| p.shuffle);
    let buttons = [
        toggle(ui, k, "shuffle", shuffle == Some(true), shuffle.map(|_| Do::Shuffle)),
        skip(ui, k, "skip_previous", -1.0, p.filter(|p| p.can_previous).map(|_| media::Do::Previous)),
        play,
        skip(ui, k, "skip_next", 1.0, p.filter(|p| p.can_next).map(|_| media::Do::Next)),
        toggle(ui, k, if repeat == Some(Loop::Track) { "repeat_one" } else { "repeat" }, repeat.is_some_and(|l| l != Loop::None), repeat.map(|_| Do::Repeat)),
    ];
    row().sized(W - PAD * 2.0, h).round(h / 2.0).bg(c.surface_container_high.fade(0.75)).centered().gap(12.0).kids(buttons)
}
