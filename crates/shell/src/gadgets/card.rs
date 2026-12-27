use super::art::{icon_of, picture};
use super::{Do, Item, act};
use crate::act::Act;
use crate::app::Look;
use crate::services::system::bytes;
use crate::theme::{BODY, SMALL};
use najm_core::devices::Kind;
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{El, Side, Ui, col, draw, icon, row, stack, text};
use najm_ui::paint::Rect;
use najm_ui::text::{BOLD, DEMI, MEDIUM, Type};

pub const WIDE: f32 = 292.0;

fn name(i: &Item) -> String {
    let label = i.d.drive.as_ref().map(|v| v.label.clone()).filter(|l| !l.is_empty());
    label.unwrap_or(i.d.name.clone())
}
// NOTE: The one thing about it that matters now.
fn says(i: &Item) -> String {
    let d = &i.d;
    match d.kind {
        Kind::Phone if i.wireless => "Connected by Bluetooth".into(),
        Kind::Phone if d.files => "Its files are ready".into(),
        Kind::Phone if d.internet => "Sharing its internet".into(),
        Kind::Phone => "Charging".into(),
        Kind::Drive => {
            let v = d.drive.clone().unwrap_or_default();
            match v.used {
                Some(used) => format!("{} free of {}", bytes(v.bytes.saturating_sub(used) as f64), bytes(v.bytes as f64)),
                None if v.volume.is_empty() => "Nothing readable on it".into(),
                None => format!("{} · safe to unplug", bytes(v.bytes as f64)),
            }
        }
        _ => match (d.battery, d.charging) {
            (Some(b), true) if b >= 100 => "Fully charged".into(),
            (Some(b), true) => format!("{b}% · charging"),
            (Some(b), false) => format!("{b}% battery"),
            _ if d.kind == Kind::Gamepad => "Ready to play".into(),
            _ => "Connected".into(),
        },
    }
}

pub fn card(look: &Look, ui: &mut Ui<Act>, id: Id, all: &[Item], i: &Item) -> El<Act> {
    let (c, g, d) = (&look.c, &look.s.gadgets, &i.d);
    let (top, low) = (c.primary_container, c.surface_container);
    let back = draw(move |p, r: Rect| p.gradient_down(r, 24.0, top, low)).fill_w().fill_h();

    let mut page = col().w(WIDE).fill_h().pad([16.0, 14.0, 16.0, 16.0]).gap(4.0).middle();
    if all.len() > 1 {
        page = page.kid(switcher(look, ui, id, all, i));
    }
    let key = id.with(("picture", &i.key));
    let come = ui.glide_in(key, 0.0, 1.0, look.m.island());
    let fits = match d.kind {
        Kind::Gamepad => 0.86,
        Kind::Phone if d.tablet => 0.92,
        _ => 1.0,
    };
    let art = picture(look, ui, key, i, &g.pad).scale(fits * (0.86 + 0.14 * come)).opacity(come.clamp(0.0, 1.0));
    page = page.kid(stack().fill_w().fill_h().centered().kid(art));

    page = page.kid(text(name(i), Type { size: 19.0, weight: BOLD, centered: true, ..BODY }, c.text).w(WIDE - 32.0));
    let said = g.trouble.clone().map_or((says(i), c.text_quiet), |t| (t, c.error));
    page = page.kid(text(said.0, Type { lines: 3, weight: MEDIUM, centered: true, ..SMALL }, said.1).w(WIDE - 40.0));

    let full = match (d.battery, d.drive.as_ref().and_then(|v| Some(v.used? as f32 / v.bytes.max(1) as f32))) {
        (Some(b), _) => Some((b as f32 / 100.0, b <= 15 && !d.charging)),
        (None, Some(used)) => Some((used, used > 0.9)),
        _ => None,
    };
    if let Some((full, bad)) = full {
        let k = ui.glide(id.with(("level", &i.key)), full, Tween::new(700.0, Curve::OutCubic));
        let (rest, tint) = (c.text.alpha(0.12), if bad { c.error } else { c.primary });
        let bar = draw(move |p, r: Rect| {
            p.boxed(r, [r.h / 2.0; 4], rest, None);
            p.boxed(Rect::new(r.x, r.y, (r.w * k).max(r.h), r.h), [r.h / 2.0; 4], tint, None);
        });
        page = page.kid(row().fill_w().pad([20.0, 8.0, 20.0, 2.0]).kid(bar.fill_w().h(7.0)));
    }
    let hint = match d.kind {
        Kind::Phone if !i.wireless && !d.files => Some("For its files, choose File transfer on it"),
        Kind::Gamepad if d.pad.is_some() => Some("Press a button: the picture answers"),
        _ => None,
    };
    page = page.kids(hint.filter(|_| g.trouble.is_none()).map(|h| text(h, Type { size: 11.0, lines: 2, centered: true, ..BODY }, c.text_quiet.fade(0.8)).w(WIDE - 40.0)));
    page = page.kids(buttons(look, ui, id, i));

    stack().w(WIDE).fill_h().round(24.0).clip().kid(back).kid(page)
}

fn switcher(look: &Look, ui: &mut Ui<Act>, id: Id, all: &[Item], now: &Item) -> El<Act> {
    let c = &look.c;
    let mut line = row().h(40.0).pad_xy(4.0, 0.0).gap(2.0).middle().round(20.0).bg(c.surface.alpha(0.30));
    for i in all.iter().take(6) {
        let (id, on) = (id.with(("item", &i.key)), i.key == now.key);
        let bg = ui.tint(id.with("bg"), if on { c.primary } else { c.primary.fade(if ui.hot(id) { 0.25 } else { 0.0 }) }, look.m.fast_ms());
        let sign = if i.d.tablet { "tablet_android" } else { icon_of(i.d.kind) };
        line = line.kid(stack().sized(if on { 44.0 } else { 34.0 }, 32.0).round(16.0).bg(bg).centered().soft(id, look.m.island()).id(id).click(act(Do::Pick(i.key.clone()))).kid(icon(sign, 18.0, if on { 1.0 } else { 0.0 }, if on { c.on_primary } else { c.on_primary_container })));
    }
    line
}

fn buttons(look: &Look, ui: &mut Ui<Act>, id: Id, i: &Item) -> Option<El<Act>> {
    let (c, g, d) = (&look.c, &look.s.gadgets, &i.d);
    let mut all: Vec<(&str, &'static str, bool, Act)> = vec![];
    let busy = |what: &str, or: &'static str, name: &'static str| if g.busy == Some(what) { or } else { name };
    if d.kind == Kind::Drive && d.drive.as_ref().is_some_and(|v| !v.volume.is_empty()) || d.kind == Kind::Phone && d.files {
        all.push((busy("open", "Opening…", "Open"), "folder_open", true, act(Do::Run("open"))));
    }
    if d.kind == Kind::Drive {
        all.push((busy("eject", "Ejecting…", "Eject"), "eject", false, act(Do::Run("eject"))));
    }
    if d.kind == Kind::Phone && look.s.settings.plugins.tablet {
        all.push(("As a screen", "screenshot_monitor", false, Act::OpenPage("tablet")));
    }
    if i.wireless {
        all.push(("Bluetooth", "bluetooth", false, Act::OpenPage("bluetooth")));
    }
    if all.is_empty() {
        return None;
    }
    let mut line = row().fill_w().pad([0.0, 10.0, 0.0, 0.0]).gap(8.0);
    for (words, sign, main, to) in all {
        let id = id.with(("do", sign));
        let (bg, ink) = if main { (c.primary, c.on_primary) } else { (c.secondary_container, c.on_secondary_container) };
        let bg = ui.tint(id.with("bg"), if ui.hot(id) { bg.mix(ink, 0.12) } else { bg }, look.m.fast_ms());
        let r = ui.glide(id.with("r"), if ui.held(id) { 12.0 } else { 21.0 }, look.m.fast());
        line = line.kid(row().fill_w().h(42.0).gap(7.0).middle().along(Side::Center).round(r).bg(bg).id(id).click(to).kid(icon(sign, 18.0, 1.0, ink)).kid(text(words, Type { weight: DEMI, ..BODY }, ink)));
    }
    Some(line)
}
