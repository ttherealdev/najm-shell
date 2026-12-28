use crate::act::Act;
use crate::app::Look;
use crate::clock;
use crate::quick::{self, Page, clocks};
use crate::services::weather;
use crate::theme::BODY;
use crate::widgets::BarButton;
use najm_ui::anim::Id;
use najm_ui::el::{El, Ui, stack, text};
use najm_ui::text::{DEMI, Type};

pub fn kids(look: &Look, ui: &mut Ui<Act>) -> Vec<El<Act>> {
    let (r, c, now) = (&look.s.settings.region, &look.c, &look.s.now);
    let hours = if r.clock24 { "HH:mm" } else { "h:mm" };
    let pattern = format!("{hours}{}{}", if r.seconds { ":ss" } else { "" }, if r.clock24 { "" } else { " AP" });
    let mut content = vec![text(clock::format(now, &pattern), Type { weight: DEMI, tabular: true, ..BODY }, c.text)];
    if r.show_date {
        let date = if r.date_format.is_empty() { "ddd d MMM" } else { &r.date_format };
        content.push(stack().sized(3.0, 3.0).round(1.5).bg(c.outline));
        content.push(text(clock::format(now, date), BODY, c.text_quiet));
    }
    if r.clocks_in_bar {
        for zone in r.clocks.iter().take(2) {
            let Some(t) = clocks::there(now, zone) else { continue };
            content.push(stack().sized(3.0, 3.0).round(1.5).bg(c.outline));
            content.push(text(clocks::city(zone), BODY, c.text_quiet));
            content.push(text(clock::format(&t, clocks::hours(look)), Type { weight: DEMI, tabular: true, ..BODY }, c.text));
        }
    }
    let unread = look.s.notifs.unread() > 0;
    let bell = BarButton { icon: Some("notifications"), fill: if unread { 1.0 } else { 0.0 }, badge: unread, ..BarButton::new(look, Id::new("bell")) };
    let press = |p| Act::Quick(quick::Do::Press(p));
    let open = look.s.quick.shown();
    let mut all: Vec<El<Act>> = crate::player::chip(look, ui).into_iter().collect();
    all.extend([
        BarButton { content, active: open == Some(Page::Calendar), ..BarButton::new(look, Id::new("clock")) }.build(look, ui).click(press(Page::Calendar)),
    ]);
    if let Some(w) = look.s.weather.as_ref().and_then(|w| w.now()).filter(|_| look.s.settings.weather.in_bar) {
        let b = BarButton { icon: Some(weather::icon(&w.icon)), label: format!("{}°", w.temp.round()), active: open == Some(Page::Weather), ..BarButton::new(look, Id::new("weather")) };
        all.push(b.build(look, ui).click(press(Page::Weather)));
    }
    all.push(bell.build(look, ui).click(Act::Notif(crate::notifs::Do::Toggle)));
    all
}
