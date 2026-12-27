use crate::act::Act;
use crate::app::Look;
use crate::quick::{Do, Page};
use crate::widgets::BarButton;
use najm_ui::anim::Id;
use najm_ui::el::{El, Ui, row};

pub fn kids(look: &Look, ui: &mut Ui<Act>) -> Vec<El<Act>> {
    let (s, c) = (look.s, &look.c);
    let (b, links, audio) = (&s.settings.bar, &s.links, &s.audio);
    let open = s.quick.shown();
    let mut kids = vec![];
    if let Some(f) = &look.s.capture.film {
        let id = Id::new("film");
        let label = format!("{}{}", if f.paused { "Paused " } else { "" }, f.clock());
        let b = BarButton { icon: Some("fiber_manual_record"), tint: look.c.error, label, ..BarButton::new(look, id) }.build(look, ui);
        kids.push(b.click(Act::Capture(crate::capture::Do::Stop)).right_click(Act::Capture(crate::capture::Do::Pause)));
    } else if look.s.replays() {
        kids.push(BarButton { icon: Some("replay"), tint: look.c.error, ..BarButton::new(look, Id::new("replay")) }.build(look, ui).click(Act::SaveReplay));
    }
    let button = |name: &str| BarButton::new(look, Id::new(name));
    // Every button shows its page while the pointer is on it; a click keeps it
    let over = |e: El<Act>, page| e.enter(Act::Quick(Do::Over(page)));
    let shows = |e: El<Act>, page| over(e, page).click(Act::Quick(Do::Press(page)));

    kids.extend(super::tray::view(look, ui));
    let mut on = vec![];
    if b.indicators && s.settings.idle.caffeine {
        on.push(BarButton { icon: Some("coffee"), tint: c.primary, ..button("coffee") }.build(look, ui).click(Act::ToggleCaffeine));
    }
    if b.indicators && s.game_mode {
        on.push(BarButton { icon: Some("sports_esports"), tint: c.primary, ..button("game") }.build(look, ui).click(Act::ToggleGame));
    }
    if !on.is_empty() {
        kids.push(row().middle().kids(on.into_iter().map(|e| over(e, Page::Quick))));
    }
    if s.settings.keyboard.show_layout && s.settings.keyboard.layouts.len() > 1 {
        let label = s.desk.layout_short(&s.settings.keyboard.layouts);
        kids.push(over(BarButton { label, ..button("layout") }.build(look, ui), Page::Keys).click(Act::NextLayout));
    }

    let online = links.wired_up() || links.wifi.network.is_some();
    let net = BarButton { icon: Some(links.icon()), tint: if online { c.text } else { c.text_quiet }, active: open == Some(Page::Net), ..button("net") };
    kids.extend(crate::plugins::bar(look, ui));
    let mut group = vec![shows(net.build(look, ui), Page::Net)];
    if links.bluetooth.on {
        let icon = if links.bluetooth.used().next().is_some() { "bluetooth_connected" } else { "bluetooth" };
        let bluetooth = BarButton { icon: Some(icon), active: open == Some(Page::Bluetooth), ..button("bluetooth") };
        group.push(shows(bluetooth.build(look, ui), Page::Bluetooth));
    }
    let muted = audio.level().muted;
    let label = if muted || !b.show_labels { String::new() } else { format!("{}%", audio.percent()) };
    let step = s.settings.sound.scroll_step as i32;
    let sound = BarButton { icon: Some(audio.icon()), label, tint: if muted { c.error } else { c.text }, active: open == Some(Page::Sound), ..button("sound") };
    group.push(shows(sound.build(look, ui), Page::Sound).scroll(move |steps| Act::VolumeBy(if steps > 0.0 { step } else { -step })));
    if let Some(p) = links.battery {
        let tint = if p.percent <= 15 && !p.charging { c.error } else if p.charging { c.primary } else { c.text };
        let label = if b.show_labels { format!("{}%", p.percent) } else { String::new() };
        let battery = BarButton { icon: Some(p.icon()), label, tint, active: open == Some(Page::Quick), ..button("battery") };
        group.push(shows(battery.build(look, ui), Page::Quick));
    }
    kids.push(row().gap(b.right_gap as f32).middle().kids(group));

    let gear = Id::new("gear");
    let fill = if ui.hot(gear) { 1.0 } else { 0.0 };
    kids.push(over(BarButton { icon: Some("settings"), fill, ..BarButton::new(look, gear) }.build(look, ui), Page::Quick).click(Act::Open("settings")));
    let power = Id::new("power");
    let tint = if ui.hot(power) { c.error } else { c.text };
    kids.push(shows(BarButton { icon: Some("power_settings_new"), tint, active: open == Some(Page::Power), ..BarButton::new(look, power) }.build(look, ui), Page::Power));
    kids
}
