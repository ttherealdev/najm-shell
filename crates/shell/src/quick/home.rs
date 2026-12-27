//! Quick settings: the power profile, shortcuts, the tiles and the brightness


use crate::act::Act;
use crate::app::Look;
use crate::controls::{Level, Tile, pairs};
use crate::services::{links, tablet};
use crate::theme::BODY;
use najm_ui::anim::Id;
use najm_ui::el::{El, Ui, col, filler, icon, row, stack, text};
use najm_ui::text::{BOLD, DEMI, Type};

pub fn view(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    col().fill_w().pad_all(16.0).gap(10.0).kid(top(look, ui, id.with("top"))).kid(tiles(look, ui, id)).kid(brightness(look, ui, id))
}

fn top(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let (s, c, m) = (look.s, &look.c, &look.m);
    let mut bar = row().fill_w().h(44.0).gap(6.0).middle();
    let links = &s.links;

    if links.profiles.is_empty() {
        bar = bar.kid(filler());
    } else {
        let all = [("power-saver", "Saver", "energy_savings_leaf"), ("balanced", "Balanced", "balance"), ("performance", "Performance", "bolt")];
        let there: Vec<_> = all.into_iter().filter(|p| links.profiles.iter().any(|l| l == p.0)).collect();
        // The chosen one takes the room the others leave
        let track = ui.place(id.with("profiles")).map_or(200.0, |r| r.w);
        let wide = (track - 8.0 - (there.len() as f32 - 1.0) * 42.0).max(40.0);
        let mut group = row().fill_w().h(44.0).pad_xy(4.0, 0.0).gap(2.0).middle().round(22.0).bg(c.surface_container_high).id(id.with("profiles"));
        for (key, name, symbol) in there {
            let (id, on) = (id.with(key), links.profile == key);
            let w = ui.glide(id.with("w"), if on { wide } else { 40.0 }, m.island());
            let bg = if on { c.primary } else { c.surface_container_highest.fade(if ui.hot(id) { 1.0 } else { 0.0 }) };
            let bg = ui.tint(id.with("bg"), bg, m.medium_ms());
            let x = ui.glide(id.with("x"), if on { 12.0 } else { 10.5 }, m.island());
            // with a battery beside it there may be no room for its name
            let seen = ui.glide(id.with("name"), if on && wide > 60.0 { 1.0 } else { 0.0 }, m.fast());
            let label = text(name, Type { weight: BOLD, ..BODY }, c.on_primary).max_w((w - 50.0).max(0.0)).opacity(seen);
            let symbol = icon(symbol, 19.0, if on { 1.0 } else { 0.0 }, if on { c.on_primary } else { c.text_quiet });
            let e = stack().sized(w, 36.0).round(18.0).bg(bg).clip().id(id).click(Act::Link(links::Do::Profile(key.into())));
            group = group.kid(e.kid(symbol.float((0.0, 0.5), (x, 0.0))).kid(label.float((0.0, 0.5), (38.0, 0.0))));
        }
        bar = bar.kid(group);
    }

    if let Some(b) = links.battery {
        let low = b.percent <= 15 && !b.charging;
        let ink = if low { c.error } else if b.charging { c.primary } else { c.text };
        let chip = row().h(36.0).pad_xy(10.0, 0.0).gap(4.0).middle().round(18.0).bg(if low { c.error_container } else { c.surface_container_high });
        bar = bar.kid(chip.kid(icon(b.icon(), 18.0, 1.0, ink)).kid(text(format!("{}%", b.percent), Type { weight: BOLD, ..BODY }, c.text)));
    }

    let go = [("monitor_heart", "System monitor", Act::Open("monitor")), ("wallpaper", "Wallpapers", Act::Open("gallery")), ("settings", "Settings", Act::Open("settings"))];
    for (symbol, name, to) in go {
        let id = id.with(name);
        let hot = ui.hot(id);
        let size = ui.glide(id.with("size"), if hot { 40.0 } else { 36.0 }, m.fast());
        let press = ui.glide(id.with("press"), if ui.held(id) { 0.88 } else { 1.0 }, m.fast());
        let bg = ui.tint(id.with("bg"), if hot { c.secondary_container } else { c.surface_container_high }, m.fast_ms());
        let ink = if hot { c.on_secondary_container } else { c.text_quiet };
        let face = stack().sized(size, size).round(size / 2.0).bg(bg).scale(press).centered().kid(icon(symbol, 19.0, if hot { 1.0 } else { 0.0 }, ink));
        bar = bar.kid(stack().sized(40.0, 44.0).centered().id(id).click(to).kid(face));
    }
    bar
}

/// The names of the shortcuts, over everything else on the page
fn tips(look: &Look, ui: &mut Ui<Act>, id: Id) -> Vec<El<Act>> {
    let mut out = vec![];
    for name in ["System monitor", "Wallpapers", "Settings"] {
        let id = id.with("top").with(name);
        let seen = ui.glide(id.with("tip"), if ui.hot(id) { 1.0 } else { 0.0 }, look.m.fast());
        let (Some(at), Some(panel)) = (ui.place(id), ui.place(Id::new("quick"))) else { continue };
        if seen > 0.0 {
            let ty = Type { size: 11.0, weight: DEMI, ..BODY };
            let w = ui.text_width(name, &ty) + 14.0;
            let x = (at.x + at.w / 2.0 - w / 2.0 - panel.x).min(panel.w - w - 8.0);
            let tip = row().sized(w, 22.0).centered().round(11.0).bg(look.c.text).opacity(seen).kid(text(name, ty, look.c.surface));
            out.push(tip.float((0.0, 0.0), (x, at.bottom() + 4.0 - panel.y)));
        }
    }
    out
}

fn tiles(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let s = look.s;
    let (links, conf) = (&s.links, &s.settings);
    let more = |page: &'static str| Some(Act::OpenPage(page));
    let mut all: Vec<Tile> = vec![];
    let mut add = |key: &str, icon, title: &str, subtitle: String, active, toggle, more| {
        all.push(Tile { id: id.with(key), icon, title: title.into(), subtitle, active, toggle, more });
    };

    let w = &links.wifi;
    let about = match &w.network {
        _ if !w.there => "No Wi-Fi card".into(),
        _ if !w.on => if links.wired_up() { "Off · on Ethernet" } else { "Off" }.into(),
        Some(n) => n.name.clone(),
        None => "Not connected".into(),
    };
    let symbol = if w.on { w.network.as_ref().map_or("wifi", |n| n.icon()) } else { "wifi_off" };
    add("wifi", symbol, "Wi-Fi", about, w.on, Act::Link(links::Do::WifiOn(!w.on)), more("connections"));

    let b = &links.bluetooth;
    let used = b.used().next();
    let about = match used {
        _ if !b.there => "No adapter".into(),
        _ if !b.on => "Off".into(),
        Some(d) => d.name.clone(),
        None => "On".into(),
    };
    let symbol = if !b.on { "bluetooth_disabled" } else if used.is_some() { "bluetooth_connected" } else { "bluetooth" };
    add("bluetooth", symbol, "Bluetooth", about, b.on, Act::Link(links::Do::BluetoothOn(!b.on)), more("connections"));

    let awake = conf.idle.caffeine;
    let about = match conf.idle.sleep_after {
        _ if awake => "On · staying awake".into(),
        0 => "Off".into(),
        m => format!("Sleep in {m} min"),
    };
    add("caffeine", "coffee", "Caffeine", about, awake, Act::ToggleCaffeine, more("power"));

    if conf.plugins.night {
        let now = s.warmth();
        let on = now.amount > 0.0;
        let about = now.label(&conf.night, s.night_force) + &if on { format!(" · {} K", now.kelvin) } else { String::new() };
        add("night", "nightlight", "Night light", about, on, Act::ToggleNight, more("night"));
    }

    let about = if s.game_mode { "No animations, blur or gaps" } else { "Off" };
    add("game", if s.game_mode { "sports_esports" } else { "videogame_asset" }, "Game mode", about.into(), s.game_mode, Act::ToggleGame, None);

    if conf.plugins.tablet {
        let on = s.desk.output(tablet::OUTPUT).is_some();
        let about = if s.tablet_busy {
            "…"
        } else if !s.tablet_error.is_empty() {
            &s.tablet_error
        } else if on {
            "On · open Moonlight"
        } else {
            "Second screen · off"
        };
        add("tablet", "tablet_android", "Tablet", about.into(), on, Act::ToggleTablet, more("tablet"));
    }

    let film = look.s.capture.film.as_ref();
    let about = film.map_or("Region, window or screen".into(), |f| format!("{}{} · click to save", if f.paused { "Paused · " } else { "" }, f.clock()));
    let (sign, title) = if film.is_some() { ("stop_circle", "Recording") } else { ("screen_record", "Record") };
    all.push(Tile { id: id.with("record"), icon: sign, title: title.into(), subtitle: about, active: film.is_some(), toggle: Act::Capture(crate::capture::Do::Toggle), more: None });
    all.push(Tile { id: id.with("lock"), icon: "lock", title: "Lock".into(), subtitle: "Lock now".into(), active: false, toggle: Act::Power("lock"), more: None });
    all.extend(s.plugins.tiles(id));
    let tiles = all.into_iter().map(|t| t.build(look, ui)).collect();
    let tips = tips(look, ui, id);
    pairs(8.0, tiles).kids(tips)
}

fn brightness(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let s = look.s;
    let output = s.desk.outputs.iter().find(|o| o.focused).map_or("", |o| o.name.as_str());
    let method = s.lamps.method(&s.settings.display, output);
    let level = s.lamps.level(&s.settings.display, output);
    let icon = if level < 0.34 { "brightness_low" } else if level < 0.67 { "brightness_medium" } else { "brightness_high" };
    let l = Level {
        id: id.with("brightness"),
        icon,
        image: None,
        label: format!("{output}  ·  {}", method.name()),
        value: level,
        max: 1.0,
        muted: false,
        tint: look.c.primary,
    };
    l.build(look, ui, Act::Brightness(if level < 0.99 { 1.0 } else { 0.5 }), |v| Act::Brightness(v.max(0.05)))
}

