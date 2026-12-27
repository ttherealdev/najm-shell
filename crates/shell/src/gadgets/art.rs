use super::{Button, Item, Pad};
use crate::act::Act;
use crate::app::{Look, Shape};
use crate::clock;
use crate::theme::BODY;
use najm_core::devices::Kind;
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{El, Ui, col, draw, icon, image, row, stack, text};
use najm_ui::images::{Fit, Source};
use najm_ui::paint::{Affine, Color, Painter, Rect};
use najm_ui::text::{BOLD, DEMI, Type};
use std::f32::consts::TAU;

const INK: Color = Color([0.05, 0.05, 0.07, 1.0]);

pub fn icon_of(kind: Kind) -> &'static str {
    match kind {
        Kind::Phone => "smartphone",
        Kind::Drive => "usb",
        Kind::Gamepad => "sports_esports",
        Kind::Keyboard => "keyboard",
        Kind::Mouse => "mouse",
        Kind::Audio => "headphones",
        Kind::Camera => "photo_camera",
        Kind::Printer => "print",
        _ => "devices",
    }
}

pub fn picture(look: &Look, ui: &mut Ui<Act>, id: Id, i: &Item, pad: &Pad) -> El<Act> {
    let float = (ui.cycle(5200.0) * TAU).sin() * 4.0;
    match i.d.kind {
        Kind::Phone => phone(look, i.d.tablet).shift(0.0, float),
        Kind::Drive => stick(look, ui, id, i).shift(0.0, float),
        Kind::Gamepad => controller(look, i, pad),
        kind => {
            let c = &look.c;
            let turn = ui.cycle(40_000.0) * 360.0;
            let plate = ui.shape(id.with("plate"), Shape::Cookie9Sided, 190.0, c.primary, look.m.island()).turn(turn);
            stack().sized(190.0, 190.0).centered().kid(plate).kid(icon(icon_of(kind), 92.0, 1.0, c.on_primary)).shift(0.0, float)
        }
    }
}

// NOTE: The phone wears your wallpaper: its own can't be known without an app on it.
fn phone(look: &Look, tablet: bool) -> El<Act> {
    let (w, h) = if tablet { (282.0, 204.0) } else { (156.0, 318.0) };
    let screen = stack().sized(w - 14.0, h - 14.0).round(if tablet { 15.0 } else { 23.0 }).clip().bg(look.c.primary);
    let wall = look.s.walls.still().map(|p| image(Source::File(p), Fit::Cover).fill_w().fill_h());
    let white = |a: f32| Color([1.0, 1.0, 1.0, a]);
    let time = clock::format(&look.s.now, if look.s.settings.region.clock24 { "HH:mm" } else { "h:mm" });
    let words = col()
        .middle()
        .kid(text(time, Type { size: if tablet { 44.0 } else { 38.0 }, weight: BOLD, tabular: true, ..BODY }, white(1.0)))
        .kid(text(clock::format(&look.s.now, "ddd d MMM"), Type { size: 12.0, weight: DEMI, ..BODY }, white(0.9)));
    let shade = draw(|p, r| p.gradient_down(r, 0.0, Color([0.0, 0.0, 0.0, 0.38]), Color([0.0, 0.0, 0.0, 0.05]))).fill_w().fill_h();
    let hole = stack().sized(9.0, 9.0).round(4.5).bg(INK).float((0.5, 0.0), (0.0, 9.0));
    let bar = stack().sized(56.0, 4.0).round(2.0).bg(white(0.85)).float((0.5, 1.0), (0.0, -8.0));
    let inside = screen.kids(wall).kid(shade).kid(words.float((0.5, 0.0), (0.0, if tablet { 46.0 } else { 52.0 }))).kid(hole).kid(bar);
    let side = stack().sized(3.0, 44.0).round(1.5).bg(INK.mix(white(1.0), 0.25)).float((1.0, 0.0), (2.5, 92.0));
    stack().sized(w, h).round(if tablet { 22.0 } else { 30.0 }).bg(INK).edge(1.5, INK.mix(white(1.0), 0.28)).shadow(26.0, Color([0.0, 0.0, 0.0, 0.4])).centered().kid(inside).kid(side)
}

fn stick(look: &Look, ui: &mut Ui<Act>, id: Id, i: &Item) -> El<Act> {
    let c = &look.c;
    let drive = i.d.drive.clone().unwrap_or_default();
    let full = drive.used.map_or(0.0, |u| u as f32 / drive.bytes.max(1) as f32);
    let level = ui.glide(id.with("full"), full, Tween::new(700.0, Curve::OutCubic));
    let (metal, dark, tint, body) = (c.text.mix(c.surface, 0.28), c.surface, c.primary, c.surface_container_highest.mix(c.text, 0.08));
    let paint = move |p: &mut Painter, r: Rect| {
        let plug = Rect::new(r.x + 34.0, r.y, 60.0, 62.0);
        p.boxed(plug, [5.0; 4], metal, None);
        for x in [12.0, 34.0] {
            p.boxed(Rect::new(plug.x + x, plug.y + 15.0, 14.0, 12.0), [2.0; 4], dark, None);
        }
        let shell = Rect::new(r.x, r.y + 56.0, 128.0, 216.0);
        p.shadow(shell, [28.0; 4], 24.0, Color([0.0, 0.0, 0.0, 0.35]));
        p.boxed(shell, [22.0, 22.0, 34.0, 34.0], body, None);
        let well = Rect::new(shell.x + 14.0, shell.y + 62.0, 100.0, 136.0);
        p.boxed(well, [18.0, 18.0, 22.0, 22.0], dark.alpha(0.55), None);
        let tall = (well.h * level).max(if level > 0.0 { 10.0 } else { 0.0 });
        p.within(Affine::shift(0.0, 0.0), 1.0, Some((well, 20.0)), |p| p.boxed(Rect::new(well.x, well.bottom() - tall, well.w, tall), [0.0; 4], tint, None));
    };
    let name = if drive.label.is_empty() { "USB".into() } else { drive.label.clone() };
    let percent = if drive.used.is_some() { format!("{}%", (full * 100.0).ceil()) } else { crate::services::system::bytes(drive.bytes as f64) };
    stack()
        .sized(128.0, 272.0)
        .kid(draw(paint).fill_w().fill_h())
        .kid(row().w(108.0).along(najm_ui::el::Side::Center).kid(text(name, Type { weight: BOLD, ..BODY }, c.text)).float((0.5, 0.0), (0.0, 80.0)))
        .kid(text(percent, Type { size: 24.0, weight: BOLD, ..BODY }, if full > 0.5 { c.on_primary } else { c.text }).float((0.5, 0.0), (0.0, 170.0)))
}

fn controller(look: &Look, i: &Item, pad: &Pad) -> El<Act> {
    let c = look.c;
    let sony = i.d.id.starts_with("054c") || i.wireless;
    let light = i.d.light.map_or(c.primary, |l| {
        let most = l.iter().copied().max().unwrap_or(0).max(1) as f32;
        Color([l[0] as f32 / most, l[1] as f32 / most, l[2] as f32 / most, 1.0])
    });
    let pad = pad.clone();
    let body = c.surface_container_highest.mix(c.text, 0.10);
    let (deep, off, on) = (body.mix(c.surface, 0.55), body.mix(c.text, 0.22), c.primary);
    let paint = move |p: &mut Painter, r: Rect| {
        let at = |x: f32, y: f32| (r.x + x, r.y + y);
        let boxed = |p: &mut Painter, x: f32, y: f32, w: f32, h: f32, round: f32, ink: Color| p.boxed(Rect::new(r.x + x, r.y + y, w, h), [round; 4], ink, None);
        let ball = |p: &mut Painter, x: f32, y: f32, size: f32, ink: Color| boxed(p, x - size, y - size, size * 2.0, size * 2.0, size, ink);

        for (k, x) in [44.0, 200.0].into_iter().enumerate() {
            let pull = pad.triggers()[k];
            boxed(p, x, 4.0 + pull * 7.0, 56.0, 30.0, 12.0, deep);
            if pull > 0.02 {
                boxed(p, x, 4.0 + pull * 7.0, 56.0, 30.0, 12.0, on.alpha(pull));
            }
            let (button, y) = ([Button::L1, Button::R1][k], 26.0);
            boxed(p, x - 4.0, y, 64.0, 16.0, 8.0, if pad.is(button) { on } else { off });
        }
        for (x, turn) in [(50.0, 15.0), (250.0, -15.0)] {
            let (cx, cy) = at(x, 128.0);
            p.within(Affine::turn(cx, cy, turn, 1.0, 1.0), 1.0, None, |p| p.boxed(Rect::new(cx - 36.0, cy - 76.0, 72.0, 152.0), [36.0; 4], body, None));
        }
        boxed(p, 22.0, 34.0, 256.0, 112.0, 46.0, body);

        p.shadow(Rect::new(r.x + 106.0, r.y + 36.0, 88.0, 5.0), [2.5; 4], 16.0, light.alpha(0.9));
        boxed(p, 106.0, 36.0, 88.0, 5.0, 2.5, light);
        boxed(p, 104.0, 46.0, 92.0, 46.0, 9.0, deep);
        boxed(p, 88.0, 50.0, 7.0, 17.0, 3.5, if pad.is(Button::Select) { on } else { off });
        boxed(p, 205.0, 50.0, 7.0, 17.0, 3.5, if pad.is(Button::Start) { on } else { off });
        ball(p, 150.0, 108.0, 8.0, if pad.is(Button::Home) { on } else { off });

        let (dx, dy) = pad.cross();
        for (x, y, pressed) in [(0.0, -1.0, dy < -0.5), (0.0, 1.0, dy > 0.5), (-1.0, 0.0, dx < -0.5), (1.0, 0.0, dx > 0.5)] {
            boxed(p, 60.0 + x * 15.0 - 7.5, 82.0 + y * 15.0 - 7.5, 15.0, 15.0, 4.5, if pressed { on } else { deep });
        }
        for (b, x, y) in [(Button::North, 0.0, -1.0), (Button::South, 0.0, 1.0), (Button::West, -1.0, 0.0), (Button::East, 1.0, 0.0)] {
            let pressed = pad.is(b);
            let (x, y) = (240.0 + x * 19.0, 82.0 + y * 19.0);
            ball(p, x, y, 10.5, if pressed { on } else { deep });
            let ink = if pressed { deep } else { c.text.alpha(0.75) };
            let s = 4.2;
            let line = |p: &mut Painter, all: &[(f32, f32)]| p.stroke(&all.iter().map(|(a, b)| at(x + a, y + b)).collect::<Vec<_>>(), 1.6, ink);
            if !sony {
                ball(p, x, y, 3.0, ink);
                continue;
            }
            match b {
                Button::South => {
                    line(p, &[(-s, -s), (s, s)]);
                    line(p, &[(-s, s), (s, -s)]);
                }
                Button::North => line(p, &[(0.0, -s - 0.6), (s + 0.8, s - 0.8), (-s - 0.8, s - 0.8), (0.0, -s - 0.6)]),
                Button::West => line(p, &[(-s, -s), (s, -s), (s, s), (-s, s), (-s, -s)]),
                _ => line(p, &(0..=20).map(|i| (i as f32 / 20.0 * TAU).sin_cos()).map(|(a, b)| (a * (s + 0.7), b * (s + 0.7))).collect::<Vec<_>>()),
            }
        }
        for (k, x) in [105.0, 195.0].into_iter().enumerate() {
            let (sx, sy) = pad.sticks()[k];
            let pressed = pad.is([Button::L3, Button::R3][k]);
            ball(p, x, 126.0, 23.0, deep);
            let moved = sx.hypot(sy).min(1.0);
            let ink = if pressed { on } else { off.mix(on, if moved > 0.12 { 0.25 + 0.5 * moved } else { 0.0 }) };
            ball(p, x + sx * 8.0, 126.0 + sy * 8.0, 15.5, ink);
            ball(p, x + sx * 8.0, 126.0 + sy * 8.0, 10.0, ink.mix(deep, 0.35));
        }
    };
    stack().sized(300.0, 212.0).kid(draw(paint).fill_w().fill_h())
}
