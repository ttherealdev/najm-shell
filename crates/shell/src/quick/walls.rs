//! Wallpapers under the clock: a row of them and a field to look for one

use crate::act::Act;
use crate::app::Look;
use crate::theme::{BODY, SMALL};
use crate::wallpaper::strip;
use crate::widgets::input;
use najm_ui::anim::Id;
use najm_ui::el::{El, FieldLook, Ui, col, filler, icon, row, text};
use najm_ui::text::{BOLD, DEMI, Type};

pub fn view(look: &Look, ui: &mut Ui<Act>, id: Id, width: f32) -> El<Act> {
    const CARD: (f32, f32) = (208.0, 120.0);
    let (c, s) = (&look.c, &look.s.walls.strip);
    let chosen = s.focused();
    let name = chosen.map_or("Wallpapers", |w| w.name.as_str());
    let mut head = row().fill_w().gap(10.0).middle().kid(text(name, Type { size: 18.0, weight: BOLD, ..BODY }, c.text).max_w(360.0));
    if let Some(w) = chosen {
        let kind = if w.video { "Animated" } else { "Still" };
        head = head.kid(text(format!("{kind}  ·  {} / {}", s.index + 1, s.items.len()), SMALL, c.text_quiet));
        if w.path == look.s.settings.wallpaper.path {
            let words = text("In use", Type { size: 11.0, weight: DEMI, ..BODY }, c.on_primary_container);
            head = head.kid(row().h(22.0).pad_xy(8.0, 0.0).middle().round(11.0).bg(c.primary_container).kid(words));
        }
    }
    head = head.kid(filler().h(1.0));
    for (key, what) in [("← →", "browse"), ("↵", "set it"), ("Esc", "close")] {
        let key = text(key, Type { size: 11.0, weight: BOLD, ..BODY }, c.text_quiet);
        let key = row().h(20.0).pad_xy(5.0, 0.0).middle().round(6.0).bg(c.surface_container_highest).kid(key);
        head = head.kid(row().gap(5.0).middle().kid(key).kid(text(what, SMALL, c.text_quiet)));
    }

    let strip = strip::view(look, ui, id.with("strip"), s, CARD, (width - 32.0, CARD.1 + 16.0), false);

    let field = id.with("field");
    ui.focus(field);
    let ty = FieldLook { text: BODY, ink: c.text, hint: "Filter: a name, animated, still".into(), hint_ink: c.text_quiet, accent: c.primary };
    let line = input(look, ui, field, &s.words, ty, |t| strip::act(strip::Do::Find(t)));
    let line = row().fill_w().h(44.0).pad([14.0, 0.0, 16.0, 0.0]).gap(10.0).middle().round(22.0).bg(c.surface_container_high).edge(2.0, c.primary.fade(0.5)).kid(icon("search", 20.0, 0.0, c.text_quiet)).kid(line);
    col().fill_w().pad_all(16.0).gap(12.0).kid(head).kid(strip).kid(line)
}
