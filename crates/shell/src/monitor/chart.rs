use super::{BANDS, Monitor, Moment, Topic};
use crate::act::Act;
use crate::app::Look;
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{El, Ui, draw, stack};
use najm_ui::paint::{Color, Painter, Rect};

const FEWEST: f64 = 24.0;

pub fn band_ink(look: &Look, i: usize) -> Color {
    let c = &look.c;
    let base = if i.is_multiple_of(2) { c.primary } else { c.tertiary };
    base.mix(c.surface_container, [0.0, 0.08, 0.42, 0.45][i.min(3)])
}
pub fn rest_ink(look: &Look) -> Color {
    look.c.surface_container_highest.mix(look.c.text, 0.08)
}

pub fn system_ink(look: &Look) -> Color {
    look.c.surface_container_highest.mix(look.c.surface_container, 0.35)
}
pub fn seconds(m: &Monitor) -> f64 {
    m.past.front().zip(m.past.back()).map_or(0.0, |(a, b)| b.at - a.at)
}

fn round_up(v: f32, steps: &[f32]) -> f32 {
    steps.iter().copied().find(|s| *s >= v).unwrap_or_else(|| steps.last().copied().unwrap_or(v))
}
// NOTE: The top of the chart. A share goes up to one of a few steps, so a quiet computer isn't a flat
// line, and a speed up to the next power of two.
pub fn top(m: &Monitor) -> f32 {
    let highest = m.past.iter().map(|p| p.total(m.topic)).fold(0.0, f32::max);
    match m.topic {
        Topic::Memory => m.now.as_ref().map_or(1.0, |s| s.mem.total as f32),
        Topic::Cpu | Topic::Graphics => round_up(highest * 1.1, &[10.0, 25.0, 50.0, 100.0]),
        Topic::Network | Topic::Disk => (highest * 1.1).max(131_072.0).log2().ceil().exp2(),
    }
}

struct Sheet {
    values: Vec<f32>,
    ink: Color,
}
fn sheets(m: &Monitor, look: &Look) -> Vec<Sheet> {
    let whole: Vec<f32> = m.past.iter().map(|p| p.total(m.topic)).collect();
    let scale = |p: &Moment, i: usize| {
        let known: f64 = m.bands.iter().flatten().map(|k| p.of(k).of(m.topic)).sum();
        if known as f32 > whole[i] { whole[i] / known.max(1e-6) as f32 } else { 1.0 }
    };
    let scales: Vec<f32> = m.past.iter().enumerate().map(|(i, p)| scale(p, i)).collect();
    let mut under = vec![0.0; whole.len()];
    let mut out = vec![];
    for (b, key) in m.bands.iter().enumerate().take(BANDS) {
        let Some(key) = key else { continue };
        for ((u, p), k) in under.iter_mut().zip(&m.past).zip(&scales) {
            *u += p.of(key).of(m.topic) as f32 * k;
        }
        out.push(Sheet { values: under.clone(), ink: band_ink(look, b) });
    }
    if m.topic == Topic::Memory {
        let apps = m.past.iter().zip(&whole).zip(&under).map(|((p, w), u)| (p.all_apps() as f32).clamp(*u, *w)).collect();
        out.push(Sheet { values: apps, ink: rest_ink(look) });
        out.push(Sheet { values: whole, ink: system_ink(look) });
    } else {
        out.push(Sheet { values: whole, ink: rest_ink(look) });
    }
    out.reverse();
    out
}

// NOTE: Gives the chart, and how many moments back the pointer is on it.
pub fn chart(look: &Look, ui: &mut Ui<Act>, id: Id, m: &Monitor) -> (El<Act>, Option<usize>) {
    let (c, n) = (&look.c, m.past.len());
    let span = ui.glide(id.with("span"), seconds(m).clamp(FEWEST, super::KEEP) as f32, Tween::new(300.0, Curve::OutCubic));
    let late = ui.glide_in(id.with(("tick", m.ticks)), if n > 1 { (m.past[n - 1].at - m.past[n - 2].at) as f32 } else { 0.0 }, 0.0, Tween::new(300.0, Curve::OutCubic));
    let top = ui.glide(id.with(("top", m.topic)), top(m), Tween::new(400.0, Curve::OutCubic)).max(1e-6);

    let back = if ui.hot(id) { ui.pointer_in(id).zip(ui.place(id)) } else { None };
    let back = back.map(|((x, _), r)| {
        let at = m.past.back().map_or(0.0, |p| p.at) - ((r.w - x) / r.w * span) as f64;
        let near = m.past.iter().enumerate().min_by(|a, b| (a.1.at - at).abs().total_cmp(&(b.1.at - at).abs()));
        near.map_or(0, |i| n - 1 - i.0)
    });

    let (sheets, lines): (Vec<Sheet>, Vec<(Vec<f32>, Color)>) = match m.topic {
        Topic::Network => (vec![], vec![(m.past.iter().map(|p| p.down).collect(), c.primary), (m.past.iter().map(|p| p.up).collect(), c.tertiary)]),
        _ => (sheets(m, look), vec![]),
    };
    let (grid, paper, ink) = (c.outline_quiet.alpha(0.35), c.surface_container, c.text);
    let whole: Vec<f32> = m.past.iter().map(|p| p.total(m.topic)).collect();
    let ages = ages(m);
    let paint = move |p: &mut Painter, r: Rect| {
        let at = |i: usize, v: f32| (r.right() - (ages[i] - late) * r.w / span, r.bottom() - (v / top).clamp(0.0, 1.0) * (r.h - 4.0));
        let line = |v: &[f32]| v.iter().enumerate().map(|(i, v)| at(i, *v)).collect::<Vec<_>>();
        for i in 0..4 {
            p.boxed(Rect::new(r.x, r.y + 3.0 + ((r.h - 4.0) * i as f32 / 4.0).round(), r.w, 1.0), [0.0; 4], grid, None);
        }
        if n > 1 {
            for s in &sheets {
                let l = line(&s.values);
                p.under(&l, r.bottom(), |_| s.ink);
                p.stroke(&l, 1.0, paper);
            }
            for (i, (v, color)) in lines.iter().enumerate() {
                let l = line(v);
                let deep = if i == 0 { 0.4 } else { 0.18 };
                p.under(&l, r.bottom(), |y| color.alpha(deep * (1.0 - (y - r.y) / r.h)));
                p.stroke(&l, 2.5, *color);
            }
        }
        if let Some(b) = back {
            let (x, y) = at(n - 1 - b, whole[n - 1 - b]);
            p.boxed(Rect::new(x - 1.0, r.y, 2.0, r.h), [1.0; 4], ink.alpha(0.55), None);
            p.boxed(Rect::new(x - 6.0, y - 6.0, 12.0, 12.0), [6.0; 4], ink, Some((3.0, paper)));
        }
    };
    (stack().fill_w().fill_h().id(id).round(12.0).clip().kid(draw(paint).fill_w().fill_h()), back)
}

fn ages(m: &Monitor) -> Vec<f32> {
    let last = m.past.back().map_or(0.0, |p| p.at);
    m.past.iter().map(|p| (last - p.at) as f32).collect()
}

pub fn spark(m: &Monitor, t: Topic, ink: Color) -> El<Act> {
    let values: Vec<f32> = m.past.iter().map(|p| p.total(t)).collect();
    let (ages, span) = (ages(m), seconds(m).max(FEWEST) as f32);
    let top = match t {
        Topic::Cpu | Topic::Graphics => values.iter().fold(10.0, |a: f32, v| a.max(*v)) * 1.1,
        _ => values.iter().fold(262_144.0, |a: f32, v| a.max(*v)),
    };
    let paint = move |p: &mut Painter, r: Rect| {
        if values.len() < 2 {
            return;
        }
        let line: Vec<_> = values.iter().enumerate().map(|(i, v)| (r.right() - ages[i] * r.w / span, r.bottom() - 2.0 - (v / top).min(1.0) * (r.h - 4.0))).collect();
        p.under(&line, r.bottom(), |y| ink.alpha(0.28 * (1.0 - (y - r.y) / r.h)));
        p.stroke(&line, 2.0, ink.alpha(0.7));
    };
    draw(paint).fill_w().fill_h()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_top_fits() {
        let mut m = Monitor::default();
        assert_eq!(top(&m), 10.0);
        m.past.push_back(Moment { cpu: 30.0, down: 3e6, ..Moment::default() });
        assert_eq!(top(&m), 50.0);
        m.topic = Topic::Network;
        assert_eq!(top(&m), 4_194_304.0);
    }
}
