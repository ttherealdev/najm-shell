//! The frame around the screen and what everything on it is made of: one liquid surface under it all

use crate::act::Act;
use crate::app::Look;
use crate::bar::Island;
use crate::panel::Hang;
use crate::theme::{Metrics, Style};
use najm_ui::el::{El, liquid};
use najm_ui::liquid::{Body, Liquid, Melt};
use najm_ui::paint::Rect;

pub fn surface(look: &Look, size: (f32, f32), hangs: Vec<Hang>) -> El<Act> {
    let m = look.m;
    let top = if m.style == Style::Band { m.frame + m.height } else { m.frame };
    let base = Liquid {
        size,
        frame: [m.frame, top, m.frame, m.frame],
        frame_radius: m.frame_radius,
        color: look.c.surface.alpha(look.s.settings.frame.opacity.clamp(0.2, 1.0)),
        reach: m.flare,
        shadow: look.s.settings.bar.shadow,
        bodies: [None; 8],
        attached: [false; 3],
    };
    liquid(move |at| {
        let mut l = base.clone();
        let islands = Island::ALL.map(|i| at(i.id()).and_then(|r| body(&m, r)));
        l.bodies[..3].copy_from_slice(&islands);
        for hang in &hangs {
            let Some(place) = at(hang.id) else { continue };
            let (panel, slot) = (hang.body(place), hang.island.map(|i| i as usize));
            match slot.and_then(|s| Some((s, islands[s]?))) {
                Some((s, island)) if hang.grows => {
                    // Two panels on one island: the longer one shows
                    let grown = grow(&island, &panel).filter(|g| l.bodies[s].is_none_or(|b| b == island || g.rect.h > b.rect.h));
                    l.bodies[s] = grown.or(l.bodies[s]);
                }
                // The shader knows hanging ones by their place: the last three
                Some((_, island)) => {
                    if let Some(free) = (5..8).find(|i| l.bodies[*i].is_none()) {
                        l.bodies[free] = Some(hung(&islands, &island, panel));
                        l.attached[free - 5] = true;
                    }
                }
                None => {
                    if let Some(free) = (3..8).find(|i| l.bodies[*i].is_none()) {
                        l.bodies[free] = Some(panel);
                    }
                }
            }
        }
        l
    })
}

fn body(m: &Metrics, r: Rect) -> Option<Body> {
    match m.style {
        // the band is part of the frame
        Style::Band => None,
        Style::Pills => Some(Body { melt: Melt::No, ..Body::new(r, m.height / 2.0) }),
        Style::Islands => Some(Body::new(r, m.radius)),
    }
}

/// The island on its way to being the panel: first it gets wide, then long
fn grow(island: &Body, panel: &Body) -> Option<Body> {
    let (i, p) = (island.rect, panel.rect);
    let shown = (p.bottom() - i.bottom()).min(p.h).max(0.0);
    if shown <= 0.5 {
        return None;
    }
    let t = shown / p.h;
    let e = 1.0 - (1.0 - (t * 1.25).min(1.0)).powi(3);
    let mix = |a: f32, b: f32| a + (b - a) * e;
    let x0 = mix(i.x, i.x.min(p.x));
    let x1 = mix(i.right(), i.right().max(p.right()));
    let rect = Rect::new(x0, i.y, x1 - x0, i.h + shown);
    let r = mix(island.radii[0], panel.radii[0]).min(rect.w / 2.0).min(rect.h / 2.0);
    Some(Body { rect, radii: [r; 4], m: if t > 0.5 { panel.m } else { island.m }, melt: island.melt })
}

/// The panel under its island: where the island covers its top corners, those are square
fn hung(islands: &[Option<Body>; 3], island: &Body, mut panel: Body) -> Body {
    let (i, p) = (island.rect, panel.rect);
    if p.y > i.bottom() + 14.0 || p.bottom() < i.bottom() {
        return panel;
    }
    let under = |x: f32| islands.iter().flatten().any(|b| x >= b.rect.x - 1.0 && x <= b.rect.right() + 1.0 && (b.rect.bottom() - p.y).abs() < 16.0);
    let [tl, tr, br, bl] = panel.radii;
    panel.radii = [if under(p.x) { 0.0 } else { tl }, if under(p.right()) { 0.0 } else { tr }, br, bl];
    panel.rect = Rect::new(p.x, p.y - 1.0, p.w, p.h + 1.0);
    panel
}
