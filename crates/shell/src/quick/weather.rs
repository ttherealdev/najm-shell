use super::{Do, act};
use crate::act::Act;
use crate::app::{Look, Shape};
use crate::services::screen::minutes;
use crate::services::weather::{Day, Hour, Now, Weather, icon as symbol};
use crate::theme::{BODY, SMALL};
use crate::widgets::{IconButton, Pill};
use najm_core::paths;
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::effect::{Effect, Input, Value};
use najm_ui::el::{El, Side, Ui, col, draw, effect, icon, row, stack, text};
use najm_ui::images::{Fit, Pixels, Source};
use najm_ui::paint::{Color, Rect};
use najm_ui::text::{BOLD, DEMI, MEDIUM, Type};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

const TALL: f32 = 262.0;
const SPAN: usize = 25;
const BEFORE: usize = 3;
const RAIN: Color = rgb(0x5ec4e8);

const fn rgb(v: u32) -> Color {
    Color([(v >> 16 & 255) as f32 / 255.0, (v >> 8 & 255) as f32 / 255.0, (v & 255) as f32 / 255.0, 1.0])
}
fn white(a: f32) -> Color {
    Color([1.0, 1.0, 1.0, a])
}
fn degrees(v: f32) -> String {
    // NOTE: -0.3 is no "-0°".
    format!("{}°", v.round() + 0.0).replace('-', "−")
}

pub fn view(look: &Look, ui: &mut Ui<Act>, id: Id, width: f32) -> El<Act> {
    let page = col().fill_w().pad([16.0, 10.0, 16.0, 14.0]).gap(12.0);
    let Some((w, now)) = look.s.weather.as_deref().and_then(|w| Some((w, w.now()?))) else {
        return page.kid(nothing(look, ui, id));
    };
    let day = look.s.quick.day.min(w.days.len() - 1);
    let p = Part::of(w, day);
    let scene = id.with("scene");
    let wide = width - 32.0;
    let over = if ui.hot(scene) { ui.pointer_in(scene) } else { None };
    let home = ui.glide(id.with("at"), p.here, look.m.emphasized());
    let at = over.map_or(home, |(x, _)| (x / wide).clamp(0.0, 1.0));
    let there = over.map(|_| &p.hours[(at * (p.hours.len() - 1) as f32).round() as usize]);
    page.kid(head(look, ui, id, w, now, day, there))
        .kid(landscape(look, ui, scene, w, &p, day, (wide, at)))
        .kid(week(look, ui, id, w, day, wide))
        .kid(facts(look, ui, id, w, now, day, there))
}

struct Part<'a> {
    hours: &'a [Hour],
    from: f32,
    here: f32,
}
impl<'a> Part<'a> {
    fn of(w: &'a Weather, day: usize) -> Self {
        let last = w.week.len();
        let start = if day == 0 { w.hour.saturating_sub(BEFORE) } else { day * 24 }.min(last - 24);
        let hours = &w.week[start..(start + SPAN).min(last)];
        let steps = (hours.len() - 1) as f32;
        let here = if day == 0 {
            let into = (minutes(&w.local_time).unwrap_or(0) % 60) as f32 / 60.0;
            ((w.hour - start) as f32 + into) / steps
        } else {
            let warmest = hours.iter().enumerate().max_by(|a, b| a.1.temp.total_cmp(&b.1.temp)).map_or(13, |h| h.0);
            warmest as f32 / steps
        };
        Self { hours, from: (start % 24 * 60) as f32, here: here.clamp(0.0, 1.0) }
    }
    fn range(&self) -> (f32, f32) {
        let all = || self.hours.iter().map(|h| h.temp);
        let (lo, hi) = (all().fold(f32::MAX, f32::min), all().fold(f32::MIN, f32::max));
        let more = ((8.0 - (hi - lo)) / 2.0).max(0.0);
        (lo - more, hi + more)
    }
    fn height(&self, at: f32) -> f32 {
        let (lo, hi) = self.range();
        let x = at * (self.hours.len() - 1) as f32;
        let (i, t) = (x.floor() as usize, x.fract());
        let (a, b) = (&self.hours[i], &self.hours[(i + 1).min(self.hours.len() - 1)]);
        let v = a.temp + (b.temp - a.temp) * t * t * (3.0 - 2.0 * t);
        0.80 - 0.25 * (v - lo) / (hi - lo)
    }
    // NOTE: What shaders/weather.frag reads: warmth, clouds, rain; and snow, storm, fog. A pixel an hour.
    fn pixels(&self) -> [Vec<u8>; 2] {
        let (lo, hi) = self.range();
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let wet = |h: &Hour| 0.35 + h.rain / 5.0;
        let yes = |h: &Hour, sky: &str, much: f32| if h.sky == sky { byte(much) } else { 0 };
        let air = self.hours.iter().flat_map(|h| {
            let rain = if h.sky == "storm" { byte(wet(h).max(0.6)) } else { yes(h, "rain", wet(h)) };
            [byte((h.temp - lo) / (hi - lo)), byte(h.cloud / 100.0), rain, 255]
        });
        let more = self.hours.iter().flat_map(|h| [yes(h, "snow", 0.45 + h.rain / 3.0), yes(h, "storm", 1.0), yes(h, "fog", 1.0), 255]);
        [air.collect(), more.collect()]
    }
}

fn wet(h: &Hour) -> Option<&'static str> {
    let much = h.rain > 0.05 || h.pop >= 40.0;
    match h.sky.as_str() {
        "storm" => Some("Storm"),
        "snow" if much => Some("Snow"),
        "rain" if much => Some("Rain"),
        _ => None,
    }
}
// NOTE: The first wet stretch: what falls, in which hour it begins and in which it is over.
fn stretch(hours: &[Hour]) -> Option<(&'static str, usize, Option<usize>)> {
    let from = hours.iter().position(|h| wet(h).is_some())?;
    let to = hours[from..].iter().position(|h| wet(h).is_none()).map(|n| from + n);
    let part = &hours[from..to.unwrap_or(hours.len())];
    let what = if part.iter().any(|h| h.sky == "storm") { "Storm" } else { wet(&part[0])? };
    Some((what, from, to))
}

fn advice(w: &Weather, now: &Now) -> String {
    let ahead = &w.week[w.hour.min(w.week.len() - 1)..];
    let imperial = w.units == "imperial";
    let time = |i: usize| ahead[i].time.as_str();
    match stretch(&ahead[..ahead.len().min(15)]) {
        Some((what, 0, Some(to))) => return format!("{what} until {}", time(to)),
        Some((what, 0, None)) => return format!("{what} for the rest of the day"),
        Some((what, from, Some(to))) => return format!("{what} from {} until {}", time(from), time(to)),
        Some((what, from, None)) => return format!("{what} from {} on", time(from)),
        None => {}
    }
    if now.gusts >= if imperial { 31.0 } else { 50.0 } {
        return format!("Strong wind, with gusts of {} {}", now.gusts.round(), w.speed);
    }
    let today = &w.days[0];
    if now.day && today.uv >= 8.0 {
        return format!("Strong sun today: UV {}", today.uv.round());
    }
    if let Some(next) = w.days.get(1) {
        let change = next.max - today.max;
        if change.abs() >= if imperial { 7.0 } else { 4.0 } {
            return format!("{} tomorrow: {}", if change > 0.0 { "Warmer" } else { "Colder" }, degrees(next.max));
        }
    }
    let rainy = w.days.iter().enumerate().skip(1).find(|(i, _)| w.week.get(i * 24..(i + 1) * 24).and_then(stretch).is_some());
    rainy.map_or("No rain in sight this week".into(), |(i, d)| if i == 1 { "Dry today, rain tomorrow".into() } else { format!("Dry until {}", long(&d.name)) })
}
fn day_advice(w: &Weather, day: usize) -> String {
    let hours = w.week.get(day * 24..(day + 1) * 24).unwrap_or_default();
    match stretch(hours) {
        Some((what, 0, None)) => format!("{what} all day"),
        Some((what, from, Some(to))) => format!("{what} from {} until {}", hours[from].time, hours[to].time),
        Some((what, from, None)) => format!("{what} from {} on", hours[from].time),
        None => "Dry all day".into(),
    }
}
fn long(name: &str) -> &str {
    let all = [("Mon", "Monday"), ("Tue", "Tuesday"), ("Wed", "Wednesday"), ("Thu", "Thursday"), ("Fri", "Friday"), ("Sat", "Saturday"), ("Sun", "Sunday")];
    all.iter().find(|d| d.0 == name).map_or(name, |d| d.1)
}

fn head(look: &Look, ui: &mut Ui<Act>, id: Id, w: &Weather, now: &Now, day: usize, there: Option<&Hour>) -> El<Act> {
    let c = &look.c;
    let d = &w.days[day];
    let (big, title, note) = match (there, day) {
        (Some(h), _) => {
            let rain = if h.pop >= 10.0 { format!("  ·  {}% rain", h.pop) } else { String::new() };
            (h.temp, h.text.clone(), format!("{}{rain}  ·  wind {} {}", h.time, h.wind.round(), w.speed))
        }
        (None, 0) => (now.temp, now.text.clone(), advice(w, now)),
        _ => (d.max, format!("{}: {}", long(&d.name), d.text.to_lowercase()), day_advice(w, day)),
    };
    let place = w.place.split(',').next().unwrap_or_default();
    let old = !w.stale.is_empty();
    let below = match (there, day) {
        (None, 0) => format!("{place}  ·  feels like {}", degrees(now.feels)),
        _ => place.to_string(),
    };
    let words = col()
        .fill_w()
        .gap(1.0)
        .kid(text(title, Type { size: 20.0, weight: BOLD, ..BODY }, c.text).fill_w())
        .kid(text(note, Type { size: 14.0, weight: MEDIUM, tabular: true, ..BODY }, c.primary).fill_w())
        .kid(text(below, SMALL, c.text_quiet).fill_w());
    let turn = ui.glide(id.with("turn"), if look.s.weather_busy { 360.0 } else { 0.0 }, Tween::new(800.0, Curve::Linear));
    let mut button = |name| IconButton { size: 32.0, icon_size: 18.0, ..IconButton::new(id.with(name), name) }.build(look, ui);
    let mut tools = row().gap(2.0).middle();
    if old {
        let ago = ((look.s.now.timestamp().as_second() - w.updated) as f32 / 60.0).max(0.0);
        let ago = if ago < 90.0 { format!("{ago:.0} min") } else if ago < 2880.0 { format!("{:.0} h", ago / 60.0) } else { format!("{:.0} days", ago / 1440.0) };
        tools = tools.kid(row().h(26.0).pad_xy(10.0, 0.0).gap(5.0).middle().round(13.0).bg(c.surface_container_high).kid(icon("cloud_off", 14.0, 0.0, c.text_quiet)).kid(text(format!("{ago} old"), SMALL, c.text_quiet)));
    }
    let tools = tools.kid(button("refresh").turn(turn).click(Act::AskWeather(true))).kid(button("settings").click(Act::OpenPage("region")));
    let big = text(degrees(big), Type { size: 62.0, weight: BOLD, ..BODY }, c.text);
    row().fill_w().gap(16.0).middle().pad([6.0, 0.0, 0.0, 0.0]).kid(big).kid(words).kid(col().h(70.0).kid(tools))
}

fn landscape(look: &Look, ui: &mut Ui<Act>, id: Id, w: &Weather, p: &Part, day: usize, (wide, at): (f32, f32)) -> El<Act> {
    let c = &look.c;
    let [air, more] = p.pixels();
    let input = |name: &str, data: Vec<u8>| {
        let mut h = DefaultHasher::new();
        ("weather", &data).hash(&mut h);
        let size = (p.hours.len() as u32, 1);
        Input { name: name.into(), source: Source::Pixels(h.finish(), Arc::new(Pixels { w: size.0, h: 1, data })), fit: Fit::Cover, size: Some(size) }
    };
    let sun = &w.days[day.min(w.days.len() - 1)];
    let minute = |t: &str, or: i32| minutes(t).unwrap_or(or) as f32;
    let three = |c: Color| Value::Three([c.0[0], c.0[1], c.0[2]]);
    ui.cycle(60_000.0);
    let scene = Effect {
        shader: paths::shell_dir().join("shaders/weather.frag"),
        inputs: vec![input("u_air", air), input("u_more", more)],
        values: vec![
            ("u_time", Value::Number((ui.time() % 3600.0) as f32)),
            ("u_from", Value::Number(p.from)),
            ("u_rise", Value::Number(minute(&sun.sunrise, 360))),
            ("u_set", Value::Number(minute(&sun.sunset, 1080))),
            ("u_at", Value::Number(at)),
            ("u_count", Value::Number(p.hours.len() as f32)),
            ("u_round", Value::Number(26.0)),
            ("u_res", Value::Two([wide, TALL])),
            ("u_ink", three(if c.dark() { c.primary } else { c.primary.mix(c.primary_container, 0.4) })),
            ("u_deep", three(if c.dark() { c.surface_container } else { c.on_primary_container })),
        ],
    };
    let seen = ui.glide_in(id.with(("day", day)), 0.0, 1.0, Tween::new(320.0, Curve::OutCubic));
    let mut all = stack().sized(wide, TALL).id(id).kid(effect(scene).fill_w().fill_h().opacity(seen));

    let (x, ground) = (at * wide, p.height(at) * TALL);
    let line = move |q: &mut najm_ui::paint::Painter, r: Rect| {
        let mut y = 26.0;
        while y < ground - 9.0 {
            q.boxed(Rect::new(r.x + x - 0.75, r.y + y, 1.5, 4.0), [0.75; 4], white(0.34), None);
            y += 9.0;
        }
        q.boxed(Rect::new(r.x + x - 5.5, r.y + ground - 5.5, 11.0, 11.0), [5.5; 4], white(1.0), Some((3.0, Color([0.0, 0.0, 0.0, 0.28]))));
    };
    all = all.kid(draw(line).fill_w().fill_h());

    let steps = (p.hours.len() - 1) as f32;
    let ink = white(0.95);
    let first = (0..p.hours.len()).find(|i| (p.from as usize / 60 + i).is_multiple_of(3)).unwrap_or(0);
    for i in (first..p.hours.len()).step_by(3).filter(|i| (1..p.hours.len() - 1).contains(i)) {
        let h = &p.hours[i];
        let k = i as f32 / steps;
        let near = ((k - at).abs() * wide / 26.0).min(1.0);
        let mut put = |y: f32, e: El<Act>| {
            all = std::mem::replace(&mut all, stack()).kid(row().w(56.0).along(Side::Center).kid(e).float((0.0, 0.0), (k * wide - 28.0, y)));
        };
        put(p.height(k) * TALL + 11.0, text(degrees(h.temp), Type { size: 13.0, weight: BOLD, tabular: true, ..BODY }, ink.fade(0.35 + 0.65 * near)));
        put(TALL - 21.0, text(&h.time, Type { size: 11.0, weight: MEDIUM, tabular: true, ..BODY }, white(0.62)));
    }
    all
}

fn warmth(v: f32, imperial: bool) -> Color {
    let c = if imperial { (v - 32.0) * 5.0 / 9.0 } else { v };
    let stops = [(-5.0, 0x7aa2f7), (5.0, 0x5ec4e8), (14.0, 0x7ed6a7), (22.0, 0xc9d86a), (28.0, 0xffb454), (36.0, 0xf2706b)];
    if c <= stops[0].0 {
        return rgb(stops[0].1);
    }
    let between = stops.windows(2).find(|w| c <= w[1].0);
    between.map_or(rgb(stops[5].1), |w| rgb(w[0].1).mix(rgb(w[1].1), (c - w[0].0) / (w[1].0 - w[0].0)))
}

fn week(look: &Look, ui: &mut Ui<Act>, id: Id, w: &Weather, day: usize, wide: f32) -> El<Act> {
    const GAP: f32 = 6.0;
    let (c, imperial) = (&look.c, w.units == "imperial");
    let lo = w.days.iter().map(|d| d.min).fold(f32::MAX, f32::min);
    let span = (w.days.iter().map(|d| d.max).fold(f32::MIN, f32::max) - lo).max(6.0);
    let one = (wide - GAP * (w.days.len() - 1) as f32) / w.days.len() as f32;
    let mut all = row().fill_w().gap(GAP);
    for (i, d) in w.days.iter().enumerate() {
        let (id, on) = (id.with(("day", i)), i == day);
        let bg = if on { c.secondary_container } else if ui.hot(id) { c.surface_container_high } else { c.surface_container };
        let bg = ui.tint(id.with("bg"), bg, look.m.fast_ms());
        let r = ui.glide(id.with("r"), if on { 30.0 } else { 18.0 }, look.m.island());
        let (ink, quiet) = if on { (c.on_secondary_container, c.on_secondary_container.fade(0.7)) } else { (c.text, c.text_quiet) };
        let (cold, warm) = (warmth(d.min, imperial), warmth(d.max, imperial));
        let (from, to) = ((d.max - lo) / span, (d.min - lo) / span);
        let back = ink.alpha(0.10);
        let bar = draw(move |p, r| {
            p.boxed(r, [r.w / 2.0; 4], back, None);
            let (top, low) = (r.y + r.h * (1.0 - from), r.y + r.h * (1.0 - to));
            p.gradient_down(Rect::new(r.x, top, r.w, (low - top).max(r.w)), r.w / 2.0, warm, cold);
        });
        let rain = if d.pop >= 25.0 && matches!(d.sky.as_str(), "rain" | "snow" | "storm") { format!("{}%", d.pop) } else { String::new() };
        let tile = col()
            .w(one)
            .h(150.0)
            .pad_xy(0.0, 11.0)
            .middle()
            .round(r)
            .bg(bg)
            .id(id)
            .click(act(Do::Day(i)))
            .kid(text(&d.name, Type { weight: if on { BOLD } else { DEMI }, ..SMALL }, ink))
            .kid(stack().h(28.0).centered().kid(icon(symbol(&d.icon), 21.0, 1.0, ink)))
            .kid(row().h(19.0).kid(text(rain, Type { size: 10.0, weight: BOLD, ..BODY }, if c.dark() { RAIN } else { rgb(0x1879a8) })))
            .kid(
                row().h(60.0).gap(7.0).kid(bar.w(6.0).fill_h()).kid(
                    col()
                        .fill_h()
                        .kid(text(degrees(d.max), Type { weight: BOLD, tabular: true, ..BODY }, ink))
                        .kid(najm_ui::el::filler())
                        .kid(text(degrees(d.min), Type { tabular: true, ..SMALL }, quiet)),
                ),
            );
        all = all.kid(tile);
    }
    all
}

fn facts(look: &Look, ui: &mut Ui<Act>, id: Id, w: &Weather, now: &Now, day: usize, there: Option<&Hour>) -> El<Act> {
    let c = &look.c;
    let d: &Day = &w.days[day];
    let one = |sign: El<Act>, words: String| row().gap(6.0).middle().kid(sign).kid(text(words, Type { weight: MEDIUM, tabular: true, ..SMALL }, c.text_quiet));
    let sign = |name| icon(name, 16.0, 1.0, c.primary);
    let strength = match d.uv {
        ..3.0 => "low",
        ..6.0 => "moderate",
        ..8.0 => "high",
        ..11.0 => "very high",
        _ => "extreme",
    };
    let mut all = row().fill_w().h(20.0).pad_xy(8.0, 0.0).middle();
    let mut kids = vec![];
    if day == 0 {
        let needle = ui.glide(id.with("wind"), now.wind_dir + 180.0, look.m.island());
        let speed = there.map_or(now.wind, |h| h.wind);
        kids.push(one(sign("navigation").turn(needle), format!("{} {}", speed.round(), w.speed)));
        kids.push(one(sign("water_drop"), format!("{}% humid", now.humidity)));
    } else {
        kids.push(one(sign("air"), format!("up to {} {}", d.wind.round(), w.speed)));
        let unit = if w.units == "imperial" { "in" } else { "mm" };
        kids.push(one(sign("water_drop"), if d.rain > 0.0 { format!("{} {unit}", d.rain) } else { "no rain".into() }));
    }
    kids.push(one(sign("wb_sunny"), format!("UV {} · {strength}", d.uv.round())));
    kids.push(one(sign("wb_twilight"), format!("{} – {}", d.sunrise, d.sunset)));
    if day == 0 && now.visibility.is_some_and(|v| v < 5.0) {
        let unit = if w.units == "imperial" { "mi" } else { "km" };
        kids.push(one(sign("visibility"), format!("{} {unit}", now.visibility.unwrap_or_default())));
    }
    let last = kids.len() - 1;
    for (i, k) in kids.into_iter().enumerate() {
        all = all.kid(k);
        if i < last {
            all = all.kid(najm_ui::el::filler());
        }
    }
    all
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

#[cfg(test)]
mod tests {
    use super::*;

    fn forecast(sky: impl Fn(usize) -> &'static str) -> Weather {
        let hour = |i: usize| Hour { time: format!("{:02}:00", i % 24), temp: 10.0 + (i % 24) as f32 / 2.0, sky: sky(i).into(), pop: 60.0, rain: 1.0, ..Hour::default() };
        let day = |i: usize| Day { name: ["Today", "Thu", "Fri", "Sat", "Sun", "Mon", "Tue"][i].into(), max: 20.0, min: 10.0, ..Day::default() };
        Weather { week: (0..168).map(hour).collect(), days: (0..7).map(day).collect(), hour: 10, local_time: "10:30".into(), now: Some(Now { day: true, ..Now::default() }), ..Weather::default() }
    }
    fn said(w: &Weather) -> String {
        advice(w, w.now().unwrap())
    }

    #[test]
    fn says_the_one_thing_worth_knowing() {
        assert_eq!(said(&forecast(|i| if (15..18).contains(&i) { "rain" } else { "clear" })), "Rain from 15:00 until 18:00");
        assert_eq!(said(&forecast(|i| if i < 13 { "snow" } else { "clear" })), "Snow until 13:00");
        assert_eq!(said(&forecast(|i| if (14..16).contains(&i) { "rain" } else if i == 16 { "storm" } else { "clear" })), "Storm from 14:00 until 17:00");
        assert_eq!(said(&forecast(|_| "rain")), "Rain for the rest of the day");
        assert_eq!(said(&forecast(|i| if i == 3 * 24 + 5 { "rain" } else { "clear" })), "Dry until Saturday");
        assert_eq!(said(&forecast(|_| "clear")), "No rain in sight this week");
        let mut w = forecast(|_| "clear");
        w.days[1].max = 27.0;
        assert_eq!(said(&w), "Warmer tomorrow: 27°");
        w.now.as_mut().unwrap().gusts = 70.0;
        w.speed = "km/h".into();
        assert_eq!(said(&w), "Strong wind, with gusts of 70 km/h");
        assert_eq!(day_advice(&forecast(|i| if i == 30 { "rain" } else { "clear" }), 1), "Rain from 06:00 until 07:00");
    }

    #[test]
    fn the_picture_begins_a_little_before_now() {
        let w = forecast(|_| "clear");
        let p = Part::of(&w, 0);
        assert_eq!((p.hours.len(), p.from, p.hours[0].time.as_str()), (SPAN, 420.0, "07:00"));
        assert!((p.here - 3.5 / 24.0).abs() < 1e-5);
        assert!(p.pixels().iter().all(|d| d.len() == SPAN * 4));
        let last = Part::of(&w, 6);
        assert_eq!((last.hours.len(), last.from), (24, 0.0));
        assert!((0.55..=0.80).contains(&last.height(1.0)) && (0.55..=0.80).contains(&last.height(0.37)));
    }

    #[test]
    fn colours_follow_the_temperature() {
        assert_eq!(warmth(-20.0, false), rgb(0x7aa2f7));
        assert_eq!(warmth(40.0, false), rgb(0xf2706b));
        assert_eq!(warmth(57.2, true), warmth(14.0, false));
        assert_eq!(degrees(-0.3), "0°");
    }
}
