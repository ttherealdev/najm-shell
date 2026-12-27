use crate::act::Act;
use crate::app::Look;
use crate::panel::{Drawer, From, Hang};
use crate::services::audio::Audio;
use crate::theme::{BODY, SMALL};
use najm_core::config::Osd as Settings;
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{El, Ui, col, draw, icon, row, stack, text};
use najm_ui::paint::Rect;
use najm_ui::text::{DEMI, Type};

#[derive(Clone, Debug, PartialEq)]
pub struct Say {
    pub icon: &'static str,
    pub label: String,
    pub level: Option<f32>,
    pub off: bool,
}
#[derive(Default)]
pub struct Osd {
    say: Option<Say>,
    shown: bool,
    turn: u32,
    awake: bool,
}
impl Osd {
    pub fn wake(&mut self) {
        self.awake = true;
    }
    pub fn show(&mut self, s: &Settings, say: Say) -> Option<(u64, u32)> {
        if !self.awake || !s.enabled {
            return None;
        }
        (self.say, self.shown) = (Some(say), true);
        self.turn += 1;
        Some((s.timeout.max(600) as u64, self.turn))
    }
    pub fn hide(&mut self, turn: u32) {
        self.shown &= turn != self.turn;
    }
    pub fn blocked(&mut self) {
        self.shown = false;
    }
}

pub fn heard(old: &Audio, new: &Audio) -> Option<Say> {
    let (a, b) = (old.level(), new.level());
    if old.output == new.output && a != b {
        let label = if b.muted { "Muted" } else { "Volume" };
        return Some(Say {
            icon: new.icon(),
            label: label.into(),
            level: Some(b.volume),
            off: b.muted,
        });
    }
    let mic = |a: &Audio| a.microphone().map(|d| d.level);
    match (mic(old), mic(new)) {
        (Some(a), Some(b)) if old.input == new.input && a.muted != b.muted => {
            let (icon, label) = if b.muted {
                ("mic_off", "Microphone off")
            } else {
                ("mic", "Microphone on")
            };
            Some(Say {
                icon,
                label: label.into(),
                level: Some(b.volume),
                off: b.muted,
            })
        }
        _ => None,
    }
}

pub fn view(look: &Look, ui: &mut Ui<Act>) -> Option<(El<Act>, Hang)> {
    let o = &look.s.osd;
    let id = Id::new("osd");
    let say = o.say.as_ref()?;
    let side = look.s.settings.osd.position == "right";
    let size = if side { (64.0, 260.0) } else { (340.0, 64.0) };
    let drawer = Drawer {
        id,
        from: if side { From::Right } else { From::Bottom },
        size,
        radius: 32.0,
        amount: 0.08,
        beyond: 24.0,
        open: o.shown,
    };
    drawer.build(look, ui, |ui| content(look, ui, id, say, side))
}

fn content(look: &Look, ui: &mut Ui<Act>, id: Id, say: &Say, side: bool) -> El<Act> {
    let c = &look.c;
    let level = say.level.unwrap_or(0.0).clamp(0.0, 1.5);
    let ink = if say.off {
        c.outline
    } else if level > 1.001 {
        c.error
    } else {
        c.primary
    };
    let ink = ui.tint(id.with("ink"), ink, 160.0);
    let full = ui.glide(
        id.with("level"),
        level.min(1.0),
        Tween::new(160.0, Curve::OutCubic),
    );
    let rest = c.surface_container_highest;
    let track = draw(move |p, r| {
        const THICK: f32 = 12.0;
        p.boxed(r, [THICK / 2.0; 4], rest, None);
        let long = (r.w.max(r.h) * full).max(THICK);
        let done = if side {
            Rect::new(r.x, r.bottom() - long, r.w, long)
        } else {
            Rect::new(r.x, r.y, long, r.h)
        };
        p.boxed(done, [THICK / 2.0; 4], ink, None);
    });
    let (bg, sign) = if say.off {
        (rest, c.text_quiet)
    } else {
        (c.primary_container, c.on_primary_container)
    };
    let badge = stack()
        .sized(44.0, 44.0)
        .round(22.0)
        .bg(bg)
        .centered()
        .kid(icon(say.icon, 22.0, 1.0, sign));
    let number = say
        .level
        .map_or(String::new(), |_| (level * 100.0).round().to_string());
    if side {
        let number = text(
            number,
            Type {
                weight: DEMI,
                tabular: true,
                ..SMALL
            },
            c.text,
        );
        col()
            .pad([10.0, 16.0, 10.0, 10.0])
            .gap(9.0)
            .middle()
            .kid(number)
            .kid(track.w(12.0).fill_h())
            .kid(badge)
    } else {
        let line = row().pad_all(10.0).gap(14.0).middle().kid(badge);
        if say.level.is_some() {
            let number = text(
                number,
                Type {
                    weight: DEMI,
                    tabular: true,
                    ..BODY
                },
                if say.off { c.text_quiet } else { c.text },
            );
            line.kid(track.fill_w().h(12.0)).kid(
                row()
                    .w(44.0)
                    .along(najm_ui::el::Side::End)
                    .pad([0.0, 0.0, 8.0, 0.0])
                    .kid(number),
            )
        } else {
            line.kid(
                text(
                    &say.label,
                    Type {
                        weight: DEMI,
                        ..BODY
                    },
                    c.text,
                )
                .fill_w(),
            )
        }
    }
}
