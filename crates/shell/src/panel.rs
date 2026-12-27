use crate::act::Act;
use crate::app::Look;
use crate::bar::Island;
use crate::theme::Style;
use najm_ui::anim::{EXPRESSIVE, Id, Tween};
use najm_ui::el::{El, Ui, col, stack};
use najm_ui::liquid::{Body, Melt};
use najm_ui::paint::Rect;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Start,
    Center,
    End,
}

pub struct Panel {
    pub id: Id,
    pub island: Island,
    pub side: Side,
    pub width: f32,
    // NOTE: How wide the content will be in the end. It is laid out once, and the panel moves around it.
    pub inside: f32,
    pub radius: f32,
    pub amount: f32,
    pub min_height: f32,
    pub open: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Hang {
    pub island: Option<Island>,
    pub id: Id,
    pub slide: (f32, f32),
    pub radius: f32,
    pub m: [f32; 4],
    pub melt: Melt,
    pub grows: bool,
}
impl Hang {
    pub fn body(&self, at: Rect) -> Body {
        let rect = Rect::new(at.x + self.slide.0, at.y + self.slide.1, at.w, at.h);
        Body {
            m: self.m,
            melt: self.melt,
            ..Body::new(rect, self.radius)
        }
    }
}

pub fn arrival(look: &Look, ui: &mut Ui<Act>, id: Id, open: bool) -> Option<f32> {
    let key = id.with("away");
    if !open && ui.now_at(key).is_none_or(|v| v >= 1.0) {
        return None;
    }
    let away = ui.glide_in(
        key,
        1.0,
        if open { 0.0 } else { 1.0 },
        Tween::new(520.0 * look.m.pace, EXPRESSIVE),
    );
    (open || away < 1.0).then_some(away)
}

impl Panel {
    pub fn build(
        self,
        look: &Look,
        ui: &mut Ui<Act>,
        content: impl FnOnce(&mut Ui<Act>) -> El<Act>,
    ) -> Option<(El<Act>, Hang)> {
        let (id, m, w) = (self.id, look.m, self.width);
        let away = arrival(look, ui, id, self.open)?;
        let island = ui.place(self.island.id())?;
        let band = m.style == Style::Band;
        let grows = look.s.settings.bar.panels == "morph" && !band;
        let (lo, hi) = (m.frame, ui.size.0 - m.frame);

        let x = if grows || self.side == Side::Center {
            let x = match self.side {
                Side::Start => island.x,
                Side::Center => island.x + (island.w - w) / 2.0,
                Side::End => island.right() - w,
            };
            x.min(hi - w).max(lo)
        } else {
            beside(&m, island, w, self.side == Side::Start, lo, hi)
        };
        let h = ui.place(id).map_or(self.min_height, |r| r.h);
        let slide = -(h + 8.0) * away;
        let y = island.bottom();
        let jelly = ui.jelly(
            id,
            (x + w / 2.0, y + slide + h / 2.0),
            self.amount * look.s.settings.motion.deform.max(0.0),
        );
        // NOTE: While the panel is still far from its size, the content would be cut: it waits until it fits.
        let there = (1.0 - ((w - self.inside).abs() / self.inside - 0.02) / 0.10).clamp(0.0, 1.0);
        let content = content(ui)
            .w(self.inside)
            .opacity((1.0 - away).clamp(0.0, 1.0) * there)
            .jelly(jelly)
            .shift(0.0, slide);
        let sheet = col()
            .w(w)
            .min_h(self.min_height)
            .side(match self.side {
                Side::Start => najm_ui::el::Side::Start,
                Side::Center => najm_ui::el::Side::Center,
                Side::End => najm_ui::el::Side::End,
            })
            .soft_tall(id, m.island())
            .clip()
            .solid()
            .id(id)
            .kid(content);
        let hang = Hang {
            island: Some(self.island),
            id,
            slide: (0.0, slide),
            radius: self.radius,
            m: jelly,
            melt: if band {
                Melt::Full
            } else if m.style == Style::Islands {
                Melt::Yes
            } else {
                Melt::No
            },
            grows,
        };
        Some((
            stack()
                .fill_w()
                .fill_h()
                .kid(sheet.float((0.0, 0.0), (x, y))),
            hang,
        ))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum From {
    Left,
    Right,
    Bottom,
}
pub struct Drawer {
    pub id: Id,
    pub from: From,
    pub size: (f32, f32),
    pub radius: f32,
    pub amount: f32,
    pub beyond: f32,
    pub open: bool,
}
impl Drawer {
    pub fn build(
        self,
        look: &Look,
        ui: &mut Ui<Act>,
        content: impl FnOnce(&mut Ui<Act>) -> El<Act>,
    ) -> Option<(El<Act>, Hang)> {
        let away = arrival(look, ui, self.id, self.open)?;
        let ((w, h), (sw, sh), edge) = (self.size, ui.size, look.m.frame);
        let (x, y) = match self.from {
            From::Left => (edge, (sh - h) / 2.0),
            From::Right => (sw - edge - w, (sh - h) / 2.0),
            From::Bottom => ((sw - w) / 2.0, sh - edge - h),
        };
        let slide = match self.from {
            From::Left => (-(w + self.beyond) * away, 0.0),
            From::Right => ((w + self.beyond) * away, 0.0),
            From::Bottom => (0.0, (h + self.beyond) * away),
        };
        let amount = self.amount * look.s.settings.motion.deform.max(0.0);
        let jelly = ui.jelly(
            self.id,
            (x + slide.0 + w / 2.0, y + slide.1 + h / 2.0),
            amount,
        );
        let inside = content(ui)
            .sized(w, h)
            .opacity((1.0 - away).clamp(0.0, 1.0))
            .jelly(jelly)
            .shift(slide.0, slide.1);
        let panel = stack().sized(w, h).id(self.id).kid(inside.solid());
        let hang = Hang {
            island: None,
            id: self.id,
            slide,
            radius: self.radius,
            m: jelly,
            melt: Melt::Yes,
            grows: false,
        };
        Some((
            stack()
                .fill_w()
                .fill_h()
                .kid(panel.float((0.0, 0.0), (x, y))),
            hang,
        ))
    }
}

fn beside(
    m: &crate::theme::Metrics,
    island: Rect,
    w: f32,
    from_left: bool,
    lo: f32,
    hi: f32,
) -> f32 {
    let tuck = 26.0 + m.flare.max(14.0);
    let step = if m.style == Style::Pills {
        m.height / 2.0
    } else {
        m.radius
    } + m.flare.max(14.0);
    if from_left {
        let out = island.x - tuck;
        return if out >= lo {
            out.min(hi - w)
        } else {
            (island.x + step).min(hi - w)
        };
    }
    let out = island.right() + tuck - w;
    if out + w <= hi {
        out.max(lo)
    } else {
        (island.right() - step - w).max(lo)
    }
}
