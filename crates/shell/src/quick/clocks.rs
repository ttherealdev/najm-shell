use crate::act::Act;
use crate::app::Look;
use crate::clock;
use crate::theme::{BODY, SMALL};
use crate::widgets::Pill;
use jiff::{Zoned, tz::TimeZone};
use najm_ui::anim::Id;
use najm_ui::el::{El, Ui, col, draw, row, stack, text};
use najm_ui::paint::{Color, Painter, Rect};
use najm_ui::text::{BOLD, DEMI, Type};
use std::f32::consts::TAU;

pub const MOST: usize = 4;

pub fn city(zone: &str) -> String {
    zone.rsplit('/').next().unwrap_or(zone).replace('_', " ")
}
pub fn there(now: &Zoned, zone: &str) -> Option<Zoned> {
    Some(now.with_time_zone(TimeZone::get(zone).ok()?))
}
pub fn hours(look: &Look) -> &'static str {
    if look.s.settings.region.clock24 { "HH:mm" } else { "h:mm AP" }
}

// NOTE: How far ahead it is there, and which day: "+7 h · tomorrow".
fn apart(here: &Zoned, there: &Zoned) -> String {
    let minutes = (there.offset().seconds() - here.offset().seconds()) / 60;
    let sign = if minutes < 0 { "−" } else { "+" };
    let (h, m) = (minutes.abs() / 60, minutes.abs() % 60);
    let far = match (h, m) {
        (0, 0) => "same time".into(),
        (h, 0) => format!("{sign}{h} h"),
        (0, m) => format!("{sign}{m} min"),
        (h, m) => format!("{sign}{h}:{m:02} h"),
    };
    match there.date().cmp(&here.date()) {
        std::cmp::Ordering::Less => format!("{far} · yesterday"),
        std::cmp::Ordering::Equal => far,
        std::cmp::Ordering::Greater => format!("{far} · tomorrow"),
    }
}

fn face(t: &Zoned, back: Color, ink: Color, hand: Color) -> El<Act> {
    let (hour, minute) = (t.hour() as f32 + t.minute() as f32 / 60.0, t.minute() as f32);
    let paint = move |p: &mut Painter, r: Rect| {
        let ((x, y), size) = (r.centre(), r.w / 2.0);
        let at = |turn: f32, far: f32| (x + (turn * TAU).sin() * far * size, y - (turn * TAU).cos() * far * size);
        for i in 0..4 {
            let (px, py) = at(i as f32 / 4.0, 0.80);
            p.boxed(Rect::new(px - 1.25, py - 1.25, 2.5, 2.5), [1.25; 4], ink.fade(0.45), None);
        }
        p.stroke(&[(x, y), at(hour / 12.0, 0.46)], 3.0, ink);
        p.stroke(&[(x, y), at(minute / 60.0, 0.68)], 2.0, hand);
        p.boxed(Rect::new(x - 2.5, y - 2.5, 5.0, 5.0), [2.5; 4], ink, None);
    };
    stack().sized(44.0, 44.0).round(22.0).bg(back).kid(draw(paint).fill_w().fill_h())
}

pub fn view(look: &Look, ui: &mut Ui<Act>, id: Id, inner: f32) -> El<Act> {
    let (c, now) = (&look.c, &look.s.now);
    let all: Vec<(&String, Zoned)> = look.s.settings.region.clocks.iter().take(MOST).filter_map(|z| Some((z, there(now, z)?))).collect();
    if all.is_empty() {
        let add = Pill { id: id.with("add clock"), text: "Clock of another city".into(), icon: Some("public"), tonal: false };
        return row().fill_w().kid(add.build(look, ui).click(Act::OpenPage("region")));
    }
    const GAP: f32 = 8.0;
    let mut rows = col().fill_w().gap(GAP);
    for pair in all.chunks(2) {
        let one = (inner - GAP * (pair.len() - 1) as f32) / pair.len() as f32;
        let mut line = row().gap(GAP);
        for (zone, t) in pair {
            let id = id.with(("clock", zone.as_str()));
            let day = (6..18).contains(&t.hour());
            let bg = ui.tint(id.with("bg"), if ui.hot(id) { c.surface_container_highest } else { c.surface_container_high }, look.m.fast_ms());
            let dial = if day { face(t, c.primary_container, c.on_primary_container, c.on_primary_container) } else { face(t, c.surface, c.text, c.primary) };
            let words = col()
                .fill_w()
                .kid(text(city(zone), Type { weight: DEMI, ..SMALL }, c.text_quiet).fill_w())
                .kid(text(clock::format(t, hours(look)), Type { size: 16.0, weight: BOLD, tabular: true, ..BODY }, c.text))
                .kid(text(apart(now, t), Type { size: 11.0, ..BODY }, c.text_quiet).fill_w());
            line = line.kid(row().w(one).h(68.0).pad([12.0, 0.0, 8.0, 0.0]).gap(11.0).middle().round(20.0).bg(bg).id(id).click(Act::OpenPage("region")).kid(dial).kid(words));
        }
        rows = rows.kid(line);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_how_far_it_is() {
        let at = |t: &str| t.parse::<Zoned>().unwrap();
        let cairo = at("2026-12-27T13:33[Africa/Cairo]");
        let to = |zone: &str| there(&cairo, zone).map(|t| (clock::format(&t, "h:mm AP"), apart(&cairo, &t)));
        let want = |a: &str, b: &str| Some((a.to_string(), b.to_string()));
        assert_eq!(to("America/New_York"), want("6:33 AM", "−7 h"));
        assert_eq!(to("Asia/Kolkata"), want("5:03 PM", "+3:30 h"));
        assert_eq!(to("Pacific/Auckland"), want("12:33 AM", "+11 h · tomorrow"));
        assert_eq!(to("Europe/Athens"), want("1:33 PM", "same time"));
        assert_eq!(to("Nowhere/Land"), None);
        let early = at("2026-12-27T02:00[Africa/Cairo]");
        assert_eq!(apart(&early, &there(&early, "America/New_York").unwrap()), "−7 h · yesterday");
        assert_eq!(city("America/New_York"), "New York");
    }
}
