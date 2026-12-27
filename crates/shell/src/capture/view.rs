//! What choosing looks like: `modules/capture/CaptureOverlay.qml`

use super::{Capture, Do, Spot, act, ratio};
use crate::act::Act;
use crate::app::{Look, Shape};
use crate::theme::{BODY, SMALL};
use crate::widgets::IconButton;
use najm_ui::anim::Id;
use najm_ui::el::{El, Side, Ui, cut, icon, image, row, space, stack, text};
use najm_ui::images::{Fit, Source};
use najm_ui::paint::Color;
use najm_ui::text::{BOLD, DEMI, Type};
use serde_json::{Map, Value, json};

fn set(section: &'static str, name: &str, v: Value) -> Act {
    Act::Set(section, Map::from_iter([(name.to_string(), v)]).into())
}
fn next<T: PartialEq + Copy>(all: &[T], now: T) -> T {
    all[all.iter().position(|a| *a == now).map_or(0, |i| (i + 1) % all.len())]
}

pub fn view(look: &Look, ui: &mut Ui<Act>, s: &Capture) -> El<Act> {
    let (c, m, id, conf) = (&look.c, &look.m, Id::new("capture"), &look.s.settings.shot);
    let size = ui.size;
    let t = ui.glide_in(id.with("t"), 0.0, 1.0, m.island());
    let (area, held) = (id.with("area"), s.hold.is_some());
    let at = ui.pointer_in(area).filter(|_| !ui.hot(id.with("bar")));
    let window = at.filter(|_| conf.mode == "window").and_then(|(x, y)| s.scene.windows.iter().find(|w| w.0.has(x, y)));
    let whole = Spot { w: size.0, h: size.1, ..Spot::default() };
    let pick = match conf.mode.as_str() {
        "screen" => Some(whole),
        "window" => window.map(|w| w.0),
        _ => s.chosen,
    };

    let mut all = stack().sized(size.0, size.1).bg(if s.still.is_some() { Color::BLACK } else { Color::CLEAR });
    if let Some(f) = &s.still {
        all = all.kid(image(Source::File(f.clone()), Fit::Cover).sized(size.0, size.1));
    }
    let mut ground = stack().sized(size.0, size.1).id(area);
    ground = if conf.mode == "region" {
        ground.drag(move |x, y| act(Do::Drag(x * size.0, y * size.1))).dropped(|_, _| act(Do::Drop))
    } else {
        ground.click(act(Do::Take(pick)))
    };

    // Everything but the hole is dark
    let dim = Color::BLACK.alpha(0.5 * t.min(1.0));
    let h = pick.unwrap_or_default();
    let mut edge = |name, v: f32| if conf.mode == "window" { ui.glide(id.with(name), v, m.emphasized()) } else { v };
    let (x0, y0, x1, y1) = (edge("x0", h.x), edge("y0", h.y), edge("x1", h.x + h.w), edge("y1", h.y + h.h));
    let dark = |x: f32, y: f32, w: f32, h: f32| space(w.max(0.0), h.max(0.0)).bg(dim).float((0.0, 0.0), (x, y));
    if x1 - x0 < 1.0 || y1 - y0 < 1.0 {
        ground = ground.kid(dark(0.0, 0.0, size.0, size.1));
    } else {
        ground = ground.kid(dark(0.0, 0.0, size.0, y0)).kid(dark(0.0, y1, size.0, size.1 - y1)).kid(dark(0.0, y0, x0, y1 - y0)).kid(dark(x1, y0, size.0 - x1, y1 - y0));
    }
    let tone = ui.tint(id.with("tone"), if s.video { c.error } else { c.primary }, m.medium_ms());
    if let Some(p) = pick.filter(|_| conf.mode != "screen") {
        if conf.mode == "region" {
            let thin = c.text.alpha(0.25);
            for i in [1.0, 2.0] {
                ground = ground.kid(space(1.0, p.h).bg(thin).float((0.0, 0.0), (p.x + p.w * i / 3.0, p.y)));
                ground = ground.kid(space(p.w, 1.0).bg(thin).float((0.0, 0.0), (p.x, p.y + p.h * i / 3.0)));
            }
        }
        let round = if conf.mode == "window" { 10.0 } else { 2.0 };
        ground = ground.kid(space(x1 - x0 + 4.0, y1 - y0 + 4.0).round(round).edge(2.0, tone).float((0.0, 0.0), (x0 - 2.0, y0 - 2.0)));
        let k = s.scene.scale;
        let mut words = format!("{:.0} × {:.0}", (x1 - x0) * k, (y1 - y0) * k);
        if conf.mode == "region" && ratio(&conf.ratio) > 0.0 {
            words += &format!("  ·  {}", conf.ratio);
        }
        words += &window.map_or(String::new(), |w| format!("  ·  {}", w.1));
        let (bg, ink) = if s.video { (c.error_container, c.on_error_container) } else { (c.primary, c.on_primary) };
        let (bx, by) = if y0 < 48.0 { (x0 + 10.0, y0 + 10.0) } else { (x0, y0 - 40.0) };
        let badge = row().h(30.0).pad_xy(10.0, 0.0).middle().round(15.0).bg(bg).kid(text(words, Type { weight: DEMI, ..SMALL }, ink).max_w(420.0));
        ground = ground.kid(badge.float((0.0, 0.0), (bx.max(8.0), by)));
        if conf.mode == "region" {
            for (x, y) in [(p.x, p.y), (p.x + p.w, p.y), (p.x, p.y + p.h), (p.x + p.w, p.y + p.h)] {
                let near = at.is_some_and(|a| (a.0 - x).abs() < super::CORNER && (a.1 - y).abs() < super::CORNER);
                let d = ui.glide(id.with(("corner", x > p.x, y > p.y)), if near { 20.0 } else { 14.0 }, m.island());
                ground = ground.kid(space(d, d).round(d / 2.0).bg(c.primary).edge(3.0, c.on_primary).float((0.0, 0.0), (x - d / 2.0, y - d / 2.0)));
            }
        }
    } else if let Some((x, y)) = at.filter(|_| conf.mode == "region") {
        let line = c.primary.alpha(0.6);
        ground = ground.kid(space(1.0, size.1).bg(line).float((0.0, 0.0), (x, 0.0))).kid(space(size.0, 1.0).bg(line).float((0.0, 0.0), (0.0, y)));
    }
    all = all.kid(ground);
    if let (Some((x, y)), Some(f), "region", true) = (at, &s.still, conf.mode.as_str(), conf.loupe) {
        all = all.kids(loupe(look, ui, f, (x, y), s.scene.scale));
    }

    let what = match (conf.mode.as_str(), s.chosen.is_some(), s.video) {
        ("region", true, v) => format!("Drag to move · corners resize · arrows nudge (Shift ×10, Alt resizes) · Enter to {}", if v { "start" } else { "take" }),
        ("region", ..) => "Drag to select an area".into(),
        ("window", ..) => "Click a window".into(),
        (.., v) => format!("Click anywhere to {} the whole screen", if v { "record" } else { "take" }),
    };
    let hint = format!("{}{what}   ·   V photo / video   ·   Esc cancel", if s.video { "Recording  ·  " } else { "" });
    let seen = ui.glide(id.with("hint"), if held { 0.0 } else { 1.0 }, m.fast());
    let hint = row().h(36.0).pad_xy(16.0, 0.0).middle().round(18.0).bg(c.surface_container).opacity(t.min(1.0) * seen).kid(text(hint, SMALL, c.text_quiet));
    all.kid(hint.float((0.5, 0.0), (0.0, 24.0 - (1.0 - t) * 40.0))).kid(tools(look, ui, id, s, pick).opacity(t.min(1.0) * (0.25 + 0.75 * seen)).float((0.5, 1.0), (0.0, -32.0 + (1.0 - t) * 80.0)))
}

/// What is under the pointer, six times as large
fn loupe(look: &Look, ui: &Ui<Act>, still: &std::path::Path, (x, y): (f32, f32), scale: f32) -> Vec<El<Act>> {
    const ZOOM: f32 = 6.0;
    const D: f32 = 132.0;
    let (c, size) = (&look.c, ui.size);
    let at = ((x + 28.0).min(size.0 - D - 8.0), (y + 28.0).min(size.1 - D - 8.0));
    let middle = (at.0 + D / 2.0, at.1 + D / 2.0);
    let px = |v: f32| (v * ui.fonts.scale).round().max(1.0) as u32;
    // The whole picture, that large, so that the pointer's place is in the middle of the circle; and only the circle of it is seen
    let circle = move |_| {
        let step = std::f32::consts::TAU / 48.0;
        (0..48).map(|i| (i as f32 * step).sin_cos()).map(|(s, c)| (middle.0 + c * (D / 2.0 - 1.0), middle.1 + s * (D / 2.0 - 1.0))).collect()
    };
    let large = cut(Source::File(still.into()), (px(size.0), px(size.1)), circle).sized(size.0 * ZOOM, size.1 * ZOOM).float((0.0, 0.0), (middle.0 - x * ZOOM, middle.1 - y * ZOOM));
    let ring = stack().sized(D, D).round(D / 2.0).edge(3.0, c.primary).float((0.0, 0.0), at);
    let dot = space(ZOOM, ZOOM).edge(1.0, c.primary).float((0.0, 0.0), (middle.0 - ZOOM / 2.0, middle.1 - ZOOM / 2.0));
    let ty = Type { size: 10.0, tabular: true, ..BODY };
    let words = row().w(D).float((0.0, 0.0), (at.0, at.1 + D - 30.0)).along(Side::Center);
    let words = words.kid(row().h(20.0).pad_xy(6.0, 0.0).middle().round(10.0).bg(c.surface_container_highest).kid(text(format!("{:.0}, {:.0}", x * scale, y * scale), ty, c.text)));
    vec![space(D, D).round(D / 2.0).bg(c.surface).float((0.0, 0.0), at), large, dot, ring, words]
}

struct Tool {
    icon: &'static str,
    label: String,
    on: bool,
}
impl Tool {
    fn build(self, look: &Look, ui: &mut Ui<Act>, id: Id, a: Act) -> El<Act> {
        let (c, m) = (&look.c, &look.m);
        let bg = if self.on { c.primary } else if ui.hot(id) { c.surface_container_highest } else { c.surface_container_high };
        let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
        let r = ui.glide(id.with("r"), if self.on { 22.0 } else if ui.held(id) { 10.0 } else { 14.0 }, m.island());
        let ink = if self.on { c.on_primary } else { c.text };
        let wide = self.on && !self.label.is_empty();
        let e = row().h(44.0).gap(6.0).centered().round(r).bg(bg).id(id).click(a).kid(icon(self.icon, 22.0, if self.on { 1.0 } else { 0.0 }, ink));
        let e = if wide { e.pad_xy(16.0, 0.0).kid(text(self.label, Type { weight: DEMI, ..BODY }, ink)) } else { e.w(44.0) };
        let e = e.soft(id, m.island());
        let tip = match self.icon {
            "aspect_ratio" => "Aspect ratio",
            "content_copy" => "Copy",
            "save" => "Save",
            "edit" => "Edit afterwards",
            "timer" => "Delay",
            "volume_up" | "volume_off" => "PC sound",
            "mic" | "mic_off" => "Microphone",
            "speed" => "Frame rate",
            "arrow_selector_tool" => "Show the pointer",
            _ => return e,
        };
        let seen = ui.glide(id.with("tip"), if ui.hot(id) { 1.0 } else { 0.0 }, m.fast());
        if seen == 0.0 {
            return e;
        }
        let w = ui.text_width(tip, &SMALL).ceil() + 1.0;
        let tip = row().sized(w + 20.0, 28.0).centered().round(14.0).bg(c.surface_container_highest).opacity(seen).kid(text(tip, SMALL, c.text).w(w));
        stack().kid(e).kid(tip.float((0.5, 0.0), (0.0, -42.0)))
    }
}

fn tools(look: &Look, ui: &mut Ui<Act>, id: Id, s: &Capture, pick: Option<Spot>) -> El<Act> {
    let (c, m, shot, rec) = (&look.c, &look.m, &look.s.settings.shot, &look.s.settings.record);
    let x = ui.glide(id.with("photo or video"), if s.video { 48.0 } else { 0.0 }, m.island());
    let tone = ui.tint(id.with("photo tone"), if s.video { c.error } else { c.primary }, m.medium_ms());
    let mut either = stack().sized(96.0, 44.0).round(22.0).bg(c.surface_container_high).kid(space(48.0, 44.0).round(22.0).bg(tone).float((0.0, 0.0), (x, 0.0)));
    for (i, (sign, video)) in [("photo_camera", false), ("videocam", true)].into_iter().enumerate() {
        let on = s.video == video;
        let b = stack().sized(48.0, 44.0).centered().id(id.with(sign)).click(act(Do::Video(video)));
        either = either.kid(b.kid(icon(sign, 22.0, if on { 1.0 } else { 0.0 }, if on { c.surface } else { c.text_quiet })).float((0.0, 0.0), (i as f32 * 48.0, 0.0)));
    }
    let mut bar = row().h(64.0).pad_xy(8.0, 0.0).gap(4.0).middle().round(32.0).bg(c.surface_container).solid().id(id.with("bar")).kid(either).kid(space(6.0, 1.0));
    let mut tool = |icon, label: &str, on, a| Tool { icon, label: label.into(), on }.build(look, ui, id.with(("tool", icon)), a);
    for (mode, name, sign) in [("region", "Region", "screenshot_region"), ("window", "Window", "select_window"), ("screen", "Screen", "fullscreen")] {
        bar = bar.kid(tool(sign, name, shot.mode == mode, act(Do::Mode(mode))));
    }
    bar = bar.kid(space(1.0, 28.0).bg(c.outline_quiet)).kid(space(6.0, 1.0));
    if shot.mode == "region" {
        let to = next(&["free", "1:1", "4:3", "3:2", "16:9", "9:16"], shot.ratio.as_str());
        bar = bar.kid(tool("aspect_ratio", &shot.ratio, shot.ratio != "free", set("shot", "ratio", json!(to))));
    }
    if s.video {
        bar = bar.kid(tool(if rec.desktop { "volume_up" } else { "volume_off" }, "", rec.desktop, set("record", "desktop", json!(!rec.desktop))));
        bar = bar.kid(tool(if rec.mic { "mic" } else { "mic_off" }, "", rec.mic, set("record", "mic", json!(!rec.mic))));
        bar = bar.kid(tool("speed", &format!("{} fps", rec.fps), true, set("record", "fps", json!(next(&[30, 60, 120], rec.fps)))));
        bar = bar.kid(tool("arrow_selector_tool", "", rec.cursor, set("record", "cursor", json!(!rec.cursor))));
    } else {
        for (sign, name, on) in [("content_copy", "copy", shot.copy), ("save", "save", shot.save), ("edit", "edit", shot.edit)] {
            bar = bar.kid(tool(sign, "", on, set("shot", name, json!(!on))));
        }
        bar = bar.kid(tool("timer", &format!("{} s", shot.delay), shot.delay > 0, set("shot", "delay", json!(next(&[0, 3, 5, 10], shot.delay)))));
        bar = bar.kid(tool("arrow_selector_tool", "", shot.cursor, set("shot", "cursor", json!(!shot.cursor))));
    }
    let take = id.with("take");
    let (shape, tone) = match pick {
        None => (Shape::Circle, c.surface_container_highest),
        Some(_) => (if ui.hot(take) { Shape::Sunny } else { Shape::Cookie9Sided }, if s.video { c.error } else { c.primary }),
    };
    let tone = ui.tint(take.with("bg"), tone, m.fast_ms());
    let k = ui.glide(take.with("k"), if ui.held(take) { 0.86 } else { 1.0 }, m.island());
    let plate = ui.shape(take.with("shape"), shape, 52.0, tone, m.island()).scale(k);
    let sign = icon(if s.video { "fiber_manual_record" } else { "photo_camera" }, 24.0, 1.0, if pick.is_some() { c.surface } else { c.text_quiet });
    let go = stack().sized(52.0, 52.0).centered().id(take).click(act(Do::Take(pick))).kid(plate).kid(sign);
    let close = IconButton { size: 44.0, ..IconButton::new(id.with("close"), "close") }.build(look, ui).click(act(Do::Close));
    bar.kid(space(6.0, 1.0)).kid(go).kid(close)
}

/// The seconds that are left, in the middle of the screen
pub fn countdown(look: &Look, ui: &mut Ui<Act>, left: u32) -> El<Act> {
    let id = Id::new(("countdown", left));
    let k = ui.glide_in(id, 0.6, 1.0, look.m.island());
    let plate = ui.shape(Id::new("countdown"), Shape::Cookie9Sided, 160.0, look.c.primary_container, look.m.island()).turn(left as f32 * 40.0);
    let n = text(left.to_string(), Type { size: 72.0, weight: BOLD, ..BODY }, look.c.on_primary_container);
    stack().sized(ui.size.0, ui.size.1).centered().kid(stack().sized(160.0, 160.0).centered().scale(k).kid(plate).kid(n))
}
