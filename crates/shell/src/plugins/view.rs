use super::{Do, Piece, Plugins, act, sign};
use crate::act::Act;
use crate::app::Look;
use crate::controls::{Head, Pick, Slider, switch};
use crate::theme::{BODY, SMALL};
use crate::widgets::BarButton;
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{El, Ui, col, draw, flow, icon, image, row, stack, text};
use najm_ui::images::{Fit, Source};
use najm_ui::paint::{Painter, Rect};
use najm_ui::text::{BOLD, DEMI, Type};
use serde_json::{Value, json};

pub fn bar(look: &Look, ui: &mut Ui<Act>) -> Vec<El<Act>> {
    let s: &Plugins = &look.s.plugins;
    let mut out = vec![];
    for p in &s.all {
        let Some(b) = &p.shown.bar else { continue };
        let me = &p.program.id;
        let id = Id::new(("plugin", me));
        let tint = match b.tint.as_str() {
            "primary" => look.c.primary,
            "error" => look.c.error,
            _ => look.c.text,
        };
        let open = s.looked && s.page == *me;
        let press = if b.what.is_empty() {
            Do::Page(me.clone())
        } else {
            Do::Press(me.clone(), b.what.clone(), Value::Null)
        };
        let e = BarButton {
            icon: Some(sign(&b.icon, sign(&p.program.icon, "extension"))),
            label: b.label.chars().take(24).collect(),
            tint,
            active: b.active || open,
            ..BarButton::new(look, id)
        };
        let mut e = e.build(look, ui).click(act(press));
        if p.shown.page.is_some() {
            e = e.right_click(act(Do::Page(me.clone())));
        }
        out.push(e);
    }
    out
}

pub fn page(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let (c, s) = (&look.c, &look.s.plugins);
    let Some((p, sheet)) = s
        .all
        .iter()
        .find(|p| p.program.id == s.page)
        .and_then(|p| Some((p, p.shown.page.as_ref()?)))
    else {
        return col()
            .fill_w()
            .pad_all(16.0)
            .kid(text("Nothing here any more", BODY, c.text_quiet));
    };
    let me = &p.program.id;
    let id = id.with(me);
    let press = |what: &str, v: Value| act(Do::Press(me.clone(), what.into(), v));
    let title = if sheet.title.is_empty() {
        &p.program.name
    } else {
        &sheet.title
    };
    let more = Act::OpenPlugin(me.clone());
    let head = Head {
        icon: sign(&p.program.icon, "extension"),
        title,
        subtitle: sheet.subtitle.clone(),
        switch: None,
        more,
    }
    .build(look, ui, id.with("head"));
    let mut all = col().fill_w().pad_all(16.0).gap(8.0).kid(head);
    for (i, piece) in sheet.rows.iter().enumerate() {
        let id = id.with(i);
        let label = |title: &str, words: &str| {
            let words = text(
                words,
                Type {
                    tabular: true,
                    ..SMALL
                },
                c.text_quiet,
            );
            row()
                .fill_w()
                .gap(8.0)
                .middle()
                .kid(
                    text(
                        title,
                        Type {
                            weight: DEMI,
                            ..SMALL
                        },
                        c.text,
                    )
                    .fill_w(),
                )
                .kid(words)
        };
        all = all.kid(match piece {
            Piece::Head { text: t } => text(
                t,
                Type {
                    weight: BOLD,
                    ..SMALL
                },
                c.primary,
            )
            .pad([4.0, 6.0, 0.0, 0.0]),
            Piece::Text {
                text: t,
                big,
                quiet,
            } => {
                let ty = if *big {
                    Type {
                        size: 34.0,
                        weight: BOLD,
                        tabular: true,
                        centered: true,
                        ..BODY
                    }
                } else {
                    Type { lines: 8, ..BODY }
                };
                text(t, ty, if *quiet { c.text_quiet } else { c.text }).fill_w()
            }
            Piece::Row {
                title,
                subtitle,
                icon: i,
                trailing,
                active,
                what,
            } => {
                let height = if subtitle.is_empty() { 44.0 } else { 52.0 };
                let e = Pick {
                    subtitle: subtitle.clone(),
                    trailing: trailing.clone(),
                    active: *active,
                    height,
                    ..Pick::new(id, sign(i, "chevron_right"), title)
                };
                e.build(look, ui, press(what, Value::Null))
            }
            Piece::Buttons { buttons } => {
                let mut line = flow().fill_w().gap(8.0);
                for (k, b) in buttons.iter().take(8).enumerate() {
                    let id = id.with(k);
                    let (bg, ink) = if b.strong {
                        (c.primary, c.on_primary)
                    } else if ui.hot(id) {
                        (c.surface_container_highest, c.text)
                    } else {
                        (c.surface_container_high, c.text)
                    };
                    let bg = ui.tint(id.with("bg"), bg, look.m.fast_ms());
                    let r = ui.glide(
                        id.with("r"),
                        if ui.held(id) { 11.0 } else { 19.0 },
                        look.m.fast(),
                    );
                    let sign = (!b.icon.is_empty()).then(|| {
                        icon(
                            sign(&b.icon, "circle"),
                            18.0,
                            if b.strong { 1.0 } else { 0.0 },
                            ink,
                        )
                    });
                    let words = (!b.title.is_empty()).then(|| {
                        text(
                            &b.title,
                            Type {
                                weight: DEMI,
                                ..BODY
                            },
                            ink,
                        )
                    });
                    line = line.kid(
                        row()
                            .h(38.0)
                            .pad_xy(14.0, 0.0)
                            .gap(7.0)
                            .middle()
                            .round(r)
                            .bg(bg)
                            .id(id)
                            .click(press(&b.what, Value::Null))
                            .kids(sign)
                            .kids(words),
                    );
                }
                line
            }
            Piece::Toggle {
                title,
                subtitle,
                on,
                what,
            } => {
                let mut words = col().fill_w().kid(text(title, BODY, c.text).fill_w());
                if !subtitle.is_empty() {
                    words = words.kid(text(subtitle, SMALL, c.text_quiet).fill_w());
                }
                row()
                    .fill_w()
                    .h(48.0)
                    .pad([12.0, 0.0, 4.0, 0.0])
                    .gap(12.0)
                    .middle()
                    .kid(words)
                    .kid(switch(look, ui, id, *on, press(what, json!(!on))))
            }
            Piece::Slider {
                title,
                text: words,
                value,
                what,
            } => {
                let (me, what) = (me.clone(), what.clone());
                let s = Slider {
                    id,
                    value: value.clamp(0.0, 1.0),
                    tint: c.primary,
                    track: 14.0,
                    height: 34.0,
                    mark: None,
                };
                let s = s.build(look, ui, move |v| {
                    act(Do::Press(
                        me.clone(),
                        what.clone(),
                        json!((v * 1000.0).round() / 1000.0),
                    ))
                });
                col()
                    .fill_w()
                    .gap(2.0)
                    .kids((!title.is_empty() || !words.is_empty()).then(|| label(title, words)))
                    .kid(s)
            }
            Piece::Progress {
                title,
                text: words,
                value,
            } => {
                let k = ui.glide(
                    id,
                    value.clamp(0.0, 1.0),
                    Tween::new(500.0, Curve::OutCubic),
                );
                let tint = c.primary;
                let full = move |p: &mut Painter, r: Rect| {
                    p.boxed(
                        Rect::new(r.x, r.y, r.w * k, r.h),
                        [(r.h / 2.0).min(r.w * k / 2.0); 4],
                        tint,
                        None,
                    )
                };
                let line = stack()
                    .fill_w()
                    .h(10.0)
                    .round(5.0)
                    .bg(c.surface_container_highest)
                    .kid(draw(full).fill_w().h(10.0));
                col()
                    .fill_w()
                    .gap(4.0)
                    .kids((!title.is_empty() || !words.is_empty()).then(|| label(title, words)))
                    .kid(line)
            }
            Piece::Image { path, height } => {
                let file = p.program.dir.join(path);
                image(Source::File(file), Fit::Contain)
                    .fill_w()
                    .h(height.clamp(16.0, 480.0))
                    .round(14.0)
            }
        });
    }
    all
}
