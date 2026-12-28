use super::{Do, act};
use crate::act::Act;
use crate::app::{Look, Shape};
use crate::controls::{Head, Level, Pick};
use crate::services::audio::{Device, Target};
use crate::services::links;
use crate::theme::{BODY, SMALL};
use najm_ui::anim::Id;
use najm_ui::el::{El, Ui, col, filler, icon, row, space, stack, text};
use najm_ui::text::{BOLD, DEMI, Type};

pub fn power(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let (c, m) = (&look.c, &look.m);
    let sleep = if look.s.settings.idle.lock_before_sleep { "Locks first" } else { "Suspend" };
    let all = [
        ("lock", "lock", "Lock", "Your session stays as it is", Shape::Cookie4Sided),
        ("sleep", "bedtime", "Sleep", sleep, Shape::Cookie6Sided),
        ("logout", "logout", "Log out", "Closes every app", Shape::Clover4Leaf),
        ("reboot", "restart_alt", "Restart", "", Shape::Cookie9Sided),
        ("off", "power_settings_new", "Shut down", "", Shape::SoftBurst),
    ];
    let mut list = col().fill_w().pad_all(14.0).gap(4.0);
    for (key, symbol, label, hint, shape) in all {
        let id = id.with(key);
        let (hot, armed, danger) = (ui.hot(id), look.s.quick.armed == Some(key), matches!(key, "off" | "reboot"));
        let lit = hot || armed;
        let r = ui.glide(id.with("r"), if lit { 26.0 } else { 16.0 }, m.island());
        let bg = if armed { c.error_container } else { c.surface_container_highest.fade(if hot { 1.0 } else { 0.0 }) };
        let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
        let (face, ink) = if armed {
            (c.error, c.surface)
        } else if hot && danger {
            (c.error_container, c.on_error_container)
        } else if hot {
            (c.primary_container, c.on_primary_container)
        } else {
            (c.surface_container_highest, c.text)
        };
        let (face, ink) = (ui.tint(id.with("face"), face, m.fast_ms()), ui.tint(id.with("ink"), ink, m.fast_ms()));
        let turn = ui.glide(id.with("turn"), if hot { 20.0 } else { 0.0 }, m.island());
        let plate = ui.shape(id.with("shape"), if lit { shape } else { Shape::Circle }, 38.0, face, m.island()).turn(turn);
        let mark = stack().sized(38.0, 38.0).centered().kid(plate).kid(icon(symbol, 20.0, if lit { 1.0 } else { 0.0 }, ink));
        let title = if armed { format!("Click again to {}", label.to_lowercase()) } else { label.into() };
        let mut words = col().fill_w().kid(text(title, Type { weight: DEMI, ..BODY }, if armed { c.on_error_container } else { c.text }));
        if !hint.is_empty() && !armed {
            words = words.kid(text(hint, SMALL, c.text_quiet));
        }
        list = list.kid(row().fill_w().h(52.0).pad([8.0, 0.0, 8.0, 0.0]).gap(12.0).middle().round(r).bg(bg).id(id).click(act(Do::Power(key))).kid(mark).kid(words));
    }
    list
}

fn page(look: &Look, ui: &mut Ui<Act>, id: Id, head: Head) -> El<Act> {
    let head = head.build(look, ui, id.with("head"));
    col().fill_w().pad_all(16.0).gap(6.0).kid(head).kid(space(1.0, 4.0))
}
fn note(look: &Look, s: &str) -> El<Act> {
    text(s, BODY, look.c.text_quiet).pad([4.0, 0.0, 0.0, 0.0])
}

pub fn network(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let l = &look.s.links;
    let w = &l.wifi;
    let subtitle = match &w.network {
        _ if !w.there => "No Wi-Fi card".into(),
        Some(n) if look.s.wifi_on() => n.name.clone(),
        _ => look.s.wifi_words(),
    };
    let head = Head {
        icon: if w.on { w.network.as_ref().map_or("wifi_find", |n| n.icon()) } else { "wifi_off" },
        title: "Wi-Fi",
        subtitle,
        switch: w.there.then(|| (look.s.wifi_on(), Act::Link(links::Do::WifiOn(!look.s.wifi_on())))),
        more: Act::OpenPage("wifi"),
    };
    let mut p = page(look, ui, id, head);
    if let Some(e) = &l.wired {
        let speed = if e.speed > 0 { format!("  ·  {} Mb/s", e.speed) } else { String::new() };
        let subtitle = if e.connected {
            format!("{}{speed}", if e.address.is_empty() { &e.interface } else { &e.address })
        } else if e.cable {
            "Cable in, not connected".into()
        } else {
            "No cable".into()
        };
        let trailing = if e.connected { "Connected".into() } else { String::new() };
        let row = Pick { subtitle, active: e.connected, busy: e.busy, trailing, ..Pick::new(id.with("wired"), if e.connected { "lan" } else { "settings_ethernet" }, "Ethernet") };
        // NOTE: Connecting is one press. Cutting the cable off is not something to do by accident.
        p = p.kid(row.build(look, ui, if e.connected { Act::OpenPage("ethernet") } else { Act::Link(links::Do::Wired(true)) }));
    }
    if !w.on || !w.there {
        return p;
    }
    p = p.kid(section(look, "NETWORKS"));
    if w.around.is_empty() {
        p = p.kid(note(look, "Looking for networks…"));
    }
    for n in w.around.iter().take(6) {
        let about = if n.connected { "Connected" } else if n.known { "Saved" } else if n.secured { "Secured" } else { "Open" };
        let to = if n.connected {
            Act::Link(links::Do::LeaveWifi)
        } else if n.secured && !n.known {
            Act::OpenPage("wifi")
        } else {
            Act::Link(links::Do::Join(n.clone()))
        };
        let row = Pick { subtitle: about.into(), active: n.connected, locked: n.secured && !n.connected, ..Pick::new(id.with(("network", &n.name)), n.icon(), &n.name) };
        p = p.kid(row.build(look, ui, to));
    }
    p
}

pub fn bluetooth(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let b = &look.s.links.bluetooth;
    let used: Vec<&str> = b.used().map(|d| d.name.as_str()).collect();
    let subtitle = if !b.there {
        "No adapter".into()
    } else if used.is_empty() || !b.on {
        look.s.blue_words()
    } else {
        used.join(", ")
    };
    let head = Head {
        icon: if !b.on { "bluetooth_disabled" } else if used.is_empty() { "bluetooth" } else { "bluetooth_connected" },
        title: "Bluetooth",
        subtitle,
        switch: b.there.then(|| (look.s.blue_on(), Act::Link(links::Do::BluetoothOn(!look.s.blue_on())))),
        more: Act::OpenPage("bluetooth"),
    };
    let mut p = page(look, ui, id, head);
    for d in b.devices.iter().filter(|_| b.on).take(6) {
        let row = Pick {
            subtitle: look.s.blue_trouble.as_ref().filter(|t| t.0 == d.path).map_or(if d.connected { "Connected" } else { "Paired" }.into(), |t| t.1.clone()),
            active: d.connected,
            trailing: d.battery.filter(|_| d.connected).map_or(String::new(), |b| format!("{b}%")),
            busy: look.s.pairing.contains_key(&d.path),
            ..Pick::new(id.with(("device", &d.path)), d.icon, &d.name)
        };
        p = p.kid(row.build(look, ui, Act::Link(links::Do::Pair(d.path.clone(), !d.connected))));
    }
    if b.on && b.devices.is_empty() {
        p = p.kid(note(look, "No paired devices yet: the arrow above finds new ones"));
    }
    p
}

pub fn keyboard(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let (layouts, at) = (&look.s.settings.keyboard.layouts, look.s.desk.layout_index);
    let name = |l: &serde_json::Value| look.s.layout_name(l);
    let head = Head { icon: "keyboard", title: "Keyboard layout", subtitle: layouts.get(at).map(name).unwrap_or_default(), switch: None, more: Act::OpenPage("keyboard") };
    let mut p = page(look, ui, id, head);
    for (i, l) in layouts.iter().enumerate() {
        let on = i == at;
        let row = Pick {
            active: on,
            trailing: l["layout"].as_str().unwrap_or_default().to_uppercase(),
            ..Pick::new(id.with(("layout", i)), if on { "radio_button_checked" } else { "radio_button_unchecked" }, name(l))
        };
        p = p.kid(row.build(look, ui, Act::UseLayout(i)));
    }
    p
}

fn section(look: &Look, title: &str) -> El<Act> {
    text(title, Type { size: 11.0, weight: BOLD, spacing: 1.2, ..BODY }, look.c.text_quiet).pad([4.0, 0.0, 0.0, 0.0])
}

pub fn sound(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let (a, c) = (&look.s.audio, &look.c);
    let (out, percent) = (a.level(), a.percent());
    let subtitle = if out.muted { "Muted".into() } else { format!("{percent}%{}", if percent > 100 { " · boosted" } else { "" }) };
    let head = Head { icon: a.icon(), title: "Sound", subtitle, switch: None, more: Act::OpenPage("sound") }.build(look, ui, id.with("head"));
    let mut p = col().fill_w().pad_all(16.0).gap(8.0).kid(head);

    let part = |p: El<Act>, ui: &mut Ui<Act>, outputs: bool| -> El<Act> {
        let (title, all, now): (_, &[Device], _) = if outputs { ("OUTPUT", &a.outputs, a.speaker()) } else { ("MICROPHONE", &a.inputs, a.microphone()) };
        let Some(now) = now else { return p };
        let (open, many) = (look.s.quick.devices == Some(outputs), all.len() > 1);
        let key = id.with(title);
        let bg = ui.tint(key.with("bg"), c.surface_container_highest.fade(if ui.hot(key) && many { 1.0 } else { 0.0 }), look.m.fast_ms());
        let mut chip = row().h(24.0).max_w(210.0).pad([8.0, 0.0, 4.0, 0.0]).gap(2.0).middle().round(12.0).bg(bg).id(key).kid(text(&now.name, SMALL, c.text_quiet).max_w(180.0));
        if many {
            chip = chip.kid(icon(if open { "expand_less" } else { "expand_more" }, 16.0, 0.0, c.text_quiet)).click(act(Do::Devices(outputs)));
        }
        let mut p = p.kid(row().fill_w().middle().pad([0.0, if outputs { 0.0 } else { 6.0 }, 0.0, 0.0]).kid(section(look, title)).kid(filler()).kid(chip));
        let level = now.level;
        let (icon, label, max, tint, target) = if outputs {
            (a.icon(), if percent > 100 { "Boosted" } else { "Volume" }, look.s.settings.sound.max_volume as f32 / 100.0, c.primary, Target::Speaker)
        } else {
            (if level.muted { "mic_off" } else { "mic" }, "Input", 1.0, c.tertiary, Target::Microphone)
        };
        let l = Level { id: key.with("level"), icon, image: None, label: label.into(), value: level.volume, max, muted: level.muted, tint };
        p = p.kid(l.build(look, ui, Act::Mute(target.clone(), !level.muted), move |v| Act::Volume(target.clone(), v)));
        for d in all.iter().filter(|_| open) {
            let pick = Pick { active: d.key == now.key, height: 40.0, ..Pick::new(key.with(&d.key), d.icon, &d.name) };
            p = p.kid(pick.build(look, ui, Act::UseDevice(outputs, d.key.clone())));
        }
        p
    };
    p = part(p, ui, true);
    p = part(p, ui, false);

    let mut line = row().fill_w().middle().gap(8.0).pad([0.0, 6.0, 0.0, 0.0]).kid(section(look, "APPS"));
    if a.apps.is_empty() {
        line = line.kid(text("nothing playing", SMALL, c.text_quiet.fade(0.7)));
    }
    p = p.kid(line);
    for app in &a.apps {
        let (level, many) = (app.level(), app.streams.len());
        let l = Level {
            id: id.with(("app", &app.name)),
            icon: "graphic_eq",
            image: app.icons.iter().find_map(|i| look.s.icons.find(i)),
            label: if many > 1 { format!("{}  ·  {many} streams", app.name) } else { app.name.clone() },
            value: level.volume,
            max: 1.0,
            muted: level.muted,
            tint: c.secondary,
        };
        let target = Target::App(app.name.clone());
        p = p.kid(l.build(look, ui, Act::Mute(target.clone(), !level.muted), move |v| Act::Volume(target.clone(), v)));
    }
    p
}
