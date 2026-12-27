use crate::act::Act;
use crate::app::{Look, Shape};
use crate::theme::{BODY, SMALL};
use najm_ui::anim::{ISLAND, Id, Tween};
use najm_ui::el::{El, FieldLook, Ui, icon, row, stack, text};
use najm_ui::paint::Color;
use najm_ui::text::{DEMI, MEDIUM, Type};

pub struct BarButton {
    pub id: Id,
    pub icon: Option<&'static str>,
    pub label: String,
    pub fill: f32,
    pub tint: Color,
    pub active: bool,
    pub badge: bool,
    pub content: Vec<El<Act>>,
}

impl BarButton {
    pub fn new(look: &Look, id: Id) -> Self {
        Self {
            id,
            icon: None,
            label: String::new(),
            fill: 1.0,
            tint: look.c.text,
            active: false,
            badge: false,
            content: vec![],
        }
    }

    pub fn build(self, look: &Look, ui: &mut Ui<Act>) -> El<Act> {
        let (id, c, m) = (self.id, &look.c, &look.m);
        let size = m.height - 12.0;
        let ink = if self.active {
            c.on_secondary_container
        } else {
            self.tint
        };
        let only_icon = self.label.is_empty() && self.icon.is_some() && self.content.is_empty();
        let bg = if self.active {
            c.secondary_container
        } else {
            c.text.alpha(if ui.hot(id) { 0.10 } else { 0.0 })
        };
        let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
        let press = ui.glide(
            id.with("press"),
            if ui.held(id) { 0.92 } else { 1.0 },
            m.fast(),
        );

        let label = Type {
            weight: MEDIUM,
            tabular: true,
            ..BODY
        };
        let inside = row()
            .gap(6.0)
            .middle()
            .kids(self.icon.map(|name| icon(name, 18.0, self.fill, ink)))
            .when(!self.label.is_empty(), |r| {
                r.kid(text(
                    self.label,
                    label,
                    if self.active { ink } else { c.text },
                ))
            })
            .kids(self.content);
        let badge = || {
            stack()
                .sized(8.0, 8.0)
                .round(4.0)
                .bg(c.primary)
                .edge(2.0, c.surface)
                .float((1.0, 0.0), (-4.0, 4.0))
        };
        let body = row()
            .h(size)
            .centered()
            .id(id)
            .round(size / 2.0)
            .bg(bg)
            .scale(press)
            .kid(inside)
            .when(self.badge, |b| b.kid(badge()));
        if only_icon {
            body.w(size)
        } else {
            body.pad_xy(10.0, 0.0)
        }
        .soft(id, m.island())
    }
}

pub struct Pill {
    pub id: Id,
    pub text: String,
    pub icon: Option<&'static str>,
    pub tonal: bool,
}
impl Pill {
    pub fn build(self, look: &Look, ui: &mut Ui<Act>) -> El<Act> {
        let (id, c, m) = (self.id, &look.c, &look.m);
        let ink = if self.tonal {
            c.on_secondary_container
        } else {
            c.text
        };
        let bg = if self.tonal {
            c.secondary_container
        } else if ui.hot(id) {
            c.primary_container
        } else {
            c.surface_container_highest
        };
        let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
        let ink = if ui.hot(id) && !self.tonal {
            c.on_primary_container
        } else {
            ink
        };
        let ink = ui.tint(id.with("ink"), ink, m.fast_ms());
        let r = ui.glide(
            id.with("r"),
            if ui.held(id) { 10.0 } else { 16.0 },
            m.fast(),
        );
        let side = if self.text.is_empty() { 8.0 } else { 12.0 };
        let mut e = row()
            .h(32.0)
            .pad_xy(side, 0.0)
            .gap(6.0)
            .middle()
            .round(r)
            .bg(bg)
            .id(id)
            .kids(self.icon.map(|i| icon(i, 16.0, 0.0, ink)));
        if !self.text.is_empty() {
            e = e.kid(text(
                self.text,
                Type {
                    weight: DEMI,
                    ..SMALL
                },
                ink,
            ));
        }
        e
    }
}

pub fn round_button(
    look: &Look,
    ui: &mut Ui<Act>,
    id: Id,
    name: &'static str,
    on: bool,
) -> El<Act> {
    let c = &look.c;
    let bg = if on {
        c.secondary_container
    } else {
        c.surface_container_highest
            .fade(if ui.hot(id) { 1.0 } else { 0.0 })
    };
    let bg = ui.tint(id.with("bg"), bg, look.m.fast_ms());
    stack()
        .sized(28.0, 28.0)
        .round(14.0)
        .bg(bg)
        .centered()
        .id(id)
        .kid(icon(name, 16.0, 0.0, c.text_quiet))
}

pub struct IconButton {
    pub id: Id,
    pub icon: &'static str,
    pub filled: bool,
    pub tonal: bool,
    pub ghost: bool,
    pub size: f32,
    pub icon_size: f32,
}
impl IconButton {
    pub fn new(id: Id, icon: &'static str) -> Self {
        Self {
            id,
            icon,
            filled: false,
            tonal: false,
            ghost: true,
            size: 40.0,
            icon_size: 20.0,
        }
    }
    pub fn build(self, look: &Look, ui: &mut Ui<Act>) -> El<Act> {
        let (id, c, m) = (self.id, &look.c, &look.m);
        let (hot, held) = (ui.hot(id), ui.held(id));
        let over = if held {
            0.12
        } else if hot {
            0.08
        } else {
            0.0
        };
        let (ink, bg) = if self.filled {
            (c.on_primary, c.primary.mix(c.on_primary, over))
        } else if self.tonal {
            (
                c.on_secondary_container,
                c.secondary_container.mix(c.on_secondary_container, over),
            )
        } else if self.ghost {
            (c.text, c.text.alpha(if hot { 0.10 } else { 0.0 }))
        } else {
            (
                c.text,
                if held {
                    c.surface_container_highest
                } else if hot {
                    c.surface_container_high
                } else {
                    c.surface_container
                },
            )
        };
        let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
        let r = ui.glide(
            id.with("r"),
            if held {
                self.size * 0.3
            } else {
                self.size / 2.0
            },
            m.fast(),
        );
        let fill = if self.filled || self.tonal { 1.0 } else { 0.0 };
        stack()
            .sized(self.size, self.size)
            .round(r)
            .bg(bg)
            .centered()
            .id(id)
            .kid(icon(self.icon, self.icon_size, fill, ink))
    }
}

pub fn input(
    look: &Look,
    ui: &mut Ui<Act>,
    id: Id,
    text: &str,
    how: FieldLook,
    edit: impl Fn(String) -> Act + 'static,
) -> El<Act> {
    let c = &look.c;
    let empty = (!text.is_empty()).then(|| edit(String::new()));
    let field = ui.field(id, text, how, edit).fill_h();
    row()
        .fill_w()
        .fill_h()
        .gap(4.0)
        .middle()
        .kid(field)
        .kids(empty.map(|empty| {
            let id = id.with("clear");
            let (bg, ink) = if ui.hot(id) {
                (c.surface_container_highest, c.text)
            } else {
                (Color::CLEAR, c.text_quiet)
            };
            stack()
                .sized(24.0, 24.0)
                .round(12.0)
                .bg(bg)
                .centered()
                .id(id)
                .click(empty)
                .kid(icon("close", 16.0, 0.0, ink))
        }))
}

pub fn spinning(
    ui: &mut Ui<Act>,
    id: Id,
    shape: Shape,
    size: f32,
    color: Color,
    inside: El<Act>,
) -> El<Act> {
    let turn = ui.cycle(24_000.0) * 360.0;
    let plate = ui.shape(id, shape, size, color, Tween::new(550.0, ISLAND));
    stack()
        .sized(size, size)
        .centered()
        .kid(plate.turn(turn))
        .kid(inside)
}
