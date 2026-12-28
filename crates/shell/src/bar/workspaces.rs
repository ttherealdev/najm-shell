use crate::act::Act;
use crate::app::{Look, Shape};
use crate::services::hypr;
use najm_ui::anim::Id;
use super::Island;
use crate::theme::BODY;
use najm_ui::el::{El, Ui, stack, text};
use najm_ui::text::{BOLD, Type};

const SLOT: f32 = 28.0;
const PAD: f32 = 2.0;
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

// NOTE: They come in tens, as Super + 1 to 0 reach them. Only the ten you are in shows its empty ones; of
// the others only those with windows are there, and as many as there is room for.
fn cells(least: i32, focused: i32, used: &[i32], room: usize) -> Vec<i32> {
    let first = (focused - 1) / 10 * 10;
    let mine = |i: &&i32| (first + 1..=first + 10).contains(*i);
    let last = used.iter().filter(mine).copied().max().unwrap_or(0).max(focused).max(first + least.clamp(1, 10));
    let mut all: Vec<i32> = (first + 1..=last).collect();
    all.extend(used.iter().filter(|i| !mine(i)));
    let worth = |i: i32| (i == focused, used.contains(&i), i > first && i <= first + 10, -(i - focused).abs());
    while all.len() > room.max(1) {
        let Some(at) = (0..all.len()).min_by_key(|a| worth(all[*a])) else { break };
        all.remove(at);
    }
    all.sort_unstable();
    all
}

pub fn track(look: &Look, ui: &mut Ui<Act>, output: Option<&hypr::Output>) -> El<Act> {
    let (b, c, m, desk) = (&look.s.settings.bar, look.c, look.m, &look.s.desk);
    let focused = output.map_or(desk.focused(), |o| o.workspace).max(1);
    let used = |id: i32| desk.used.contains(&id);
    let id = Id::new(("workspaces", output.map(|o| &o.name)));

    // NOTE: Never into the clock: its island says how far this one may go.
    let room = ui.place(Island::Center.id()).map_or(12, |r| ((r.x - 120.0) / SLOT).clamp(5.0, 16.0) as usize);
    let all = cells(b.workspaces, focused, &desk.used, room);
    let count = all.len();

    let h = SLOT + PAD * 2.0;
    let mut track = stack().sized(count as f32 * SLOT + PAD * 2.0, h).round(h / 2.0).bg(c.surface_container).soft(id, m.emphasized());
    if b.ws_scroll {
        track = track.id(id).scroll(move |steps| Act::Workspace((focused + if steps < 0.0 { 1 } else { -1 }).max(1)));
    }

    for (i, n) in all.iter().copied().enumerate() {
        let beside = |j: Option<usize>, id: i32| j.and_then(|j| all.get(j)) == Some(&id) && used(n) && used(id);
        let (left, right) = (beside(i.checked_sub(1), n - 1), beside(Some(i + 1), n + 1));
        let key = id.with(("plate", n));
        let seen = ui.glide(key.with("on"), if used(n) { 1.0 } else { 0.0 }, m.fast());
        let mut side = |joined, name| ui.glide(key.with(name), if joined { 0.0 } else { SLOT / 2.0 }, m.fast());
        let (l, r) = (side(left, "left"), side(right, "right"));
        let half = |j: bool| if j { SLOT / 2.0 } else { 0.0 };
        let x = PAD + i as f32 * SLOT - half(left);
        let plate = stack().sized(SLOT + half(left) + half(right), SLOT).radii([l, r, r, l]).bg(c.surface_container_highest);
        track = track.kid(plate.opacity(seen).float((0.0, 0.0), (x, PAD)));
    }

    let at = PAD + all.iter().position(|n| *n == focused).unwrap_or(0) as f32 * SLOT;
    let (head, tail) = (m.spatial(1.0), m.spatial(TRAIL));
    let forward = ui.now_at(id.with("start")).is_none_or(|start| at > start);
    let start = ui.glide(id.with("start"), at, if forward { tail } else { head });
    let end = ui.glide(id.with("end"), at + SLOT, if forward { head } else { tail });
    let w = (end - start).max(1.0);
    let thin = if b.ws_jelly { SLOT / (w / SLOT).max(1.0).powf(0.35) } else { SLOT };
    track = track.kid(stack().sized(w, thin).round(thin / 2.0).bg(c.primary).float((0.0, 0.0), (start, PAD + (SLOT - thin) / 2.0)));

    for (i, n) in all.iter().copied().enumerate() {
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
        // NOTE: Past the first ten a dot doesn't say which one it is.
        let cell = if n > 10 && (used(n) || active) && !alert {
            cell.kid(text(n.to_string(), Type { size: 11.0, weight: BOLD, tabular: true, ..BODY }, color))
        } else {
            cell.kid(mark)
        };
        track = track.kid(cell.float((0.0, 0.0), (PAD + i as f32 * SLOT, PAD)));
    }
    track
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_your_ten_and_what_else_is_in_use() {
        assert_eq!(cells(5, 2, &[1, 2], 12), [1, 2, 3, 4, 5]);
        assert_eq!(cells(5, 2, &[1, 2, 7], 12), [1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(cells(5, 24, &[1, 2, 24], 12), [1, 2, 21, 22, 23, 24, 25]);
        assert_eq!(cells(5, 2, &[1, 2, 24], 12), [1, 2, 3, 4, 5, 24]);
        assert_eq!(cells(5, 40, &[40], 12), (31..=40).collect::<Vec<_>>());
    }

    #[test]
    fn keeps_what_matters_when_it_is_tight() {
        assert_eq!(cells(10, 24, &[1, 2, 24], 5), [1, 2, 23, 24, 25]);
        assert_eq!(cells(5, 99, &(1..=30).collect::<Vec<_>>(), 1), [99]);
    }
}
