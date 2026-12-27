use crate::act::Act;
use crate::app::Look;
use crate::theme::{BODY, SMALL};
use crate::widgets::IconButton;
use najm_ui::anim::{Curve, EMPHASIZED, EXPRESSIVE, Id, SPRING, Tween};
use najm_ui::el::{El, Side, Ui, col, draw, icon, image, row, stack, text};
use najm_ui::images::{Fit, Source};
use najm_ui::paint::{Color, Rect};
use najm_ui::text::{BOLD, DEMI, MEDIUM, Type};

pub struct Slider {
    pub id: Id,
    pub value: f32,
    pub tint: Color,
    pub track: f32,
    pub height: f32,
    pub mark: Option<f32>,
}
impl Slider {
    pub fn build(
        self,
        look: &Look,
        ui: &mut Ui<Act>,
        moved: impl Fn(f32) -> Act + 'static,
    ) -> El<Act> {
        const HANDLE: f32 = 6.0;
        const GAP: f32 = 5.0;
        let id = self.id;
        let held = ui.held(id);
        let t = if held {
            Tween::new(0.0, Curve::Linear)
        } else {
            Tween::new(380.0, EXPRESSIVE)
        };
        let at = ui.glide(id.with("at"), self.value.clamp(0.0, 1.0), t);
        let swell = ui.glide(
            id.with("swell"),
            if held { 1.0 } else { 0.0 },
            Tween::new(420.0, SPRING),
        );
        let (tint, rest, ink, mark) = (
            self.tint,
            look.c.secondary_container,
            look.c.text.fade(0.35),
            self.mark,
        );
        let (track, height) = (self.track, self.height);
        let picture = draw(move |p, r| {
            let span = (r.w - HANDLE).max(1.0);
            let x = span * at;
            let th = (track + swell * 4.0).min(height);
            let top = r.y + (r.h - th) / 2.0;
            let (outer, inner) = (th / 2.0, 3.0f32);
            let full = (x - GAP).max(0.0);
            if full > 0.5 {
                let (o, i) = (outer.min(full / 2.0), inner.min(full / 2.0));
                p.boxed(Rect::new(r.x, top, full, th), [o, i, i, o], tint, None);
            }
            let from = x + HANDLE + GAP;
            let left = (r.w - from).max(0.0);
            if left > 0.5 {
                let (o, i) = (outer.min(left / 2.0), inner.min(left / 2.0));
                p.boxed(
                    Rect::new(r.x + from, top, left, th),
                    [i, o, o, i],
                    rest,
                    None,
                );
            }
            let dot = r.w - outer - 2.0;
            if dot - from > outer {
                p.boxed(
                    Rect::new(r.x + dot, r.y + r.h / 2.0 - 2.0, 4.0, 4.0),
                    [2.0; 4],
                    tint,
                    None,
                );
            }
            let (w, h) = (HANDLE * (1.0 - swell * 0.15), r.h * (1.0 - swell * 0.3));
            p.boxed(
                Rect::new(r.x + x + (HANDLE - w) / 2.0, r.y + (r.h - h) / 2.0, w, h),
                [w / 2.0; 4],
                tint,
                None,
            );
            if let Some(m) = mark {
                p.boxed(
                    Rect::new(
                        r.x + span * m + HANDLE / 2.0 - 1.0,
                        r.y + (r.h - track - 8.0) / 2.0,
                        2.0,
                        track + 8.0,
                    ),
                    [1.0; 4],
                    ink,
                    None,
                );
            }
        });
        picture.fill_w().h(height).id(id).drag(move |x, _| moved(x))
    }
}

pub struct Level {
    pub id: Id,
    pub icon: &'static str,
    pub image: Option<Source>,
    pub label: String,
    pub value: f32,
    pub max: f32,
    pub muted: bool,
    pub tint: Color,
}
impl Level {
    pub fn build(
        self,
        look: &Look,
        ui: &mut Ui<Act>,
        press: Act,
        moved: impl Fn(f32) -> Act + Clone + 'static,
    ) -> El<Act> {
        let (id, c, max, value) = (self.id, &look.c, self.max, self.value);
        let mut button = IconButton {
            tonal: !self.muted,
            ..IconButton::new(id.with("icon"), self.icon)
        }
        .build(look, ui);
        if let Some(i) = self.image {
            button = stack()
                .sized(40.0, 40.0)
                .round(20.0)
                .bg(if self.muted {
                    Color::CLEAR
                } else {
                    c.secondary_container
                })
                .centered()
                .id(id.with("icon"));
            button = button.kid(
                image(i, Fit::Contain)
                    .sized(22.0, 22.0)
                    .opacity(if self.muted { 0.45 } else { 1.0 }),
            );
        }
        let amount = if self.muted {
            "Muted".into()
        } else {
            format!("{}%", (value * 100.0).round())
        };
        let names = row()
            .fill_w()
            .gap(8.0)
            .kid(text(self.label, SMALL, c.text_quiet).fill_w())
            .kid(text(
                amount,
                Type {
                    weight: DEMI,
                    tabular: true,
                    ..SMALL
                },
                c.text,
            ));
        let go = moved.clone();
        let slider = Slider {
            id: id.with("slider"),
            value: if self.muted { 0.0 } else { value / max },
            tint: self.tint,
            track: 20.0,
            height: 26.0,
            mark: (max > 1.001).then_some(1.0 / max),
        };
        let slider = slider.build(look, ui, move |v| moved(v * max));
        row()
            .fill_w()
            .h(58.0)
            .gap(8.0)
            .middle()
            .id(id)
            .scroll(move |steps| go((value + steps.signum() * 0.05).clamp(0.0, max)))
            .kid(button.click(press))
            .kid(
                col()
                    .fill_w()
                    .h(58.0)
                    .pad([0.0, 4.0, 0.0, 4.0])
                    .kid(names)
                    .kid(najm_ui::el::filler())
                    .kid(slider),
            )
    }
}

pub fn switch(look: &Look, ui: &mut Ui<Act>, id: Id, on: bool, act: Act) -> El<Act> {
    let (c, m) = (&look.c, &look.m);
    let (hot, held) = (ui.hot(id), ui.held(id));
    let at = ui.glide(
        id.with("at"),
        if on { 1.0 } else { 0.0 },
        Tween::new(m.medium_ms(), EMPHASIZED),
    );
    let size = ui.glide(
        id.with("size"),
        if held {
            28.0
        } else if on {
            24.0
        } else if hot {
            20.0
        } else {
            16.0
        },
        m.fast(),
    );
    let bg = ui.tint(
        id.with("bg"),
        if on {
            c.primary
        } else {
            c.surface_container_highest
        },
        m.fast_ms(),
    );
    let edge = ui.tint(
        id.with("edge"),
        if on { c.primary } else { c.outline },
        m.fast_ms(),
    );
    let knob = ui.tint(
        id.with("knob"),
        if on { c.on_primary } else { c.outline },
        m.fast_ms(),
    );
    let tick = ui.glide(id.with("tick"), if on { 1.0 } else { 0.0 }, m.fast());
    let halo = ui.glide(
        id.with("halo"),
        if held {
            0.18
        } else if hot {
            0.10
        } else {
            0.0
        },
        m.fast(),
    );
    let grown = ui.glide(id.with("grown"), if hot { 1.0 } else { 0.6 }, m.island());
    let x = 16.0 + 20.0 * at;
    let glow = stack()
        .sized(40.0, 40.0)
        .round(20.0)
        .bg(if on { c.primary } else { c.text })
        .opacity(halo)
        .scale(grown)
        .float((0.0, 0.0), (x - 20.0, -4.0));
    let knob = stack()
        .sized(size, size)
        .round(size / 2.0)
        .bg(knob)
        .centered()
        .kid(icon("check", 16.0, 0.0, c.primary).opacity(tick))
        .float((0.0, 0.0), (x - size / 2.0, 16.0 - size / 2.0));
    stack()
        .sized(52.0, 32.0)
        .round(16.0)
        .bg(bg)
        .edge(2.0, edge)
        .id(id)
        .click(act)
        .kid(glow)
        .kid(knob)
}

pub struct Tile {
    pub id: Id,
    pub icon: &'static str,
    pub title: String,
    pub subtitle: String,
    pub active: bool,
    pub toggle: Act,
    pub more: Option<Act>,
}
impl Tile {
    pub fn build(self, look: &Look, ui: &mut Ui<Act>) -> El<Act> {
        const H: f32 = 56.0;
        const INNER: f32 = 4.0;
        let (id, c, m) = (self.id, &look.c, &look.m);
        let (fill, ink) = if self.active {
            (c.primary_container, c.on_primary_container)
        } else {
            (c.surface_container_highest, c.text)
        };
        let r = ui.glide(
            id.with("r"),
            if self.active { H / 2.0 } else { 24.0 },
            m.island(),
        );
        let mut half = |name: &str, radii, act: Act| {
            let id = id.with(name);
            let over = ui.glide(
                id.with("over"),
                if ui.held(id) {
                    0.12
                } else if ui.hot(id) {
                    0.08
                } else {
                    0.0
                },
                m.fast(),
            );
            let bg = ui.tint(id.with("bg"), fill, m.fast_ms());
            stack()
                .h(H)
                .radii(radii)
                .bg(bg.mix(ink.alpha(bg.0[3]), over))
                .centered()
                .id(id)
                .click(act)
        };
        let left = half("left", [r, INNER, INNER, r], self.toggle.clone())
            .w(H)
            .kid(icon(
                self.icon,
                22.0,
                if self.active { 1.0 } else { 0.0 },
                ink,
            ));
        let mut words = col().fill_w().kid(
            text(
                self.title,
                Type {
                    weight: MEDIUM,
                    centered: true,
                    ..BODY
                },
                ink,
            )
            .fill_w(),
        );
        if !self.subtitle.is_empty() {
            words = words.kid(
                text(
                    self.subtitle,
                    Type {
                        centered: true,
                        ..SMALL
                    },
                    ink.fade(0.8),
                )
                .fill_w(),
            );
        }
        let right = half(
            "right",
            [INNER, r, r, INNER],
            self.more.unwrap_or(self.toggle),
        )
        .fill_w()
        .pad_xy(8.0, 0.0)
        .kid(words);
        row().fill_w().h(H).gap(2.0).kid(left).kid(right)
    }
}

pub struct Pick {
    pub id: Id,
    pub icon: &'static str,
    pub title: String,
    pub subtitle: String,
    pub active: bool,
    pub busy: bool,
    pub trailing: String,
    pub locked: bool,
    pub height: f32,
}
impl Pick {
    pub fn new(id: Id, icon: &'static str, title: impl Into<String>) -> Self {
        Self {
            id,
            icon,
            title: title.into(),
            subtitle: String::new(),
            active: false,
            busy: false,
            trailing: String::new(),
            locked: false,
            height: 48.0,
        }
    }
    pub fn build(self, look: &Look, ui: &mut Ui<Act>, act: Act) -> El<Act> {
        let (id, c) = (self.id, &look.c);
        let bg = if self.active {
            c.primary.fade(0.16)
        } else {
            c.surface_container_high
                .fade(if ui.hot(id) { 1.0 } else { 0.0 })
        };
        let bg = ui.tint(id.with("bg"), bg, look.m.fast_ms());
        let (ink, fill) = if self.active {
            (c.primary, 1.0)
        } else {
            (c.text_quiet, 0.0)
        };
        let ty = Type {
            weight: if self.active { BOLD } else { BODY.weight },
            ..BODY
        };
        let mut words = col().fill_w().kid(text(self.title, ty, c.text).fill_w());
        if !self.subtitle.is_empty() {
            words = words.kid(text(self.subtitle, SMALL, c.text_quiet).fill_w());
        }
        let mut e = row()
            .fill_w()
            .h(self.height)
            .round(16.0)
            .bg(bg)
            .pad_xy(12.0, 0.0)
            .gap(12.0)
            .middle()
            .id(id)
            .click(act)
            .kid(icon(self.icon, 20.0, fill, ink))
            .kid(words);
        if self.busy {
            let turn = ui.cycle(900.0) * 360.0;
            e = e.kid(icon("progress_activity", 18.0, 0.0, c.primary).turn(turn));
        } else if self.locked {
            e = e.kid(icon("lock", 14.0, 1.0, ink));
        } else if !self.trailing.is_empty() {
            e = e.kid(text(self.trailing, SMALL, ink));
        }
        e
    }
}

pub struct Head<'a> {
    pub icon: &'static str,
    pub title: &'a str,
    pub subtitle: String,
    pub switch: Option<(bool, Act)>,
    pub more: Act,
}
impl Head<'_> {
    pub fn build(self, look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
        let c = &look.c;
        let on = self.switch.as_ref().is_none_or(|s| s.0);
        let (bg, ink) = if on {
            (c.primary_container, c.on_primary_container)
        } else {
            (c.surface_container_high, c.text_quiet)
        };
        let bg = ui.tint(id.with("bg"), bg, look.m.fast_ms());
        let words = col()
            .fill_w()
            .gap(1.0)
            .kid(
                text(
                    self.title,
                    Type {
                        size: 16.0,
                        weight: BOLD,
                        ..BODY
                    },
                    c.text,
                )
                .fill_w(),
            )
            .kid(text(self.subtitle, SMALL, c.text_quiet).fill_w());
        let mut e = row()
            .fill_w()
            .gap(12.0)
            .middle()
            .kid(
                stack()
                    .sized(40.0, 40.0)
                    .round(14.0)
                    .bg(bg)
                    .centered()
                    .kid(icon(self.icon, 22.0, 1.0, ink)),
            )
            .kid(words);
        if let Some((on, act)) = self.switch {
            e = e.kid(switch(look, ui, id.with("switch"), on, act));
        }
        e.kid(
            IconButton::new(id.with("more"), "open_in_new")
                .build(look, ui)
                .click(self.more),
        )
    }
}

pub fn small_pill(look: &Look, ui: &mut Ui<Act>, id: Id, name: &str) -> El<Act> {
    let c = &look.c;
    let bg = ui.tint(
        id.with("bg"),
        if ui.hot(id) {
            c.secondary_container
        } else {
            c.surface_container_high
        },
        look.m.fast_ms(),
    );
    row()
        .h(26.0)
        .pad_xy(10.0, 0.0)
        .middle()
        .round(13.0)
        .bg(bg)
        .id(id)
        .kid(text(
            name,
            Type {
                weight: BOLD,
                ..SMALL
            },
            c.text,
        ))
}

pub fn pairs(gap: f32, all: Vec<El<Act>>) -> El<Act> {
    let mut rows = col().fill_w().gap(gap);
    let mut all = all.into_iter();
    while let Some(first) = all.next() {
        let second = all.next().unwrap_or_else(|| stack().fill_w());
        rows = rows.kid(
            row()
                .fill_w()
                .gap(gap)
                .side(Side::Center)
                .kid(first)
                .kid(second),
        );
    }
    rows
}
