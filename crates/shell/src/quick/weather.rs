//! The weather: a sky that moves like the one outside, the next day hour by hour, the week, and what else is measured

use crate::act::Act;
use crate::app::{Look, Shape};
use crate::services::weather::{Now, Weather, icon as symbol};
use crate::services::screen::minutes;
use crate::theme::{BODY, SMALL};
use crate::widgets::{IconButton, Pill};
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{Axis, El, Side, Ui, col, draw, icon, row, scroll, stack, text};
use najm_ui::paint::{Color, Painter, Rect};
use najm_ui::shapes::Cubic;
use najm_ui::text::{BOLD, DEMI, Type};
use std::f32::consts::PI;

const CAPTION: Type = Type { size: 11.0, weight: BOLD, spacing: 1.2, ..BODY };
const RAIN: Color = rgb(0x5ec4e8);
const SUN: Color = rgb(0xffd54f);

const fn rgb(v: u32) -> Color {
    Color([(v >> 16 & 255) as f32 / 255.0, (v >> 8 & 255) as f32 / 255.0, (v & 255) as f32 / 255.0, 1.0])
}
fn white(a: f32) -> Color {
    Color([1.0, 1.0, 1.0, a])
}
fn degrees(v: f32) -> String {
    format!("{}°", v.round())
}

pub fn view(look: &Look, ui: &mut Ui<Act>, id: Id, width: f32) -> El<Act> {
    let page = col().fill_w().pad_all(16.0).gap(14.0);
    let Some((w, now)) = look.s.weather.as_deref().and_then(|w| Some((w, w.now()?))) else {
        return page.kid(nothing(look, ui, id));
    };
    let inner = width - 32.0;
    let half = (inner - 14.0) / 2.0;
    page.kid(sky(ui, id, w, now, inner))
        .kid(hours(look, id, w, inner))
        .kid(row().fill_w().gap(14.0).kid(week(look, ui, id, w, now, half)).kid(measures(look, ui, id, w, now, half)))
        .kid(foot(look, ui, id, w))
}

fn nothing(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let (s, c) = (look.s, &look.c);
    let (on, busy) = (s.settings.weather.enabled, s.weather_busy);
    let name = if busy { "cloud_sync" } else if on { "cloud_off" } else { "partly_cloudy_day" };
    let plate = ui.shape(id.with("plate"), Shape::Puffy, 76.0, c.secondary_container, look.m.island());
    let error = s.weather.as_ref().map(|w| w.error.as_str()).filter(|e| !e.is_empty());
    let title = if busy { "Reading the sky…" } else if !on { "The weather is off" } else { error.unwrap_or("No weather yet") };
    let mut e = col().fill_w().pad_xy(0.0, 10.0).gap(10.0).middle();
    e = e.kid(stack().sized(76.0, 76.0).centered().kid(plate).kid(icon(name, 34.0, 1.0, c.on_secondary_container)));
    e = e.kid(text(title, Type { size: 16.0, weight: BOLD, ..BODY }, c.text));
    if !busy {
        let hint = if on {
            "Check the city name and your connection, then try again."
        } else {
            "Turn it on in Settings → Region & time. Your city is found from your time zone (or type one), and the forecast comes from Open-Meteo, free and without an account."
        };
        e = e.kid(text(hint, Type { lines: 0, centered: true, ..BODY }, c.text_quiet).max_w(420.0));
    }
    let mut buttons = row().gap(8.0);
    if on && !busy {
        buttons = buttons.kid(Pill { id: id.with("again"), text: "Try again".into(), icon: Some("refresh"), tonal: false }.build(look, ui).click(Act::AskWeather(true)));
    }
    let settings = Pill { id: id.with("settings"), text: "Weather settings".into(), icon: Some("settings"), tonal: false };
    e.kid(buttons.kid(settings.build(look, ui).click(Act::OpenPage("region"))))
}

// ── The sky ─────────────────────────────────────────────────────────────

const SKY: f32 = 190.0;

fn colours(sky: &str, day: bool) -> (Color, Color) {
    let (a, b) = match (sky, day) {
        ("clear", true) => (0x3d8fd6, 0x8fcdf2),
        ("clear", false) => (0x0a1633, 0x26315c),
        ("partly", true) => (0x4f8cc4, 0xa9c8de),
        ("partly", false) => (0x121d38, 0x353f62),
        ("fog", true) => (0x86929e, 0xc2cad1),
        ("fog", false) => (0x2f363f, 0x545c66),
        ("rain", true) => (0x43546a, 0x7c8a9a),
        ("rain", false) => (0x1b2330, 0x3a4555),
        ("storm", _) => (0x232836, 0x474f63),
        ("snow", true) => (0x97adc1, 0xdbe5ee),
        ("snow", false) => (0x3a4658, 0x66768c),
        (_, true) => (0x66778a, 0xa3afbb),
        (_, false) => (0x252d3a, 0x454f5e),
    };
    (rgb(a), rgb(b))
}

/// There and back in `2 × ms`, slow at both ends: 0…1
fn sway(t: f32, ms: f32) -> f32 {
    (1.0 - (t / ms * PI).cos()) / 2.0
}
/// Through `span` over and over, starting somewhere before it
fn falling(t: f32, ms: f32, from: f32, to: f32) -> f32 {
    from + (to - from) * (t / ms).fract()
}

struct Air {
    stars: bool,
    drops: bool,
    flakes: bool,
    fog: bool,
    storm: bool,
    /// How many clouds, and what they are made of
    clouds: usize,
    cloud: Color,
    puff: Vec<Cubic>,
}
impl Air {
    /// Everything behind the words, `t` milliseconds in
    fn draw(&self, p: &mut Painter, r: Rect, t: f32) {
        let ball = |p: &mut Painter, x: f32, y: f32, size: f32, c: Color| p.boxed(Rect::new(r.x + x, r.y + y, size, size), [size / 2.0; 4], c, None);
        for i in (0..18).filter(|_| self.stars) {
            let wait = (i * 233 % 1600) as f32;
            let at = t % (wait + 2000.0) - wait;
            let light = if at < 0.0 { 0.25 } else if at < 900.0 { 0.25 + 0.75 * at / 900.0 } else { 1.0 - 0.75 * (at - 900.0) / 1100.0 };
            ball(p, (i * 137) as f32 % r.w, (i * 53) as f32 % (r.h * 0.75), if i % 3 == 0 { 3.0 } else { 2.0 }, white(light));
        }
        const CLOUDS: [(f32, f32, f32, f32); 4] = [(0.5, 24.0, 150.0, 0.85), (0.66, 54.0, 110.0, 0.6), (0.42, 76.0, 130.0, 0.7), (0.78, 14.0, 90.0, 0.5)];
        for (i, (x, y, w, light)) in CLOUDS.into_iter().enumerate().take(self.clouds) {
            let i = i as f32;
            let x = r.x + x * r.w + (40.0 + i * 12.0) * sway(t, 9000.0 + i * 2500.0);
            // the shape is round; a cloud is as wide as it, squeezed into its height
            let h = w * 0.62;
            p.outline(Rect::new(x + (w - h) / 2.0, r.y + y, h, h), &self.puff, self.cloud.fade(light));
        }
        for i in (0..28).filter(|_| self.drops) {
            let y = falling(t, (700 + i * 53 % 400) as f32, -20.0 - (i * 37 % 120) as f32, r.h + 10.0);
            let x = (i * 97) as f32 % r.w;
            let (cx, cy) = (r.x + x + 1.0, r.y + y + 7.0);
            p.within(najm_ui::paint::Affine::turn(cx, cy, 14.0, 1.0, 1.0), 1.0, None, |p| p.boxed(Rect::new(cx - 1.0, cy - 7.0, 2.0, 14.0), [1.0; 4], white(0.55), None));
        }
        for i in (0..24).filter(|_| self.flakes) {
            let y = falling(t, (3800 + i * 131 % 1800) as f32, -10.0 - (i * 41 % 140) as f32, r.h + 10.0);
            ball(p, (i * 89) as f32 % r.w + 14.0 * sway(t, 1400.0), y, (4 + i % 3) as f32, white(0.85));
        }
        for i in (0..4).filter(|_| self.fog) {
            let k = i as f32;
            let x = (-60.0 + k * 20.0) + (120.0 - k * 30.0) * sway(t, 7000.0 + k * 1300.0);
            p.boxed(Rect::new(r.x + x, r.y + 40.0 + k * 34.0, r.w * 0.9, 16.0), [8.0; 4], white(0.22), None);
        }
        if self.storm {
            // two flashes, close together
            let at = t % 3790.0 - 3200.0;
            let steps = [(0.0, 0.0), (60.0, 0.55), (240.0, 0.0), (290.0, 0.35), (590.0, 0.0)];
            let flash = steps.windows(2).find(|w| at >= w[0].0 && at < w[1].0).map_or(0.0, |w| w[0].1 + (w[1].1 - w[0].1) * (at - w[0].0) / (w[1].0 - w[0].0));
            p.boxed(r, [0.0; 4], white(flash), None);
        }
    }
}

fn sky(ui: &mut Ui<Act>, id: Id, w: &Weather, now: &Now, width: f32) -> El<Act> {
    let sky = now.sky.as_str();
    let (top, bottom) = colours(sky, now.day);
    let (top, bottom) = (ui.tint(id.with("top"), top, 600.0), ui.tint(id.with("bottom"), bottom, 600.0));
    let open = matches!(sky, "clear" | "partly");
    let puffy = ui.shapes.morph(Shape::Puffy, Shape::Puffy).at(1.0);
    let air = Air {
        stars: !now.day && open,
        drops: matches!(sky, "rain" | "storm"),
        flakes: sky == "snow",
        fog: sky == "fog",
        storm: sky == "storm",
        clouds: match sky {
            "clear" => 0,
            "partly" => 2,
            _ => 4,
        },
        cloud: if matches!(sky, "rain" | "storm") { rgb(0xc7ced8) } else { white(1.0) },
        puff: puffy,
    };
    // One clock for everything up here
    let turn = ui.cycle(40_000.0);
    let t = (ui.time() * 1000.0 % 86_400_000.0) as f32;

    let mut hero = stack().fill_w().h(SKY).round(26.0).clip().kid(draw(move |p, r| p.gradient_down(r, 0.0, top, bottom)).fill_w().fill_h());
    if open {
        let at = |e: El<Act>| e.float((0.0, 0.0), (width - 150.0, 18.0));
        hero = hero.kid(at(if now.day {
            let sun = ui.shape(id.with("sun"), Shape::Sunny, 88.0, SUN, Tween::new(0.0, Curve::Linear)).turn(turn * 360.0);
            let glow = stack().sized(150.0, 150.0).round(75.0).bg(rgb(0xffe082).fade(0.18)).float((0.5, 0.5), (0.0, 0.0));
            stack().sized(110.0, 110.0).centered().kid(glow).kid(sun)
        } else {
            // a disc with a piece of the sky in front of it
            let shade = stack().sized(64.0, 64.0).round(32.0).bg(top).float((0.0, 0.0), (18.0, -10.0));
            stack().sized(110.0, 110.0).centered().kid(stack().sized(64.0, 64.0).round(32.0).bg(rgb(0xf4f1d0)).kid(shade))
        }));
    }
    hero = hero.kid(draw(move |p, r| air.draw(p, r, t)).fill_w().fill_h());
    let shade = Color([0.0, 0.0, 0.0, 0.28]);
    hero = hero.kid(draw(move |p, r| p.gradient(Rect::new(r.x, r.y, r.w * 0.6, r.h), [0.0; 4], shade, shade.fade(0.0))).fill_w().fill_h());

    let ink = white(1.0);
    let (hi, lo) = (degrees(w.days[0].max), degrees(w.days[0].min));
    let words = col()
        .gap(2.0)
        .kid(row().gap(5.0).middle().kid(icon("location_on", 15.0, 1.0, ink)).kid(text(&w.place, Type { weight: DEMI, ..BODY }, ink)))
        .kid(text(degrees(now.temp), Type { size: 68.0, weight: BOLD, ..BODY }, ink))
        .kid(text(&now.text, Type { size: 16.0, weight: DEMI, ..BODY }, ink))
        .kid(text(format!("Feels {}   ·   H {hi}   L {lo}", degrees(now.feels)), SMALL, white(0.85)));
    hero.kid(words.float((0.0, 0.5), (22.0, 0.0)))
}

// ── Hour by hour ────────────────────────────────────────────────────────

fn hours(look: &Look, id: Id, w: &Weather, width: f32) -> El<Act> {
    const STEP: f32 = 54.0;
    let c = &look.c;
    let temps = || w.hours.iter().map(|h| h.temp);
    let (lo, hi) = (temps().fold(f32::MAX, f32::min), temps().fold(f32::MIN, f32::max));
    let height = |t: f32| 34.0 + (1.0 - (t - lo) / (hi - lo).max(1.0)) * 34.0;
    let points: Vec<(f32, f32)> = temps().enumerate().map(|(i, t)| (i as f32 * STEP + STEP / 2.0, height(t))).collect();

    // A curve that is level at every hour
    let mut line = vec![];
    for p in points.windows(2) {
        let ((x0, y0), (x1, y1)) = (p[0], p[1]);
        let mid = (x0 + x1) / 2.0;
        line.extend((0..12).map(|i| {
            let t = i as f32 / 12.0;
            let s = 1.0 - t;
            let bend = |a: f32, b: f32, c: f32, d: f32| s * s * s * a + 3.0 * s * s * t * b + 3.0 * s * t * t * c + t * t * t * d;
            (bend(x0, mid, mid, x1), bend(y0, y0, y1, y1))
        }));
    }
    line.extend(points.last());
    let ink = c.primary;
    let curve = draw(move |p, r| {
        let line: Vec<_> = line.iter().map(|(x, y)| (r.x + x, r.y + y)).collect();
        p.under(&line, r.y + 74.0, |y| ink.fade(0.28 * (1.0 - (y - r.y - 30.0) / 44.0).clamp(0.0, 1.0)));
        p.stroke(&line, 2.5, ink);
    });

    let mut all = stack().sized((w.hours.len() as f32 * STEP).max(width), 118.0).kid(curve.fill_w().fill_h());
    for (i, h) in w.hours.iter().enumerate() {
        let (x, y) = points[i];
        let mut at = |y: f32, e: El<Act>| {
            let line = row().w(STEP).along(Side::Center).kid(e);
            all = std::mem::replace(&mut all, stack()).kid(line.float((0.0, 0.0), (x - STEP / 2.0, y)));
        };
        at(y - 24.0, text(degrees(h.temp), Type { weight: BOLD, ..SMALL }, c.text));
        at(y - 4.0, stack().sized(8.0, 8.0).round(4.0).bg(if i == 0 { c.primary } else { c.surface }).edge(2.0, c.primary));
        at(76.0, icon(symbol(&h.icon), 18.0, 1.0, if h.day { c.text } else { c.text_quiet }));
        let (name, weight) = if i == 0 { ("Now", BOLD) } else { (h.time.as_str(), BODY.weight) };
        at(98.0, text(name, Type { size: 11.0, weight, ..BODY }, c.text_quiet));
        if h.pop >= 20.0 {
            at(2.0, text(format!("{}%", h.pop), Type { size: 10.0, weight: BOLD, ..BODY }, RAIN));
        }
    }
    let caption = text("NEXT 24 HOURS", CAPTION, c.text_quiet).pad([4.0, 0.0, 0.0, 0.0]);
    col().fill_w().gap(6.0).kid(caption).kid(scroll(id.with("hours"), Axis::X, all).fill_w().h(118.0))
}

// ── The week ────────────────────────────────────────────────────────────

fn warmth(v: f32, imperial: bool) -> Color {
    let c = if imperial { (v - 32.0) * 5.0 / 9.0 } else { v };
    let stops = [(-5.0, 0x7aa2f7), (5.0, 0x5ec4e8), (14.0, 0x7ed6a7), (22.0, 0xc9d86a), (28.0, 0xffb454), (36.0, 0xf2706b)];
    if c <= stops[0].0 {
        return rgb(stops[0].1);
    }
    let between = stops.windows(2).find(|w| c <= w[1].0);
    between.map_or(rgb(stops[5].1), |w| rgb(w[0].1).mix(rgb(w[1].1), (c - w[0].0) / (w[1].0 - w[0].0)))
}

fn week(look: &Look, ui: &mut Ui<Act>, id: Id, w: &Weather, now: &Now, width: f32) -> El<Act> {
    let (c, imperial) = (&look.c, w.units == "imperial");
    let lo = w.days.iter().map(|d| d.min).fold(f32::MAX, f32::min);
    let span = (w.days.iter().map(|d| d.max).fold(f32::MIN, f32::max) - lo).max(1.0);
    let mut list = col().w(width).gap(2.0).kid(text("7 DAYS", CAPTION, c.text_quiet).pad([4.0, 0.0, 0.0, 4.0]));
    for (i, d) in w.days.iter().enumerate() {
        let id = id.with(("day", i));
        let bg = if i == 0 { c.primary.fade(0.1) } else { c.surface_container_high.fade(if ui.hot(id) { 1.0 } else { 0.0 }) };
        let (from, to) = ((d.min - lo) / span, (d.max - lo) / span);
        let (cold, warm, rest, rim) = (warmth(d.min, imperial), warmth(d.max, imperial), c.surface_container_highest, c.surface);
        let here = (i == 0).then(|| ((now.temp - lo) / span).clamp(0.0, 1.0));
        let range = draw(move |p, r| {
            p.boxed(r, [3.0; 4], rest, None);
            p.gradient(Rect::new(r.x + r.w * from, r.y, (r.w * (to - from)).max(6.0), r.h), [3.0; 4], cold, warm);
            if let Some(at) = here {
                p.boxed(Rect::new(r.x + r.w * at - 5.0, r.y + r.h / 2.0 - 5.0, 10.0, 10.0), [5.0; 4], white(1.0), Some((2.0, rim)));
            }
        });
        let rain = if d.pop >= 20.0 { format!("{}%", d.pop) } else { String::new() };
        let line = row()
            .fill_w()
            .h(34.0)
            .pad_xy(8.0, 0.0)
            .gap(6.0)
            .middle()
            .round(12.0)
            .bg(bg)
            .id(id)
            .kid(text(&d.name, Type { weight: if i == 0 { BOLD } else { BODY.weight }, ..BODY }, c.text).w(46.0))
            .kid(icon(symbol(&d.icon), 18.0, 1.0, c.text))
            .kid(text(rain, Type { size: 10.0, weight: BOLD, ..BODY }, RAIN).w(30.0))
            .kid(row().w(28.0).along(Side::End).kid(text(degrees(d.min), BODY, c.text_quiet)))
            .kid(range.fill_w().h(6.0))
            .kid(text(degrees(d.max), Type { weight: BOLD, ..BODY }, c.text).w(28.0));
        list = list.kid(line);
    }
    list
}

// ── What else is measured ───────────────────────────────────────────────

/// How far the sun is on its way, 0 at sunrise and 1 at sunset
fn sun_way(w: &Weather) -> f32 {
    let Some((set, rise)) = w.sun() else { return 0.0 };
    let now = minutes(&w.local_time).unwrap_or(0);
    ((now - rise) as f32 / (set - rise).max(1) as f32).clamp(0.0, 1.0)
}

fn measures(look: &Look, ui: &mut Ui<Act>, id: Id, w: &Weather, now: &Now, width: f32) -> El<Act> {
    let (c, today) = (&look.c, &w.days[0]);
    let tile_w = (width - 8.0) / 2.0;
    let tile = |title: &str, value: String, note: String, extra: Option<El<Act>>| {
        let words = col()
            .gap(2.0)
            .kid(text(title, Type { size: 10.0, weight: BOLD, spacing: 1.0, ..BODY }, c.text_quiet))
            .kid(text(value, Type { size: 16.0, weight: BOLD, ..BODY }, c.text))
            .kid(text(note, Type { size: 11.0, ..BODY }, c.text_quiet));
        stack().sized(tile_w, 74.0).round(18.0).bg(c.surface_container_high).kid(words.float((0.0, 0.0), (12.0, 12.0))).kids(extra)
    };

    let compass = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][(now.wind_dir.rem_euclid(360.0) / 45.0).round() as usize % 8];
    let needle = ui.glide(id.with("wind"), now.wind_dir + 180.0, look.m.island());
    let dial = stack().sized(34.0, 34.0).round(17.0).edge(1.5, c.outline_quiet).centered().kid(icon("navigation", 18.0, 1.0, c.primary).turn(needle));
    let wind = tile("WIND", format!("{} {}", now.wind.round(), w.speed), format!("{compass} · gusts {}", now.gusts.round()), Some(dial.float((1.0, 0.0), (-10.0, 10.0))));

    let feel = if now.humidity > 70.0 { "Damp" } else if now.humidity < 30.0 { "Dry" } else { "Comfortable" };
    let level = stack().sized(8.0, 50.0 * now.humidity / 100.0).round(4.0).bg(RAIN).float((0.0, 1.0), (0.0, 0.0));
    let glass = stack().sized(8.0, 50.0).round(4.0).bg(c.surface_container_highest).kid(level).float((1.0, 0.0), (-12.0, 12.0));
    let humidity = tile("HUMIDITY", format!("{}%", now.humidity), feel.into(), Some(glass));

    let strength = match today.uv {
        ..3.0 => "Low",
        ..6.0 => "Moderate",
        ..8.0 => "High",
        ..11.0 => "Very high",
        _ => "Extreme",
    };
    let (uv, rim) = ((today.uv / 11.0).min(1.0), c.surface);
    let scale = draw(move |p, r| {
        let stops = [(0.0, rgb(0x7ed6a7)), (0.35, SUN), (0.65, rgb(0xff8a65)), (1.0, rgb(0xba68c8))];
        for (i, s) in stops.windows(2).enumerate() {
            let radii = [[3.0, 0.0, 0.0, 3.0], [0.0; 4], [0.0, 3.0, 3.0, 0.0]][i];
            p.gradient(Rect::new(r.x + r.w * s[0].0, r.y, r.w * (s[1].0 - s[0].0), r.h), radii, s[0].1, s[1].1);
        }
        p.boxed(Rect::new(r.x + r.w * uv - 5.0, r.y + r.h / 2.0 - 5.0, 10.0, 10.0), [5.0; 4], white(1.0), Some((2.0, rim)));
    });
    let uv = tile("UV INDEX", today.uv.round().to_string(), format!("{strength} today"), Some(scale.sized(50.0, 6.0).float((1.0, 0.0), (-14.0, 34.0))));

    let way = sun_way(w);
    let up = way > 0.0 && way < 1.0;
    let track = c.outline_quiet;
    let arc = draw(move |p, r| {
        let (cx, cy, radius) = (r.x + r.w / 2.0, r.bottom() - 3.0, r.w / 2.0 - 4.0);
        let on = |a: f32| (cx - radius * a.cos(), cy - radius * a.sin());
        // dashes of three pixels, three apart
        let mut s = 0.0;
        while s < radius * PI {
            p.stroke(&[on((s + 1.0) / radius), on((s + 2.0).min(radius * PI) / radius)], 2.0, track);
            s += 6.0;
        }
        let (x, y) = on(way * PI);
        p.boxed(Rect::new(x - 5.0, y - 5.0, 10.0, 10.0), [5.0; 4], SUN, None);
    });
    let (value, note) = if up { (format!("↓ {}", today.sunset), "sunset") } else { (format!("↑ {}", today.sunrise), "sunrise") };
    let sun = tile("SUN", value, note.into(), Some(arc.sized(56.0, 34.0).float((1.0, 0.0), (-10.0, 10.0))));

    let note = if now.pressure > 1020.0 { "High · settled" } else if now.pressure < 1005.0 { "Low · unsettled" } else { "Normal" };
    let pressure = tile("PRESSURE", format!("{} hPa", now.pressure.round()), note.into(), None);
    let unit = if w.units == "imperial" { "mi" } else { "km" };
    let far = now.visibility.unwrap_or(10.0);
    let note = if far >= 10.0 { "Clear view" } else if far >= 4.0 { "Hazy" } else { "Poor" };
    let visibility = tile("VISIBILITY", now.visibility.map_or("–".into(), |v| format!("{v} {unit}")), note.into(), None);

    let two = |a, b| row().gap(8.0).kid(a).kid(b);
    col().w(width).gap(8.0).kid(two(wind, humidity)).kid(two(uv, sun)).kid(two(pressure, visibility))
}

fn foot(look: &Look, ui: &mut Ui<Act>, id: Id, w: &Weather) -> El<Act> {
    let c = &look.c;
    let old = !w.stale.is_empty();
    let ago = ((look.s.now.timestamp().as_second() - w.updated) as f32 / 60.0).round().max(0.0);
    let updated = if ago < 1.0 { "updated just now".into() } else { format!("updated {ago} min ago") };
    let about = if old { format!("Offline · showing the last forecast ({updated})") } else { format!("Open-Meteo · {updated}") };
    let turn = ui.glide(id.with("turn"), if look.s.weather_busy { 360.0 } else { 0.0 }, Tween::new(800.0, Curve::Linear));
    let mut button = |name| IconButton { size: 30.0, ..IconButton::new(id.with(name), name) }.build(look, ui);
    row()
        .fill_w()
        .gap(6.0)
        .middle()
        .kid(icon(if old { "cloud_off" } else { "public" }, 15.0, 0.0, c.text_quiet))
        .kid(text(about, SMALL, c.text_quiet).fill_w())
        .kid(button("refresh").turn(turn).click(Act::AskWeather(true)))
        .kid(button("settings").click(Act::OpenPage("region")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_follow_the_temperature() {
        assert_eq!(warmth(-20.0, false), rgb(0x7aa2f7));
        assert_eq!(warmth(40.0, false), rgb(0xf2706b));
        assert_eq!(warmth(57.2, true), warmth(14.0, false));
    }
    #[test]
    fn the_sun_goes_from_rise_to_set() {
        let day = crate::services::weather::Day { sunrise: "06:00".into(), sunset: "18:00".into(), ..Default::default() };
        let at = |t: &str| sun_way(&Weather { local_time: t.into(), days: vec![day.clone()], ..Default::default() });
        assert_eq!([at("05:00"), at("12:00"), at("20:00")], [0.0, 0.5, 1.0]);
    }
}
