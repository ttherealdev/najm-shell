use super::Do;
use crate::act::Act;
use crate::app::Look;
use crate::theme::{BODY, SMALL};
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{Axis, El, FieldLook, Side, Ui, col, filler, icon, row, scroll, stack, text};
use najm_ui::paint::Color;
use najm_ui::text::{BOLD, DEMI, MEDIUM, Type};

const GAP: f32 = 8.0;
const KEYS: [[&str; 4]; 5] = [["C", "( )", "%", "÷"], ["7", "8", "9", "×"], ["4", "5", "6", "−"], ["1", "2", "3", "+"], ["±", "0", ".", "="]];
const MORE: [[(&str, &str); 5]; 3] = [
    [("sin", "sin("), ("cos", "cos("), ("tan", "tan("), ("ln", "ln("), ("log", "log(")],
    [("sin⁻¹", "asin("), ("cos⁻¹", "acos("), ("tan⁻¹", "atan("), ("√", "√"), ("x²", "²")],
    [("xʸ", "^"), ("n!", "!"), ("π", "π"), ("e", "e"), ("ans", "ans")],
];

fn act(d: Do) -> Act {
    Act::Calculator(d)
}

pub fn view(look: &Look, ui: &mut Ui<Act>) -> El<Act> {
    let (c, k, id, (w, h)) = (&look.c, &look.s.calculator, Id::new("calculator"), ui.size);
    let wide = w - 28.0;
    let more = ui.glide(id.with("more"), if k.more { 1.0 } else { 0.0 }, look.m.emphasized());
    let extra = (3.0 * 38.0 + 3.0 * GAP) * more;
    let keys_h = ((h - 28.0 - (h * 0.4).clamp(214.0, 290.0) - extra) / 5.0 - GAP).clamp(40.0, 84.0);

    let mut pad = col().fill_w().gap(GAP);
    if more > 0.0 {
        let mut all = col().fill_w().gap(GAP);
        for line in MORE {
            let one = (wide - GAP * 4.0) / 5.0;
            all = all.kid(row().fill_w().gap(GAP).kids(line.map(|(name, key)| small(look, ui, id.with(("fn", name)), name, key, one))));
        }
        pad = pad.kid(stack().fill_w().h(extra - GAP).clip().opacity(more).kid(all));
    }
    for line in KEYS {
        let one = (wide - GAP * 3.0) / 4.0;
        pad = pad.kid(row().fill_w().gap(GAP).kids(line.map(|key| button(look, ui, id.with(("key", key)), key, (one, keys_h)))));
    }
    col().sized(w, h).pad_all(14.0).gap(10.0).bg(c.surface).kid(tape(look, ui, id).fill_w().fill_h()).kid(display(look, ui, id, wide)).kid(tools(look, ui, id)).kid(pad)
}

fn tape(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let (c, k) = (&look.c, &look.s.calculator);
    let view = id.with("tape");
    if k.history.is_empty() {
        let hint = text("Type or press the keys.\nTry 200+10% or 5 miles to km", Type { lines: 2, centered: true, ..SMALL }, c.text_quiet.fade(0.8));
        return stack().centered().kid(hint.max_w(230.0));
    }
    let mut all = col().fill_w().gap(2.0);
    for (i, l) in k.history.iter().enumerate() {
        let id = id.with(("line", i));
        let on = k.back == Some(i);
        let bg = ui.tint(id.with("bg"), if on { c.secondary_container } else { c.surface_container_high.fade(if ui.hot(id) { 1.0 } else { 0.0 }) }, look.m.fast_ms());
        let come = ui.glide_in(id.with("in"), 0.0, 1.0, look.m.emphasized());
        let line = row().fill_w().h(30.0).pad_xy(12.0, 0.0).gap(8.0).middle().round(10.0).bg(bg).id(id).opacity(come).shift(0.0, 14.0 * (1.0 - come)).click(act(Do::Recall(i)));
        all = all.kid(line.kid(text(&l.sum, Type { tabular: true, ..SMALL }, c.text_quiet).fill_w()).kid(text(format!("= {}", l.answer), Type { weight: DEMI, tabular: true, ..SMALL }, c.text)));
    }
    let long = k.history.len();
    let turn = view.with(("seen", long));
    if ui.now_at(turn).is_none() {
        ui.scroll_to(view, 1e6);
    }
    ui.glide(turn, 1.0, look.m.fast());
    // NOTE: Few lines hang at the bottom, next to the sum they belong to.
    let room = ui.place(view).map_or(0.0, |r| r.h);
    let used = long as f32 * 32.0 - 2.0;
    let all = col().fill_w().kid(najm_ui::el::space(1.0, (room - used).max(0.0))).kid(all);
    scroll(view, Axis::Y, all).link_ink(c.outline)
}

fn display(look: &Look, ui: &mut Ui<Act>, id: Id, wide: f32) -> El<Act> {
    let (c, k) = (&look.c, &look.s.calculator);
    let field = id.with("sum");
    ui.focus(field);
    let shake = ui.glide_in(id.with(("wrong", k.wrong)), if k.wrong > 0 { 1.0 } else { 0.0 }, 0.0, Tween::new(420.0, Curve::Linear));
    let dx = (shake * 22.0).sin() * 9.0 * shake;
    let ty = FieldLook { text: Type { size: 19.0, weight: MEDIUM, tabular: true, ..BODY }, ink: c.text_quiet, hint: "0".into(), hint_ink: c.text_quiet.fade(0.5), accent: c.primary };
    let line = ui.field(field, &k.sum, ty, |t| act(Do::Type(t)));

    let (words, whole) = k.result().map_or((String::new(), true), |r| (r.1.replace('-', "−"), r.2));
    let words = if k.failed { "No answer".into() } else { words };
    let room = wide - 40.0;
    let mut size = if k.failed { 28.0 } else { 46.0 };
    while size > 19.0 && ui.text_width(&words, &Type { size, weight: BOLD, tabular: true, ..BODY }) > room {
        size -= 3.0;
    }
    let ink = if k.failed { c.error } else if !whole { c.text_quiet } else if k.done { c.primary } else { c.text };
    let ink = ui.tint(id.with("ink"), ink, look.m.fast_ms());
    let answer = text(words, Type { size, weight: BOLD, tabular: true, ..BODY }, ink);
    let result = id.with("result");
    let bg = c.surface_container.mix(c.surface_container_high, if ui.hot(result) { 1.0 } else { 0.0 });
    let bg = ui.tint(id.with("bg"), bg, look.m.fast_ms());
    col()
        .fill_w()
        .h(112.0)
        .pad([20.0, 13.0, 20.0, 10.0])
        .round(26.0)
        .bg(bg)
        .shift(dx, 0.0)
        .kid(row().fill_w().h(27.0).middle().kid(line))
        .kid(row().fill_w().fill_h().middle().along(Side::End).id(result).click(act(Do::Copy)).kid(filler()).kid(answer))
}

fn tools(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let (c, k) = (&look.c, &look.s.calculator);
    let mut chip = |name: &str, sign: Option<&'static str>, on: bool, d: Do| {
        let id = id.with(("tool", name));
        let bg = if on { c.secondary_container } else if ui.hot(id) { c.surface_container_high } else { c.surface_container };
        let bg = ui.tint(id.with("bg"), bg, look.m.fast_ms());
        let ink = if on { c.on_secondary_container } else { c.text_quiet };
        row().h(32.0).pad_xy(12.0, 0.0).gap(5.0).middle().round(16.0).bg(bg).id(id).click(act(d)).kids(sign.map(|s| icon(s, 16.0, 0.0, ink))).kid(text(name, Type { weight: DEMI, ..SMALL }, ink))
    };
    let mut all = row().fill_w().gap(6.0).middle();
    all = all.kid(chip("f(x)", None, k.more, Do::More));
    all = all.kid(chip(if k.degrees { "Degrees" } else { "Radians" }, None, k.degrees, Do::Degrees));
    if !k.history.is_empty() {
        all = all.kid(chip("Clear", None, false, Do::Forget));
    }
    let copied = k.copied.is_some();
    all = all.kid(filler()).kid(chip(if copied { "Copied" } else { "Copy" }, Some(if copied { "check" } else { "content_copy" }), copied, Do::Copy));
    let back = id.with("back");
    let bg = ui.tint(back.with("bg"), if ui.hot(back) { c.surface_container_high } else { c.surface_container }, look.m.fast_ms());
    all.kid(stack().sized(44.0, 32.0).round(16.0).bg(bg).centered().id(back).click(act(Do::Press("⌫"))).kid(icon("backspace", 17.0, 0.0, c.text)))
}

fn pressed(ui: &mut Ui<Act>, look: &Look, id: Id, (w, h): (f32, f32)) -> f32 {
    let r = if ui.held(id) { (h * 0.26).min(18.0) } else { w.min(h) / 2.0 };
    ui.glide(id.with("r"), r, if ui.held(id) { look.m.fast() } else { look.m.island() })
}

fn button(look: &Look, ui: &mut Ui<Act>, id: Id, key: &'static str, (w, h): (f32, f32)) -> El<Act> {
    let c = &look.c;
    let (bg, ink): (Color, Color) = match key {
        "=" => (c.primary, c.on_primary),
        "÷" | "×" | "−" | "+" => (c.primary_container, c.on_primary_container),
        "C" => (c.tertiary_container, c.on_tertiary_container),
        "( )" | "%" | "±" => (c.secondary_container, c.on_secondary_container),
        _ => (c.surface_container_high, c.text),
    };
    let bg = ui.tint(id.with("bg"), bg.mix(ink, if ui.held(id) { 0.16 } else if ui.hot(id) { 0.08 } else { 0.0 }), look.m.fast_ms());
    let r = pressed(ui, look, id, (w, h));
    let sign = match key {
        "÷" | "×" | "−" | "+" | "=" => 27.0,
        "( )" => 19.0,
        _ => 22.0,
    };
    stack().sized(w, h).round(r).bg(bg).centered().id(id).click(act(Do::Press(key))).kid(text(key, Type { size: sign, weight: DEMI, ..BODY }, ink))
}
fn small(look: &Look, ui: &mut Ui<Act>, id: Id, name: &str, key: &'static str, w: f32) -> El<Act> {
    let c = &look.c;
    let bg = ui.tint(id.with("bg"), if ui.hot(id) { c.surface_container_highest } else { c.surface_container }, look.m.fast_ms());
    let r = pressed(ui, look, id, (w, 38.0));
    stack().sized(w, 38.0).round(r).bg(bg).centered().id(id).click(act(Do::Press(key))).kid(text(name, Type { size: 14.0, weight: DEMI, ..BODY }, c.text))
}
