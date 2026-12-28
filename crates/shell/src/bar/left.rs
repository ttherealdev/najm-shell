use super::workspaces;
use crate::act::Act;
use crate::app::Look;
use crate::services::hypr;
use crate::theme::{BODY, SMALL};
use crate::widgets::BarButton;
use crate::winmenu;
use najm_ui::anim::Id;
use najm_ui::el::{El, Ui, icon, row, space, text, vector};
use najm_ui::text::{BOLD, DEMI, Type};

const LOGO: &str = "M30.51 51.09L54.88 93.29L43.68 93.40L37.18 82.06L30.63 93.34L25.06 93.34L22.21 88.41L31.55 72.37L24.92 60.84Z \
M39.31 33.67L14.94 75.87L9.26 66.23L15.82 54.92L2.78 54.89L0 50.07L2.84 45.14L21.40 45.20L28.08 33.70Z \
M58.80 32.58L10.07 32.58L15.57 22.83L28.65 22.86L22.15 11.55L24.94 6.73L30.63 6.73L39.86 22.84L53.16 22.86Z \
M69.49 48.91L45.12 6.71L56.32 6.60L62.82 17.94L69.37 6.66L74.94 6.66L77.79 11.59L68.45 27.63L75.08 39.16Z \
M60.69 66.33L85.06 24.13L90.74 33.77L84.18 45.08L97.22 45.11L100 49.93L97.16 54.86L78.60 54.80L71.92 66.30Z \
M41.20 67.42L89.93 67.42L84.43 77.17L71.35 77.14L77.85 88.45L75.06 93.27L69.37 93.27L60.14 77.16L46.84 77.14Z";

pub fn kids(look: &Look, ui: &mut Ui<Act>, output: Option<&hypr::Output>) -> Vec<El<Act>> {
    let (b, c) = (&look.s.settings.bar, &look.c);
    let mut kids = vec![];
    if b.show_logo {
        let logo = vector(LOGO, 100.0, 18.0, c.primary);
        kids.push(BarButton { content: vec![logo], ..BarButton::new(look, Id::new("logo")) }.build(look, ui).click(Act::Launcher(crate::launcher::Do::Toggle)));
    }
    kids.push(workspaces::track(look, ui, output));
    if let Some(w) = look.s.desk.window.as_ref().filter(|w| b.show_title && !w.app.is_empty()) {
        let id = Id::new(("title", &w.app));
        let seen = ui.glide_in(id, 0.2, 1.0, look.m.fast());
        // NOTE: What is left before the clock, whatever a long name or many workspaces have taken.
        let name = ui.text_width(&w.app, &Type { weight: DEMI, ..BODY });
        let from = ui.place(Id::new("title")).map_or(0.0, |r| r.x);
        let left = ui.place(super::Island::Center.id()).map_or(f32::MAX, |r| r.x - from - name - 44.0);
        let title = text(&w.title, BODY, c.text_quiet).max_w((b.title_width as f32).min(left).max(1.0)).opacity(if left > 24.0 { 1.0 } else { 0.0 });
        kids.push(space(4.0, 1.0));
        let line = row().h(look.m.height).gap(7.0).middle().pad([0.0, 0.0, 8.0, 0.0]).opacity(seen).id(Id::new("title")).click(Act::WinMenu(winmenu::Do::Toggle));
        kids.push(line.kid(text(&w.app, Type { weight: DEMI, ..BODY }, c.text)).kid(title));
    }
    let hidden = look.s.desk.hidden.len();
    if hidden > 0 {
        let id = Id::new("hidden");
        let bg = ui.tint(id.with("bg"), if ui.hot(id) { c.secondary_container } else { c.surface_container_high }, look.m.fast_ms());
        let pill = row().h(24.0).pad_xy(7.0, 0.0).gap(4.0).middle().round(12.0).bg(bg).id(id).click(Act::WinMenu(winmenu::Do::Toggle));
        kids.push(pill.kid(icon("visibility_off", 14.0, 0.0, c.text_quiet)).kid(text(hidden.to_string(), Type { weight: BOLD, ..SMALL }, c.text)));
        kids.push(space(4.0, 1.0));
    }
    kids
}
