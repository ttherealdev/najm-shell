use super::eq::{self, BANDS, NAMES, PRESETS, RANGE};
use super::{Do, Music, Tab, act};
use crate::act::Act;
use crate::app::Look;
use crate::bar::Island;
use crate::controls::{Slider, switch};
use crate::panel::{Hang, Panel, Side};
use crate::services::lyrics::Lyrics;
use crate::services::media::{self, Loop};
use crate::theme::{BODY, SMALL};
use crate::widgets::input;
use najm_ui::anim::{Curve, EMPHASIZED, Id, Tween};
use najm_ui::el::{Axis, El, FieldLook, Ui, col, draw, filler, icon, image, row, scroll, space, stack, text};
use najm_ui::images::{Fit, Source};
use najm_ui::paint::{Color, Painter, Rect};
use najm_ui::text::{BOLD, DEMI, MEDIUM, Type};

const W: f32 = 520.0;
const PAD: f32 = 22.0;
const IN: f32 = W - PAD * 2.0;
const ART: f32 = 128.0;
const WAVE: f32 = 46.0;
const R: f32 = 26.0;
const SECTION: f32 = 252.0;

struct Card<'a> {
    // NOTE: With the colours of the album instead of the wallpaper's.
    look: Look<'a>,
    m: &'a Music,
    id: Id,
}
fn eq_act(d: eq::Do) -> Act {
    act(Do::Eq(d))
}

// NOTE: The song in the bar, beside the clock. The player comes out of here.
pub fn chip(look: &Look, ui: &mut Ui<Act>) -> Option<El<Act>> {
    let (m, id) = (&look.s.music, Id::new("song in the bar"));
    let p = m.player().filter(|p| look.s.settings.player.in_bar && (!p.title.is_empty() || p.playing))?;
    let (c, open) = (&look.c, m.shown());
    let bg = if open { c.secondary_container } else { c.text.alpha(if ui.hot(id) { 0.10 } else { 0.0 }) };
    let bg = ui.tint(id.with("bg"), bg, look.m.fast_ms());
    let size = (look.m.height - 14.0).min(26.0);
    let cover = stack().sized(size, size).round(size * 0.3).bg(c.surface_container_highest).centered();
    let cover = match &m.art {
        Some(a) => cover.kid(image(Source::File(a.clone()), Fit::Cover).sized(size, size).round(size * 0.3)),
        None => cover.kid(icon("music_note", size * 0.6, 1.0, c.primary)),
    };
    let ink = if open { c.on_secondary_container } else { c.text };
    let name = text(if p.title.is_empty() { &p.identity } else { &p.title }, Type { weight: MEDIUM, ..BODY }, ink).max_w(150.0).opacity(if p.playing { 1.0 } else { 0.6 });
    let e = row().h(look.m.height - 8.0).pad([5.0, 0.0, 10.0, 0.0]).gap(8.0).middle().round((look.m.height - 8.0) / 2.0).bg(bg).id(id).kid(cover).kid(name);
    let e = e.enter(act(Do::Edge(true))).leave(act(Do::Edge(false))).click(act(Do::Toggle)).right_click(Act::Play(media::Do::Toggle));
    Some(e.scroll(|steps| act(Do::VolumeBy(0.05 * steps.signum()))))
}

pub fn view(look: &Look, ui: &mut Ui<Act>) -> Option<(El<Act>, Hang)> {
    let (m, id) = (&look.s.music, Id::new("player"));
    let c = m.palette.as_deref().unwrap_or(&look.c).tinted(ui, id.with("colours"), 500.0 * look.m.pace);
    let k = Card { look: Look { s: look.s, c, m: look.m }, m, id };
    let under = ui.place(Island::Center.id()).map_or(0.0, |r| r.w.round());
    let width = W.max(under).min(ui.size.0 - 40.0);
    let panel = Panel { id, island: Island::Center, side: Side::Center, width, inside: width, radius: R, amount: 0.1, min_height: 100.0, open: m.shown() };
    let surface = look.c.surface;
    panel.build(look, ui, |ui| card(ui, &k, width, surface).enter(act(Do::Card(true))).leave(act(Do::Card(false))))
}

fn card(ui: &mut Ui<Act>, k: &Card, width: f32, surface: Color) -> El<Act> {
    let there = k.m.player().is_some();
    let mut all = col().w(IN).pad([0.0, 14.0, 0.0, 18.0]).gap(14.0).kid(head(ui, k));
    let mut high = 14.0 + if there { ART } else { 64.0 } + 18.0;
    if there {
        all = all.kid(song(ui, k)).kid(keys(ui, k));
        high += WAVE + 22.0 + 14.0 + 60.0 + 14.0;
    }
    if there || k.look.s.settings.plugins.eq {
        all = all.kid(foot(ui, k));
        high += 14.0 + 40.0;
    }
    let tab = k.m.tab.filter(|t| match t {
        Tab::Words => there,
        Tab::Sound => k.look.s.settings.plugins.eq,
    });
    if let Some(t) = tab {
        let seen = ui.glide_in(k.id.with(("tab", t)), 0.0, 1.0, Tween::new(260.0 * k.look.m.pace, Curve::OutCubic));
        let inside = match t {
            Tab::Words => words(ui, k),
            Tab::Sound => equalizer(ui, k),
        };
        all = all.kid(inside.sized(IN, SECTION).opacity(seen).shift(0.0, 10.0 * (1.0 - seen)));
        high += SECTION + 14.0;
    }
    stack().sized(width, high).kid(sky(ui, k, (width, high), surface)).kid(all.float((0.5, 0.0), (0.0, 0.0)))
}

// NOTE: The cover, far out of focus. At the top it fades into the bar, or there would be an edge between them.
fn sky(ui: &mut Ui<Act>, k: &Card, (w, h): (f32, f32), surface: Color) -> El<Act> {
    let c = &k.look.c;
    let mut back = stack().sized(w, h + R).round(R).clip().kid(stack().sized(w, h + R).bg(c.surface));
    if let Some(a) = &k.m.art {
        let source = Source::Blurred(a.clone());
        let there = ui.ready(&source, Some((520, 520)), Fit::Cover);
        let seen = ui.glide(k.id.with(("sky", a)), if there { 1.0 } else { 0.0 }, Tween::new(500.0 * k.look.m.pace, Curve::Linear));
        let mut art = najm_ui::el::cut(source, (520, 520), |r| vec![(r.x, r.y), (r.right(), r.y), (r.right(), r.bottom()), (r.x, r.bottom())]).sized(w, w).opacity(0.85 * seen);
        let mut far = 0.0;
        if k.look.s.settings.player.drift {
            // NOTE: It rests where it is when the music does, and goes on from there.
            let on = k.m.player().is_some_and(|p| p.playing) && k.m.shown();
            far = ui.drift(k.id.with("drift"), on) / 30.0 * std::f32::consts::TAU;
        }
        art = art.scale(1.5 * (h / w).max(1.0)).shift(far.sin() * w * 0.10, (far * 2.0).sin() * h * 0.06);
        back = back.kid(art.float((0.5, 0.5), (0.0, 0.0)));
    }
    let veil = c.surface;
    let shade = draw(move |p, r| {
        p.boxed(r, [0.0; 4], veil.alpha(0.62), None);
        p.boxed(Rect::new(r.x, r.y, r.w, R * 2.0), [0.0; 4], surface, None);
        p.gradient_down(Rect::new(r.x, r.y + R * 2.0, r.w, 110.0), 0.0, surface, surface.alpha(0.0));
        p.gradient_down(Rect::new(r.x, r.y + r.h * 0.4, r.w, r.h * 0.6), 0.0, veil.alpha(0.0), veil.alpha(0.45));
    });
    stack().sized(w, h).clip().kid(back.kid(shade.sized(w, h + R)).float((0.0, 0.0), (0.0, -R))).kid(stack().sized(w, R + 1.0).bg(surface))
}

fn small(ui: &mut Ui<Act>, k: &Card, name: &'static str, on: bool, does: Option<Act>) -> El<Act> {
    let (id, c, m) = (k.id.with(("small", name)), &k.look.c, &k.look.m);
    let bg = ui.tint(id.with("bg"), c.text.alpha(if ui.hot(id) { 0.12 } else { 0.0 }), m.fast_ms());
    let ink = ui.tint(id.with("ink"), if on { c.primary } else { c.text.fade(0.8) }, m.fast_ms());
    let size = ui.glide(id.with("size"), if ui.held(id) { 0.88 } else { 1.0 }, m.fast());
    let mut e = stack().sized(40.0, 40.0).round(20.0).bg(bg).scale(size).centered().kid(icon(name, 21.0, if on { 1.0 } else { 0.0 }, ink));
    if on {
        e = e.kid(space(4.0, 4.0).round(2.0).bg(c.primary).float((0.5, 1.0), (0.0, -3.0)));
    }
    match does {
        Some(a) => e.id(id).click(a),
        None => e.opacity(0.3),
    }
}

fn since_change(ui: &mut Ui<Act>, k: &Card) -> f32 {
    if k.m.changes == k.m.opened_at {
        return 1.0;
    }
    ui.glide_in(k.id.with(("change", k.m.changes)), 0.0, 1.0, Tween::new(520.0 * k.look.m.pace, EMPHASIZED))
}

fn head(ui: &mut Ui<Act>, k: &Card) -> El<Act> {
    let (c, look, apps) = (&k.look.c, &k.look, k.look.s.launcher.apps());
    let pinned = k.m.pinned();
    let keep = if pinned { small(ui, k, "close", false, Some(act(Do::Close))) } else { small(ui, k, "push_pin", false, Some(act(Do::Pin))) };
    let Some(p) = k.m.player() else {
        let sign = stack().sized(64.0, 64.0).round(20.0).bg(c.surface_container_highest).centered().kid(icon("music_note", 28.0, 0.0, c.text_quiet));
        let words = col().fill_w().gap(3.0).kid(text("Nothing playing", Type { size: 19.0, weight: BOLD, ..BODY }, c.text)).kid(text("Play something in any app", BODY, c.text_quiet));
        return row().sized(IN, 64.0).gap(16.0).middle().kid(sign).kid(words).kid(keep);
    };
    let new = since_change(ui, k);

    let own = apps.iter().find(|a| a.id == p.desktop).map_or(p.desktop.as_str(), |a| a.icon.as_str());
    let sign = match look.s.icons.find(own).filter(|_| !p.is_youtube()) {
        Some(s) => image(s, Fit::Contain).sized(17.0, 17.0),
        None => icon(p.glyph(), 17.0, 1.0, c.text_quiet),
    };
    let from = k.id.with("from");
    let mut source = row().h(28.0).pad_xy(9.0, 0.0).gap(7.0).middle().round(14.0).kid(sign).kid(text(p.name(apps), Type { weight: DEMI, ..SMALL }, c.text_quiet).max_w(150.0));
    if k.m.players.len() > 1 {
        let bg = ui.tint(from.with("bg"), c.text.alpha(if ui.hot(from) { 0.14 } else { 0.07 }), look.m.fast_ms());
        source = source.bg(bg).id(from).click(act(Do::NextPlayer)).kid(icon("unfold_more", 15.0, 0.0, c.text_quiet));
    }
    let top = row().fill_w().h(40.0).middle().kid(source).kid(filler()).kid(keep);

    let or = |s: &str, other: &str| if s.is_empty() { other.to_string() } else { s.to_string() };
    let title = text(or(&p.title, "Unknown track"), Type { size: 21.0, weight: BOLD, lines: 2, line_height: 1.05, ..BODY }, c.text).fill_w();
    let who = [p.artist.as_str(), p.album.as_str()].into_iter().filter(|s| !s.is_empty() && *s != p.title).collect::<Vec<_>>().join("  ·  ");
    let names = col().fill_w().gap(5.0).kid(title).kid(text(or(&who, "Unknown artist"), Type { weight: MEDIUM, ..BODY }, c.text_quiet).fill_w());
    let words = col().fill_w().fill_h().kid(top).kid(filler()).kid(names.opacity(new).shift(18.0 * (1.0 - new), 0.0)).kid(filler());

    // NOTE: It steps back a little when the music does.
    let rest = ui.glide(k.id.with("rest"), if p.playing { 1.0 } else { 0.94 }, look.m.island());
    let mut cover = stack().sized(ART, ART).round(20.0).bg(c.surface_container_highest).centered().shadow(26.0, Color([0.0, 0.0, 0.0, 0.38]));
    cover = match &k.m.art {
        Some(a) => cover.kid(image(Source::File(a.clone()), Fit::Cover).sized(ART, ART).round(20.0)).edge(1.0, c.text.alpha(0.08)),
        None => cover.kid(icon("album", 54.0, 0.0, c.text_quiet)),
    };
    row().sized(IN, ART).gap(20.0).kid(cover.scale(rest * (0.92 + 0.08 * new))).kid(words)
}

// NOTE: Nobody tells how loud a song is at which moment. So its line is made up, but always the same for the
// same song, with quiet and loud parts as songs have them.
fn shape_of(key: &str, n: usize) -> Vec<f32> {
    let seed = key.bytes().fold(0xcbf2_9ce4u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193));
    let noise = |i: u32, salt: u32| {
        let mut x = seed ^ i.wrapping_mul(0x9e37_79b9) ^ salt;
        x = (x ^ (x >> 15)).wrapping_mul(0x85eb_ca6b);
        (x ^ (x >> 13)) as f32 / u32::MAX as f32
    };
    let soft = |at: f32, salt: u32| {
        let (i, f) = (at as u32, at.fract());
        let f = f * f * (3.0 - 2.0 * f);
        noise(i, salt) * (1.0 - f) + noise(i + 1, salt) * f
    };
    let one = |i: usize| {
        let at = i as f32 / n as f32;
        let part = 0.45 + 0.55 * soft(at * 7.0, 1);
        let ends = (at * 14.0).min((1.0 - at) * 10.0).clamp(0.25, 1.0);
        ((0.35 + 0.65 * noise(i as u32, 2)) * part * ends).clamp(0.08, 1.0)
    };
    (0..n).map(one).collect()
}

fn song(ui: &mut Ui<Act>, k: &Card) -> El<Act> {
    const N: usize = 96;
    let (c, id) = (&k.look.c, k.id.with("song"));
    let Some(p) = k.m.player() else { return stack() };
    let (length, can) = (p.length, p.can_seek && p.length > 0.0);
    let held = k.m.seeking.is_some();
    let value = k.m.seeking.or(k.m.sought).unwrap_or(p.progress());
    let ms = if held { 60.0 } else if k.m.sought.is_some() { 220.0 } else { 0.0 };
    let shown = ui.glide(id.with("at"), value.clamp(0.0, 1.0), Tween::new(ms, Curve::OutCubic));
    let come = ui.glide_in(id.with(("come", k.m.changes)), 0.0, 1.0, Tween::new(700.0 * k.look.m.pace, Curve::OutCubic));
    let over = ui.glide(id.with("over"), if ui.hot(id) || held { 1.0 } else { 0.0 }, k.look.m.fast());
    if p.playing {
        // NOTE: The time goes on by itself.
        ui.cycle(1000.0);
    }
    let hover = ui.pointer_in(id).filter(|_| can && !held).map(|at| at.0);
    let (bars, levels) = (shape_of(&format!("{}{}", p.title, p.artist), N), k.m.heard.clone());
    let (done, rest) = (c.primary, c.text.alpha(0.20));
    let line = draw(move |p: &mut Painter, r: Rect| {
        let slot = r.w / N as f32;
        let w = (slot * 0.58).max(2.0);
        let mid = r.y + r.h / 2.0;
        for (i, b) in bars.iter().enumerate() {
            let at = (i as f32 + 0.5) / N as f32;
            let grown = (come * 1.6 - at * 0.6).clamp(0.0, 1.0);
            // NOTE: Only near the moment that is playing it moves with the music.
            let near = 1.0 - ((at - shown).abs() / 0.12).min(1.0);
            let live = levels.get((near * 14.0) as usize).copied().unwrap_or(0.0) * near;
            let h = ((b + live * 0.55).min(1.0) * r.h * (0.86 + 0.14 * over) * grown).max(w);
            let full = ((shown - i as f32 / N as f32) * N as f32).clamp(0.0, 1.0);
            let ahead = hover.is_some_and(|x| (x / r.w) > at) && full < 1.0;
            let ink = rest.mix(done, full);
            let ink = if ahead { rest.mix(done, 0.35) } else { ink };
            p.boxed(Rect::new(r.x + i as f32 * slot + (slot - w) / 2.0, mid - h / 2.0, w, h), [w / 2.0; 4], ink, None);
        }
    });
    let mut line = line.sized(IN, WAVE).id(id);
    if can {
        line = line.drag(|x, _| act(Do::Seeking(x))).dropped(|x, _| act(Do::Seek(x)));
    }
    let now = if held || k.m.sought.is_some() { value as f64 * length } else { p.position() };
    let ty = Type { size: 12.0, weight: DEMI, tabular: true, ..BODY };
    let left = if length > 0.0 { format!("-{}", media::time(length - now)) } else { "live".into() };
    let ink = if held { c.primary } else { c.text_quiet };
    let times = row().sized(IN, 16.0).middle().kid(text(media::time(now), ty, ink)).kid(filler()).kid(text(left, ty, c.text_quiet));
    col().w(IN).gap(6.0).kid(line).kid(times)
}

fn keys(ui: &mut Ui<Act>, k: &Card) -> El<Act> {
    let (c, m, p) = (&k.look.c, &k.look.m, k.m.player());
    let playing = p.is_some_and(|p| p.playing);
    let skip = |ui: &mut Ui<Act>, name: &'static str, way: f32, does: Option<media::Do>| {
        let id = k.id.with(("skip", name));
        let x = ui.glide(id.with("x"), if ui.held(id) { way * 5.0 } else { 0.0 }, m.island());
        let bg = ui.tint(id.with("bg"), c.text.alpha(if ui.hot(id) { 0.12 } else { 0.0 }), m.fast_ms());
        let e = stack().sized(52.0, 52.0).round(26.0).bg(bg).centered().kid(icon(name, 32.0, 1.0, c.text).shift(x, 0.0));
        match does {
            Some(d) => e.id(id).click(Act::Play(d)),
            None => e.opacity(0.3),
        }
    };
    let back = skip(ui, "skip_previous", -1.0, p.filter(|p| p.can_previous).map(|_| media::Do::Previous));
    let next = skip(ui, "skip_next", 1.0, p.filter(|p| p.can_next).map(|_| media::Do::Next));

    let id = k.id.with("play");
    let r = ui.glide(id.with("r"), if playing { 20.0 } else { 30.0 }, m.island());
    let w = ui.glide(id.with("w"), if ui.held(id) { 84.0 } else { 76.0 }, m.island());
    let bg = ui.tint(id.with("bg"), if ui.hot(id) { c.primary.mix(c.on_primary, 0.10) } else { c.primary }, m.fast_ms());
    let sign = icon(if playing { "pause" } else { "play_arrow" }, 34.0, 1.0, c.on_primary);
    let play = stack().sized(w, 60.0).round(r).bg(bg).centered().id(id).click(Act::Play(media::Do::Toggle)).kid(sign);
    let play = stack().sized(84.0, 60.0).centered().kid(play);

    let (shuffle, repeat) = (p.and_then(|p| p.shuffle), p.and_then(|p| p.repeat));
    let mix = small(ui, k, "shuffle", shuffle == Some(true), shuffle.map(|_| act(Do::Shuffle)));
    let again = small(ui, k, if repeat == Some(Loop::Track) { "repeat_one" } else { "repeat" }, repeat.is_some_and(|l| l != Loop::None), repeat.map(|_| act(Do::Repeat)));
    row().sized(IN, 60.0).centered().gap(14.0).kid(mix).kid(back).kid(play).kid(next).kid(again)
}

fn foot(ui: &mut Ui<Act>, k: &Card) -> El<Act> {
    let (c, m) = (&k.look.c, &k.look.m);
    let mut line = row().sized(IN, 40.0).gap(8.0).middle();
    if let Some((v, muted)) = k.m.volume(&k.look.s.audio) {
        let name = if muted || v <= 0.001 { "volume_off" } else if v < 0.5 { "volume_down" } else { "volume_up" };
        let bar = Slider { id: k.id.with("volume"), value: if muted { 0.0 } else { v }, tint: c.text.fade(0.85), track: 6.0, height: 24.0, mark: None };
        let mut own = Look { s: k.look.s, c: k.look.c, m: k.look.m };
        own.c.secondary_container = c.text.alpha(0.18);
        let bar = bar.build(&own, ui, |v| act(Do::Volume(v))).w(150.0).scroll(|steps| act(Do::VolumeBy(0.05 * steps.signum())));
        line = line.kid(small(ui, k, name, false, Some(act(Do::Mute)))).kid(bar);
    }
    line = line.kid(filler());
    let tab = |ui: &mut Ui<Act>, t: Tab, sign: &'static str, name: &str, lit: bool| {
        let (id, on) = (k.id.with(("tab button", t)), k.m.tab == Some(t));
        let bg = if on { c.secondary_container } else { c.text.alpha(if ui.hot(id) { 0.14 } else { 0.07 }) };
        let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
        let r = ui.glide(id.with("r"), if on { 13.0 } else { 19.0 }, m.island());
        let ink = if on { c.on_secondary_container } else { c.text };
        let mut e = row().h(38.0).pad_xy(14.0, 0.0).gap(7.0).middle().round(r).bg(bg).id(id).click(act(Do::Tab(t))).kid(icon(sign, 18.0, if on { 1.0 } else { 0.0 }, ink)).kid(text(name, Type { weight: DEMI, ..SMALL }, ink));
        if lit {
            e = e.kid(space(6.0, 6.0).round(3.0).bg(c.primary));
        }
        e
    };
    if k.m.player().is_some() {
        line = line.kid(tab(ui, Tab::Words, "lyrics", "Lyrics", false));
    }
    let s = &k.look.s.settings;
    if s.plugins.eq {
        line = line.kid(tab(ui, Tab::Sound, "graphic_eq", "Equalizer", s.eq.enabled));
    }
    line
}

fn words(ui: &mut Ui<Act>, k: &Card) -> El<Act> {
    let c = &k.look.c;
    let inside = match (&k.m.lyrics, k.m.lyrics.timed()) {
        (_, Some(_)) => sung(ui, k, (IN, SECTION)),
        (Lyrics::Words(l), None) => {
            let all = l.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join("\n");
            let words = text(all, Type { size: 16.0, weight: MEDIUM, lines: 0, line_height: 1.35, ..BODY }, c.text.fade(0.9)).w(IN - 14.0);
            scroll(k.id.with("plain"), Axis::Y, col().pad([0.0, 10.0, 0.0, 10.0]).kid(words)).sized(IN, SECTION).link_ink(c.outline)
        }
        (other, None) => {
            let (sign, say) = match other {
                Lyrics::Loading => ("lyrics", "Finding the words…"),
                Lyrics::Instrumental => ("piano", "Instrumental"),
                Lyrics::Unreachable => ("cloud_off", "Couldn't reach lrclib.net"),
                _ => ("lyrics", "No lyrics for this one"),
            };
            let all = col().gap(10.0).middle().kid(icon(sign, 30.0, 0.0, c.text_quiet)).kid(text(say, Type { weight: DEMI, ..BODY }, c.text_quiet));
            stack().sized(IN, SECTION).centered().kid(all)
        }
    };
    stack().sized(IN, SECTION).kid(inside)
}

fn sung(ui: &mut Ui<Act>, k: &Card, (w, h): (f32, f32)) -> El<Act> {
    const BIG: f32 = 23.0;
    let (c, id) = (&k.look.c, k.id.with("words"));
    let (Some(lines), Some(p)) = (k.m.lyrics.timed(), k.m.player()) else { return stack() };
    let now = k.m.lyrics.index(p.position() + 0.3);
    let ty = Type { size: BIG, weight: BOLD, lines: 0, line_height: 1.1, ..BODY };
    let said = |s: &str| if s.is_empty() { "♪".to_string() } else { s.to_string() };

    let mut tops = Vec::with_capacity(lines.len());
    let mut y = 0.0;
    for l in lines {
        let high = ui.text_size(&said(&l.text), &ty, w - 20.0).1 + 14.0;
        tops.push((y, high));
        y += high;
    }
    let (top, high) = tops[now.unwrap_or(0)];
    let to = top + high / 2.0 + k.m.nudge;
    let scrolled = ui.glide(id.with(("at", &k.m.lyrics_key)), to, Tween::new(520.0, EMPHASIZED));

    let mut all = stack().sized(w, h).clip().id(id).scroll(|steps| act(Do::Nudge(steps)));
    for (i, l) in lines.iter().enumerate() {
        let (top, high) = tops[i];
        let y = top - scrolled + h * 0.42;
        if y + high < 0.0 || y > h {
            continue;
        }
        let id = id.with(("line", i));
        let (on, far) = (now == Some(i), now.map_or(i + 1, |n| n.abs_diff(i)) as f32);
        let size = ui.glide(id.with("size"), if on { 1.0 } else { 0.86 }, k.look.m.medium());
        let lit = if on { 1.0 } else if ui.hot(id) { 0.75 } else { (0.52 - far * 0.07).max(0.16) };
        let seen = ui.glide(id.with("seen"), lit, k.look.m.medium());
        let edge = ((y + high / 2.0).min(h - y - high / 2.0) / (h * 0.16)).clamp(0.0, 1.0);
        // NOTE: It grows from the left, where the line begins.
        let line = text(said(&l.text), ty, c.text).w(w - 20.0).scale(size).shift(-(1.0 - size) * (w - 20.0) / 2.0, 0.0);
        let mut e = row().sized(w, high).middle().opacity(seen * edge).kid(line);
        if let (true, Some(at)) = (p.can_seek && p.length > 0.0, l.at) {
            e = e.id(id).click(act(Do::Seek((at / p.length) as f32)));
        }
        all = all.kid(e.float((0.0, 0.0), (0.0, y)));
    }
    all
}

fn equalizer(ui: &mut Ui<Act>, k: &Card) -> El<Act> {
    let s = &k.look.s.settings.eq;
    let (id, on) = (k.id.with("eq"), s.enabled);
    let mut top = row().sized(IN, 38.0).gap(10.0).middle().kid(switch(&k.look, ui, id.with("switch"), on, eq_act(eq::Do::Toggle)).id(id.with("the switch")).click(eq_act(eq::Do::Toggle)));
    top = top.kid(match &k.m.eq.naming {
        Some(name) => naming(ui, k, id, name),
        None => presets(ui, k, id),
    });
    let seen = ui.glide(id.with("seen"), if on { 1.0 } else { 0.5 }, k.look.m.medium());
    col().w(IN).gap(12.0).kid(top).kid(field(ui, k, id.with("field"), (IN, SECTION - 38.0 - 12.0)).opacity(seen))
}

fn naming(ui: &mut Ui<Act>, k: &Card, id: Id, name: &str) -> El<Act> {
    let c = &k.look.c;
    let field = id.with("name");
    ui.focus(field);
    let how = FieldLook { text: BODY, ink: c.text, hint: "Name it".into(), hint_ink: c.text_quiet, accent: c.primary };
    let line = input(&k.look, ui, field, name, how, |t| eq_act(eq::Do::Naming(Some(t))));
    let line = row().fill_w().h(36.0).pad([14.0, 0.0, 8.0, 0.0]).middle().round(18.0).bg(c.text.alpha(0.08)).edge(1.5, c.primary).kid(line);
    let keep = small(ui, k, "check", false, Some(eq_act(eq::Do::Keep)));
    let no = small(ui, k, "undo", false, Some(eq_act(eq::Do::Naming(None))));
    row().fill_w().gap(4.0).middle().kid(line).kid(keep).kid(no)
}

fn presets(ui: &mut Ui<Act>, k: &Card, id: Id) -> El<Act> {
    let (s, c, m) = (&k.look.s.settings.eq, &k.look.c, &k.look.m);
    let own = eq::own(s);
    let mut all: Vec<(String, String, bool)> = own.into_iter().map(|p| (format!("user:{}", p.0), p.0, true)).collect();
    all.extend(PRESETS.iter().map(|p| (p.0.to_string(), p.1.to_string(), false)));
    let mut line = row().h(34.0).gap(6.0).middle();
    for (key, name, mine) in all {
        let (id, on) = (id.with(("preset", &key)), s.preset == key);
        let sure = mine && k.m.eq.arming(&name);
        let bg = if sure { c.error } else if on { c.primary } else { c.text.alpha(if ui.hot(id) { 0.15 } else { 0.07 }) };
        let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
        let ink = if sure { c.surface } else if on { c.on_primary } else { c.text };
        let r = ui.glide(id.with("r"), if on { 11.0 } else { 17.0 }, m.island());
        let mut chip = row().h(34.0).pad_xy(13.0, 0.0).gap(6.0).middle().round(r).bg(bg).id(id).click(eq_act(eq::Do::Use(key)));
        chip = chip.kids(mine.then(|| icon(if sure { "delete" } else { "star" }, 14.0, 1.0, ink)));
        if mine {
            chip = chip.right_click(eq_act(eq::Do::Remove(name.clone())));
            if sure {
                chip = chip.click(eq_act(eq::Do::Remove(name.clone())));
            }
        }
        line = line.kid(chip.kid(text(if sure { "Delete?".into() } else { name }, Type { weight: DEMI, ..SMALL }, ink)));
    }
    let list = scroll(id.with("presets"), Axis::X, line).fill_w().h(34.0);
    let mut out = row().fill_w().gap(6.0).middle().kid(list);
    if s.preset == "custom" {
        out = out.kid(small(ui, k, "bookmark_add", false, Some(eq_act(eq::Do::Naming(Some(String::new()))))));
    }
    out
}

// NOTE: Through every point without going past it: a line that swings over would show what isn't there.
fn smooth(ys: &[f32], at: f32) -> f32 {
    let n = ys.len();
    let i = (at.max(0.0) as usize).min(n - 2);
    let f = (at - i as f32).clamp(0.0, 1.0);
    let step = |i: usize| ys[i + 1] - ys[i];
    let slope = |i: usize| {
        if i == 0 || i == n - 1 {
            return 0.0;
        }
        let (a, b) = (step(i - 1), step(i));
        if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) }
    };
    let (f2, f3) = (f * f, f * f * f);
    (2.0 * f3 - 3.0 * f2 + 1.0) * ys[i] + (f3 - 2.0 * f2 + f) * slope(i) + (3.0 * f2 - 2.0 * f3) * ys[i + 1] + (f3 - f2) * slope(i + 1)
}

fn field(ui: &mut Ui<Act>, k: &Card, id: Id, (w, h): (f32, f32)) -> El<Act> {
    const LOW: f32 = 24.0;
    const DOT: f32 = 9.0;
    let (c, m) = (&k.look.c, &k.look.m);
    let gains = k.m.eq.now(&k.look.s.settings.eq);
    let holds = k.m.eq.holds();
    let slot = w / BANDS as f32;
    let room = h - LOW;
    let height = move |db: f32| DOT + 6.0 + (0.5 - db / RANGE / 2.0) * (room - DOT * 2.0 - 12.0);
    let mut ys = [0.0f32; BANDS];
    let mut near = [0.0f32; BANDS];
    let mut lit = None;
    for i in 0..BANDS {
        let id = id.with(i);
        let hand = holds == Some(i);
        let t = if hand { Tween::new(70.0, Curve::OutCubic) } else { m.island() };
        ys[i] = ui.glide(id.with("y"), height(gains[i]), t);
        let on = hand || holds.is_none() && ui.hot(id);
        near[i] = ui.glide(id.with("near"), if on { 1.0 } else { 0.0 }, m.fast());
        if on {
            lit = Some(i);
        }
    }
    let (levels, line, grid, ink) = (k.m.heard.clone(), c.primary, c.text.alpha(0.08), c.text);
    let core = c.surface;
    let picture = draw(move |p: &mut Painter, r: Rect| {
        let floor = r.y + room;
        for db in [RANGE / 2.0, 0.0, -RANGE / 2.0] {
            let tall = if db == 0.0 { 1.5 } else { 1.0 };
            p.boxed(Rect::new(r.x, r.y + height(db), r.w, tall), [0.0; 4], if db == 0.0 { ink.alpha(0.16) } else { grid }, None);
        }
        // NOTE: What is playing, behind the curve that changes it.
        let n = levels.len().max(1);
        let wide = r.w / n as f32;
        for (i, v) in levels.iter().enumerate() {
            let tall = (v * room * 0.8).min(room);
            if tall > 1.0 {
                p.boxed(Rect::new(r.x + i as f32 * wide + 1.0, floor - tall, wide - 2.0, tall), [2.0, 2.0, 0.0, 0.0], ink.alpha(0.07), None);
            }
        }
        for (i, n) in near.iter().enumerate().filter(|n| *n.1 > 0.0) {
            p.boxed(Rect::new(r.x + i as f32 * slot + 3.0, r.y, slot - 6.0, room), [14.0; 4], ink.alpha(0.05 * n), None);
        }
        const STEP: f32 = 2.0;
        let at = |x: f32| r.y + smooth(&ys, x / slot - 0.5);
        let mut x = 0.0;
        while x < r.w {
            let y = at(x + STEP / 2.0);
            p.gradient_down(Rect::new(r.x + x, y, STEP, (floor - y).max(0.0)), 0.0, line.alpha(0.34), line.alpha(0.02));
            x += STEP;
        }
        let points: Vec<(f32, f32)> = (0..=(r.w / 3.0) as usize).map(|i| (r.x + i as f32 * 3.0, at(i as f32 * 3.0))).collect();
        p.stroke(&points, 3.0, line);
        for i in 0..BANDS {
            let (cx, cy) = (r.x + (i as f32 + 0.5) * slot, r.y + ys[i]);
            let size = DOT + near[i] * 3.0;
            p.boxed(Rect::new(cx - size, cy - size, size * 2.0, size * 2.0), [size; 4], line, None);
            let hole = size - 4.0;
            p.boxed(Rect::new(cx - hole, cy - hole, hole * 2.0, hole * 2.0), [hole; 4], core, None);
        }
    });
    let mut all = stack().sized(w, h).kid(stack().sized(w, room).round(16.0).clip().bg(c.text.alpha(0.04)).kid(picture.sized(w, room)));
    let low = (DOT + 6.0) / room;
    let to_db = move |y: f32| (0.5 - (y - low) / (1.0 - low * 2.0)) * RANGE * 2.0;
    for i in 0..BANDS {
        let name = text(NAMES[i], Type { size: 11.0, weight: if lit == Some(i) { BOLD } else { MEDIUM }, centered: true, ..BODY }, if lit == Some(i) { c.primary } else { c.text_quiet }).w(slot);
        let grab = stack().sized(slot, room).id(id.with(i)).drag(move |_, y| eq_act(eq::Do::Band(i, to_db(y)))).dropped(|_, _| eq_act(eq::Do::LetGo));
        let grab = grab.scroll(move |steps| eq_act(eq::Do::Nudge(i, 0.5 * steps.signum()))).right_click(eq_act(eq::Do::Nudge(i, -gains[i])));
        let x = i as f32 * slot;
        all = all.kid(grab.float((0.0, 0.0), (x, 0.0))).kid(name.float((0.0, 1.0), (x, -2.0)));
    }
    if let Some(i) = lit {
        let words = format!("{:+.1} dB", gains[i]).replace("+0.0", "0").replace("-0.0", "0");
        let up = ys[i] > 52.0;
        let tag = row().h(26.0).pad_xy(10.0, 0.0).middle().round(13.0).bg(c.primary).opacity(near[i]).kid(text(words, Type { weight: BOLD, tabular: true, ..SMALL }, c.on_primary));
        let x = ((i as f32 + 0.5) * slot).clamp(38.0, w - 38.0);
        all = all.kid(stack().sized(90.0, 26.0).centered().kid(tag).float((0.0, 0.0), (x - 45.0, if up { ys[i] - 46.0 } else { ys[i] + 20.0 })));
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curve_stays_between_its_points() {
        let ys = [0.0, 10.0, 10.0, 2.0, 2.0, 30.0, 0.0, 0.0, 5.0, 5.0];
        for i in 0..9 {
            let (lo, hi) = (f32::min(ys[i], ys[i + 1]), f32::max(ys[i], ys[i + 1]));
            assert!((0..=20).all(|t| { let v = smooth(&ys, i as f32 + t as f32 / 20.0); v >= lo - 1e-3 && v <= hi + 1e-3 }), "{i}");
        }
        assert_eq!((smooth(&ys, -0.5), smooth(&ys, 9.5)), (0.0, 5.0));
    }

    #[test]
    fn a_song_always_looks_the_same() {
        assert_eq!(shape_of("a", 90), shape_of("a", 90));
        assert_ne!(shape_of("a", 90), shape_of("b", 90));
        assert!(shape_of("a", 90).iter().all(|v| (0.08..=1.0).contains(v)));
    }
}
