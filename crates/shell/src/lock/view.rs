//! What the lock screen looks like: `modules/lock/LockSurface.qml`

use super::{Do, Lock, Phase};
use crate::act::Act;
use crate::app::{Look, Shape};
use crate::clock;
use crate::theme::{BODY, SMALL};
use crate::widgets::IconButton;
use najm_ui::anim::{Curve, EMPHASIZED, Id, Tween};
use najm_ui::el::{El, Ui, col, icon, image, row, space, stack, text};
use najm_ui::images::{Fit, Source};
use najm_ui::paint::Color;
use najm_ui::text::{BLACK, DEMI, MEDIUM, Type};

fn act(d: Do) -> Act {
    Act::Lock(d)
}

pub fn view(look: &Look, ui: &mut Ui<Act>, l: &Lock) -> El<Act> {
    let (s, c, m) = (&look.s.settings.lock, &look.c, &look.m);
    let id = Id::new("lock").with(l.turn);
    let t = ui.glide_in(id.with("in"), 0.0, 1.0, Tween::new(500.0 * m.pace + 150.0, EMPHASIZED));
    let out = ui.glide(id.with("out"), if l.phase == Phase::Right { 1.0 } else { 0.0 }, Tween::new(480.0, Curve::InCubic));

    let mut all = stack().fill_w().fill_h().bg(Color([0.0, 0.0, 0.0, 1.0]));
    if let Some(p) = look.s.walls.still() {
        let source = if s.blur { Source::Blurred(p) } else { Source::File(p) };
        let there = ui.ready(&source, None, Fit::Cover);
        let seen = ui.glide(id.with("sky"), if there { 1.0 } else { 0.0 }, Tween::new(500.0 * m.pace, Curve::Linear));
        let grown = if s.blur { 1.06 + 0.04 * out } else { 1.0 };
        all = all.kid(image(source, Fit::Cover).fill_w().fill_h().scale(grown).opacity(seen));
    }
    all = all.kid(stack().fill_w().fill_h().bg(Color([0.0, 0.0, 0.0, s.dim.clamp(0.0, 1.0)])));

    if s.shapes {
        let spin = ui.cycle(60_000.0) * 360.0;
        let around = [
            (0.1, 0.2, 520.0, Shape::SoftBurst, 1.0),
            (0.92, 0.78, 640.0, Shape::Cookie12Sided, -0.7),
            (0.86, 0.1, 260.0, Shape::Sunny, 1.5),
            (0.06, 0.9, 300.0, Shape::Clover8Leaf, -1.2),
        ];
        for (i, (x, y, size, shape, speed)) in around.into_iter().enumerate() {
            let ink = if i % 2 == 1 { c.tertiary } else { c.primary };
            let e = ui.shape(id.with(("shape", i)), shape, size, ink, Tween::new(0.0, Curve::Linear)).turn(spin * speed).opacity(0.09 * t);
            all = all.kid(e.float((0.0, 0.0), (ui.size.0 * x - size / 2.0, ui.size.1 * y - size / 2.0)));
        }
    }

    let front = stack().fill_w().fill_h().opacity(t * (1.0 - out)).scale((0.96 + 0.04 * t) * (1.0 + 0.06 * out));
    let front = front.kid(clock(look, ui, id)).kid(person(look, ui, id, l)).kids(music(look, ui, id)).kids(power(look, ui, id, l)).kid(state(look));
    all.kid(front)
}

fn clock(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let (s, c, now) = (&look.s.settings.lock, &look.c, &look.s.now);
    let big = Type { size: 168.0, weight: BLACK, tabular: true, ..BODY };
    let hours = clock::format(now, if s.clock24 { "HH" } else { "h" });
    let minutes = clock::format(now, if s.seconds { "mm:ss" } else { "mm" });
    // They turn on with every second, the short way
    let second = now.timestamp().as_second() % 86_400;
    let turn = ui.glide(id.with("second"), second as f32 * 6.0, Tween::new(600.0, Curve::OutBack(1.7)));
    let still = Tween::new(0.0, Curve::Linear);
    let dots = col().gap(26.0).kid(ui.shape(id.with("dot"), Shape::Cookie6Sided, 26.0, c.secondary, still).turn(turn % 360.0));
    let dots = dots.kid(ui.shape(id.with("dot2"), Shape::Cookie4Sided, 26.0, c.tertiary, still).turn(-turn % 360.0));
    let clock = row().gap(22.0).middle().kid(text(hours, big, c.primary)).kid(dots).kid(text(minutes, big, c.text));
    let mut all = col().middle().gap(-10.0).kid(clock);
    if s.show_date {
        all = all.kid(text(clock::format(now, "dddd, d MMMM"), Type { size: 26.0, weight: MEDIUM, ..BODY }, c.text.fade(0.85)));
    }
    // Its bottom is 120 above the middle; the date hangs under it
    let h = ui.place(id.with("clock")).map_or(204.0, |r| r.h);
    let date = if s.show_date { 22.0 } else { 0.0 };
    all.id(id.with("clock")).float((0.5, 0.5), (0.0, -120.0 - h / 2.0 + date))
}

fn person(look: &Look, ui: &mut Ui<Act>, id: Id, l: &Lock) -> El<Act> {
    let (s, c, m) = (&look.s.settings.lock, &look.c, &look.m);
    let typed = l.typed();
    let shape = match l.phase {
        Phase::Checking => Shape::Gem,
        Phase::Wrong => Shape::Square,
        Phase::Right => Shape::Circle,
        Phase::Idle if typed => Shape::SoftBurst,
        Phase::Idle => Shape::Cookie12Sided,
    };
    let (tone, ink) = match l.phase {
        Phase::Wrong => (c.error_container, c.on_error_container),
        Phase::Right => (c.primary, c.on_primary),
        _ => (c.primary_container, c.on_primary_container),
    };
    let tone = ui.tint(id.with("tone"), tone, m.medium_ms());
    let size = ui.glide(id.with("size"), if l.phase == Phase::Right { 1.35 } else if typed { 1.04 } else { 1.0 }, m.island());
    let letters = l.password.chars().count();
    let turn = ui.glide(id.with("turn"), letters as f32 * 9.0, m.island());
    let busy = if l.phase == Phase::Checking { ui.cycle(900.0) * 360.0 } else { 0.0 };
    let plate = ui.shape(id.with("face"), shape, 104.0, tone, m.island()).turn(turn + busy).scale(size);
    let user = &look.s.user;
    let initial = if l.phase == Phase::Wrong { "!".into() } else { user.chars().next().unwrap_or('?').to_uppercase().collect::<String>() };
    let face = stack().sized(112.0, 112.0).centered().kid(plate).kid(text(initial, Type { size: 44.0, weight: BLACK, ..BODY }, ink));

    let mut all = col().middle().gap(14.0).kid(face).kid(text(user, Type { size: 16.0, weight: DEMI, ..BODY }, c.text));
    if !s.greeting.is_empty() {
        all = all.kid(text(&s.greeting, BODY, c.text_quiet));
    }
    all = all.kid(field(look, ui, id, l, letters));
    let (say, ink) = if !l.message.is_empty() {
        (l.message.as_str(), c.error)
    } else {
        (if l.preview { "Preview · Esc to close" } else { "" }, c.text_quiet)
    };
    all = all.kid(row().h(22.0).middle().kid(text(say, Type { weight: MEDIUM, ..SMALL }, ink)));
    let h = ui.place(id.with("person")).map_or(270.0, |r| r.h);
    all.id(id.with("person")).float((0.5, 0.5), (0.0, 10.0 + h / 2.0))
}

/// Left and right, less every time: how far after `ms`
fn shake(ms: f32) -> f32 {
    let steps = [(0.0, 0.0), (60.0, -16.0), (140.0, 14.0), (220.0, -9.0), (300.0, 5.0), (390.0, 0.0)];
    let between = steps.windows(2).find(|w| ms >= w[0].0 && ms < w[1].0);
    between.map_or(0.0, |w| w[0].1 + (w[1].1 - w[0].1) * (ms - w[0].0) / (w[1].0 - w[0].0))
}

/// Every letter is a shape. Which one says nothing about the letter.
fn field(look: &Look, ui: &mut Ui<Act>, id: Id, l: &Lock, letters: usize) -> El<Act> {
    const SHAPES: [Shape; 9] = [
        Shape::Cookie4Sided,
        Shape::Sunny,
        Shape::Gem,
        Shape::Clover4Leaf,
        Shape::Pentagon,
        Shape::SoftBurst,
        Shape::Cookie6Sided,
        Shape::Triangle,
        Shape::Diamond,
    ];
    let (c, m, typed) = (&look.c, &look.m, letters > 0);
    let moved = if l.shakes > 0 { shake(ui.glide_in(id.with(("shake", l.shakes)), 0.0, 390.0, Tween::new(390.0, Curve::Linear))) } else { 0.0 };
    let edge = ui.tint(id.with("edge"), if l.phase == Phase::Wrong { c.error } else { c.primary.fade(0.7) }, m.fast_ms());
    let mut pill = stack().sized(400.0, 64.0).round(32.0).bg(c.surface_container_high.fade(0.9)).edge(2.0, edge).shift(moved, 0.0);

    if typed {
        const ROOM: f32 = 314.0;
        const STEP: f32 = 28.0;
        // when there are too many, the last ones show
        let over = (letters as f32 * STEP - 6.0 - ROOM).max(0.0);
        let mut dots = stack().sized(ROOM, 30.0).clip();
        for i in (over / STEP) as usize..letters {
            let ink = [c.primary, c.tertiary, c.secondary][i % 3];
            let pop = ui.glide_in(id.with(("dot", i)), 0.0, 1.0, Tween::new(550.0 * m.pace, Curve::OutBack(2.4)));
            let e = ui.shape(id.with(("letter", i)), SHAPES[(i * 7 + 3) % SHAPES.len()], 22.0, ink, Tween::new(0.0, Curve::Linear));
            dots = dots.kid(e.turn(i as f32 * 37.0).scale(pop).float((0.0, 0.5), (i as f32 * STEP - over, 0.0)));
        }
        pill = pill.kid(dots.float((0.0, 0.5), (22.0, 0.0)));
    } else {
        let hint = if l.phase == Phase::Checking { "Checking…" } else { "Type your password" };
        pill = pill.centered().kid(text(hint, Type { size: 16.0, ..BODY }, c.text_quiet));
    }

    let go = id.with("go");
    let (hot, held) = (ui.hot(go), ui.held(go));
    let tone = ui.tint(go.with("tone"), if typed { c.primary } else { c.surface_container_highest }, m.fast_ms());
    let press = ui.glide(go.with("press"), if held { 0.85 } else { 1.0 }, m.fast());
    let plate = ui.shape(go.with("shape"), if hot { Shape::Cookie9Sided } else { Shape::Circle }, 48.0, tone, m.island()).scale(press);
    let sign = icon(if l.phase == Phase::Checking { "hourglass_top" } else { "arrow_forward" }, 24.0, 0.0, if typed { c.on_primary } else { c.text_quiet });
    pill.kid(stack().sized(48.0, 48.0).centered().id(go).click(act(Do::Submit)).kid(plate).kid(sign).float((1.0, 0.5), (-8.0, 0.0)))
}

fn music(look: &Look, ui: &mut Ui<Act>, id: Id) -> Option<El<Act>> {
    use crate::services::media::Do as Play;
    let c = &look.c;
    let p = look.s.music.player().filter(|p| look.s.settings.lock.show_media && !p.title.is_empty())?;
    let mut art = stack().sized(56.0, 56.0).round(28.0).bg(c.primary_container);
    if let Some(a) = &look.s.music.art {
        art = art.kid(image(Source::File(a.clone()), Fit::Cover).sized(56.0, 56.0).round(28.0));
    }
    let title = text(&p.title, Type { weight: DEMI, ..BODY }, c.text).max_w(250.0);
    let words = col().kid(title).kid(text(&p.artist, SMALL, c.text_quiet).max_w(250.0));
    let mut button = |name, tonal, what| IconButton { tonal, ..IconButton::new(id.with(("music", name)), name) }.build(look, ui).click(Act::Play(what));
    let buttons = [button("skip_previous", false, Play::Previous), button(if p.playing { "pause" } else { "play_arrow" }, true, Play::Toggle), button("skip_next", false, Play::Next)];
    let line = row().h(76.0).max_w(440.0).pad([10.0, 0.0, 14.0, 0.0]).gap(12.0).middle().round(38.0).bg(c.surface_container_high.fade(0.85));
    Some(line.kid(art).kid(words).kids(buttons).float((0.0, 1.0), (36.0, -36.0)))
}

fn power(look: &Look, ui: &mut Ui<Act>, id: Id, l: &Lock) -> Option<El<Act>> {
    let (c, m) = (&look.c, &look.m);
    let all = [
        ("sleep", "bedtime", "Sleep", Shape::Cookie6Sided),
        ("reboot", "restart_alt", "Restart", Shape::Cookie9Sided),
        ("off", "power_settings_new", "Shut down", Shape::SoftBurst),
    ];
    let mut line = row().gap(10.0);
    for (key, sign, name, shape) in all {
        let id = id.with(("power", key));
        let (hot, armed) = (ui.hot(id), l.armed == Some(key));
        let (tone, ink) = if armed {
            (c.error_container, c.on_error_container)
        } else if hot {
            (c.secondary_container, c.on_secondary_container)
        } else {
            (c.surface_container_high.fade(0.85), c.text)
        };
        let tone = ui.tint(id.with("tone"), tone, m.fast_ms());
        let turn = ui.glide(id.with("turn"), if hot { 30.0 } else { 0.0 }, m.island());
        let plate = ui.shape(id.with("shape"), if hot || armed { shape } else { Shape::Circle }, 52.0, tone, m.island()).turn(turn);
        let face = stack().sized(52.0, 52.0).centered().kid(plate).kid(icon(sign, 22.0, 0.0, ink));
        let name = text(if armed { "Again" } else { name }, SMALL, if armed { c.error } else { c.text_quiet });
        line = line.kid(col().sized(64.0, 76.0).middle().id(id).click(act(Do::Power(key))).kid(face).kid(space(1.0, 8.0)).kid(name));
    }
    look.s.settings.lock.show_power.then(|| line.float((1.0, 1.0), (-36.0, -36.0)))
}

/// The battery, and why it doesn't sleep
fn state(look: &Look) -> El<Act> {
    let c = &look.c;
    let part = |sign, fill, ink, words: String| row().gap(6.0).middle().kid(icon(sign, 18.0, fill, ink)).kid(text(words, BODY, c.text_quiet));
    let battery = look.s.links.battery.filter(|_| look.s.settings.lock.show_battery);
    let line = row().gap(18.0).kids(battery.map(|b| part(b.icon(), 0.0, c.text_quiet, format!("{}%", b.percent))));
    let awake = look.s.settings.idle.caffeine.then(|| part("coffee", 1.0, c.tertiary, "Caffeine on".into()));
    line.kids(awake).float((0.5, 1.0), (0.0, -44.0))
}

/// "Going to sleep in 12 s"
pub fn toast(look: &Look, ui: &mut Ui<Act>, left: u32) -> El<Act> {
    let c = &look.c;
    let words = format!("Going to sleep in {left} s  ·  move the mouse to stay");
    let stay = IconButton { tonal: true, ..IconButton::new(Id::new("stay awake"), "coffee") }.build(look, ui).click(Act::ToggleCaffeine);
    let line = row().h(56.0).pad_xy(20.0, 0.0).gap(12.0).middle().round(28.0).bg(c.surface_container_high);
    let line = line.kid(icon("bedtime", 22.0, 1.0, c.primary)).kid(text(words, Type { weight: DEMI, tabular: true, ..BODY }, c.text)).kid(stay);
    stack().fill_w().fill_h().kid(line.float((0.5, 0.0), (0.0, look.m.reserve() + 16.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shaking_ends_where_it_began() {
        assert_eq!([shake(0.0), shake(60.0), shake(100.0), shake(390.0), shake(1000.0)], [0.0, -16.0, -1.0, 0.0, 0.0]);
    }
}
