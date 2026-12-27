use crate::act::Act;
use crate::app::{Look, Shape};
use crate::services::hypr;
use najm_ui::anim::Id;
use najm_ui::el::{El, Ui, stack};

const SLOT: f32 = 28.0;
const PAD: f32 = 2.0;
/// The tail of the indicator takes this much longer than its head
const TRAIL: f32 = 1.5;

const FOCUS: [Shape; 16] = [
    Shape::Slanted,
    Shape::Oval,
    Shape::Pill,
    Shape::Triangle,
    Shape::Diamond,
    Shape::Pentagon,
    Shape::Gem,
    Shape::VerySunny,
    Shape::Sunny,
    Shape::Cookie4Sided,
    Shape::Cookie6Sided,
    Shape::Cookie9Sided,
    Shape::Cookie12Sided,
    Shape::Clover4Leaf,
    Shape::SoftBurst,
    Shape::Ghostish,
];
pub fn another_shape(now: Shape, dice: usize) -> Shape {
    let others: Vec<Shape> = FOCUS.into_iter().filter(|s| *s != now).collect();
    others[dice % others.len()]
}

pub fn track(look: &Look, ui: &mut Ui<Act>, output: Option<&hypr::Output>) -> El<Act> {
    let (b, c, m, desk) = (&look.s.settings.bar, look.c, look.m, &look.s.desk);
    let focused = output.map_or(desk.focused(), |o| o.workspace).max(1);
    let used = |id: i32| desk.used.contains(&id);
    let count = b.workspaces.max(focused).max(desk.used.iter().copied().filter(|i| *i <= 10).max().unwrap_or(0));
    let id = Id::new(("workspaces", output.map(|o| &o.name)));

    let h = SLOT + PAD * 2.0;
    let mut track = stack().sized(count as f32 * SLOT + PAD * 2.0, h).round(h / 2.0).bg(c.surface_container).soft(id, m.emphasized());
    if b.ws_scroll {
        track = track.id(id).scroll(move |steps| Act::Workspace((focused + if steps < 0.0 { 1 } else { -1 }).clamp(1, count)));
    }

    // Used ones sit on a plate, neighbours on one together
    for n in 1..=count {
        let (left, right) = (n > 1 && used(n) && used(n - 1), n < count && used(n) && used(n + 1));
        let key = id.with(("plate", n));
        let seen = ui.glide(key.with("on"), if used(n) { 1.0 } else { 0.0 }, m.fast());
        let mut side = |joined, name| ui.glide(key.with(name), if joined { 0.0 } else { SLOT / 2.0 }, m.fast());
        let (l, r) = (side(left, "left"), side(right, "right"));
        let half = |j: bool| if j { SLOT / 2.0 } else { 0.0 };
        let x = PAD + (n - 1) as f32 * SLOT - half(left);
        let plate = stack().sized(SLOT + half(left) + half(right), SLOT).radii([l, r, r, l]).bg(c.surface_container_highest);
        track = track.kid(plate.opacity(seen).float((0.0, 0.0), (x, PAD)));
    }

    // The indicator: its head goes ahead, its tail comes after, and it gets thinner while it is long
    let at = PAD + (focused - 1) as f32 * SLOT;
    let (head, tail) = (m.spatial(1.0), m.spatial(TRAIL));
    let forward = ui.now_at(id.with("start")).is_none_or(|start| at > start);
    let start = ui.glide(id.with("start"), at, if forward { tail } else { head });
    let end = ui.glide(id.with("end"), at + SLOT, if forward { head } else { tail });
    let w = (end - start).max(1.0);
    let thin = if b.ws_jelly { SLOT / (w / SLOT).max(1.0).powf(0.35) } else { SLOT };
    track = track.kid(stack().sized(w, thin).round(thin / 2.0).bg(c.primary).float((0.0, 0.0), (start, PAD + (SLOT - thin) / 2.0)));

    for n in 1..=count {
        let key = id.with(("cell", n));
        let (active, alert) = (n == focused, desk.urgent.contains(&n) && n != focused);
        let (shape, scale, color) = if alert {
            (Shape::SoftBoom, 0.7, c.tertiary)
        } else if active {
            (look.s.focus_shape, 2.0 / 3.0, c.on_primary)
        } else if used(n) {
            (Shape::Square, 0.4, c.text)
        } else {
            (Shape::Circle, 0.26, c.outline)
        };
        let scale = ui.glide(key.with("scale"), scale, m.island());
        let color = ui.tint(key.with("color"), color, m.medium_ms());
        let hover = ui.glide(key.with("hover"), if ui.hot(key) && !active { 0.08 } else { 0.0 }, m.fast());
        let spin = if alert { ui.cycle(2400.0) * 360.0 } else { 0.0 };
        let mark = ui.shape(key.with("shape"), shape, (SLOT - 6.0) * scale, color, m.spatial(1.0)).turn(spin);
        let cell = stack().sized(SLOT, SLOT).centered().round(SLOT / 2.0).bg(c.text.alpha(hover)).id(key).click(Act::Workspace(n));
        track = track.kid(cell.kid(mark).float((0.0, 0.0), (PAD + (n - 1) as f32 * SLOT, PAD)));
    }
    track
}
