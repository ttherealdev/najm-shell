//! One notification, as it looks in a pop-up and in the centre

use super::{After, Do, Entry, ago, next_at, now};
use crate::act::Act;
use crate::app::{Look, Shape};
use crate::theme::{BODY, SMALL};
use crate::widgets::{Pill, input, round_button};
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{El, FieldLook, Side, Ui, col, filler, flow, icon, image, row, stack, text};
use najm_ui::images::Fit;
use najm_ui::text::{BOLD, DEMI, Type, plain};

/// Pulled further than this, it goes when let go
pub const LET_GO: f32 = 140.0;
/// The way out: slide away, then the others close the gap
const SLIDE: f32 = 240.0;
const FOLD: f32 = 220.0;

pub struct Kind {
    pub popup: bool,
    pub compact: bool,
    pub selected: bool,
    pub width: f32,
    /// Leaving with all the others, this much later than the first
    pub sweep: Option<f32>,
}

pub fn card(look: &Look, ui: &mut Ui<Act>, e: &Entry, k: Kind) -> El<Act> {
    let (key, c, m) = (e.key, &look.c, &look.m);
    let id = Id::new(("card", key, k.popup));
    let state = look.s.notifs.card(key);
    let (hot, critical) = (ui.hot(id), e.urgency == 2);
    let act = |d: Do| Act::Notif(d);

    // ── On the way out, or being dragged ──
    let mut out = (0.0, 0.0);
    if state.leaving.is_some() || k.sweep.is_some() {
        let t = Tween::new(SLIDE + FOLD, Curve::Linear).after(k.sweep.unwrap_or(0.0));
        let ms = ui.glide_in(id.with("leave"), 0.0, SLIDE + FOLD, t);
        out = (Curve::InCubic.at(ms / SLIDE), Curve::InOutCubic.at((ms - SLIDE) / FOLD));
        if ms >= SLIDE + FOLD && k.sweep.is_none() {
            ui.emit(act(Do::Left(key)));
        }
    }
    let follow = if state.held { Tween::new(0.0, Curve::Linear) } else { m.emphasized() };
    let pulled = ui.glide(id.with("pull"), state.pull, follow);
    let x = pulled + (k.width + 24.0 - pulled) * out.0;
    let grown = ui.glide(id.with("grow"), if hot && !k.popup && !state.held { 1.012 } else { 1.0 }, m.island());

    let (tone, ink) = match e.urgency {
        2 => (c.error, c.surface),
        0 => (c.secondary_container, c.on_secondary_container),
        _ => (c.primary, c.on_primary),
    };

    // ── The app, how long ago, and what you can do with any of them ──
    let size = if k.compact { 24.0 } else { 28.0 };
    let shape = match e.urgency {
        2 => Shape::Burst,
        0 => Shape::Circle,
        _ => Shape::Cookie9Sided,
    };
    let turn = ui.glide(id.with("turn"), if hot { 40.0 } else { 0.0 }, m.island());
    let mark = match &e.icon {
        Some(i) => image(i.clone(), Fit::Contain).sized(if k.compact { 15.0 } else { 17.0 }, if k.compact { 15.0 } else { 17.0 }),
        None => icon(if critical { "priority_high" } else { e.glyph.unwrap_or("notifications") }, if k.compact { 14.0 } else { 16.0 }, 1.0, ink),
    };
    let plate = ui.shape(id.with("shape"), shape, size, if e.icon.is_some() { tone.fade(0.18) } else { tone }, m.island());
    let seen = ui.glide(id.with("tools"), if hot { 1.0 } else { 0.0 }, m.fast());
    let mut head = row()
        .fill_w()
        .gap(8.0)
        .middle()
        .kid(stack().sized(size, size).centered().kid(plate.turn(turn)).kid(mark))
        .kid(text(&e.app, Type { weight: DEMI, ..SMALL }, if critical { c.error } else { c.text }).max_w(180.0));
    if !e.read && !k.popup {
        head = head.kid(stack().sized(6.0, 6.0).round(3.0).bg(c.primary));
    }
    head = head.kid(text(format!("· {}", ago(e.time)), SMALL, c.text_quiet)).kid(filler());
    if seen > 0.0 {
        let later = round_button(look, ui, id.with("later"), "snooze", state.later).click(act(Do::Later(key)));
        let close = round_button(look, ui, id.with("close"), "close", false).click(act(Do::Leave(key, After::Dismiss)));
        head = head.kid(row().gap(2.0).opacity(seen).kid(later).kid(close));
    }

    // ── What it says ──
    let hidden = k.popup && look.s.settings.notifs.privacy;
    let title = if hidden { "New notification".into() } else { plain(&e.summary) };
    let mut says = col().fill_w().gap(3.0).kid(text(title, Type { weight: BOLD, size: if k.compact { 14.0 } else { 15.0 }, ..BODY }, c.text).fill_w());
    let body = e.body.trim();
    let link = (body.starts_with("http://") || body.starts_with("https://")) && !body.contains(char::is_whitespace);
    let quiet = Type { size: 13.0, ..BODY };
    if link && !hidden {
        let short = body.trim_start_matches("https://").trim_start_matches("http://").trim_start_matches("www.");
        let line = row().fill_w().gap(5.0).middle().kid(icon("link", 15.0, 0.0, c.primary)).kid(text(short, quiet, c.primary).fill_w());
        says = says.kid(line.click(act(Do::OpenLink(body.into()))));
    } else if !body.is_empty() && !hidden {
        let lines = if hot && !k.popup { 12 } else if k.compact { 1 } else { 3 };
        says = says.kid(text(&e.body, Type { lines, line_height: 1.12, marked: true, ..quiet }, c.text_quiet).link_ink(c.primary).fill_w());
    }
    let mut middle = row().fill_w().gap(14.0).pad([0.0, 0.0, 4.0, 0.0]).kid(says);
    let images = look.s.settings.notifs.show_images && !hidden;
    if let Some(p) = e.picture.as_ref().filter(|p| images && !ui.images_bad(p)) {
        let (size, r) = if k.compact { (44.0, 12.0) } else { (64.0, 16.0) };
        middle = middle.kid(image(p.clone(), Fit::Cover).sized(size, size).round(r).bg(c.surface_container_highest));
    }

    let mut inside = col().fill_w().gap(if k.compact { 6.0 } else { 8.0 }).opacity(1.0 - out.1).kid(head).kid(middle);
    let actions = e.live.as_ref();
    if state.later {
        let hour = 3600;
        let choices = [("1 hour", "schedule", now() + hour), ("3 hours", "more_time", now() + 3 * hour), ("Tomorrow 9:00", "wb_twilight", next_at(9, true))];
        inside = inside.kid(flow().fill_w().gap(6.0).kids(choices.map(|(label, icon, at)| {
            Pill { id: id.with(label), text: label.into(), icon: Some(icon), tonal: true }.build(look, ui).click(act(Do::Leave(key, After::Snooze(at))))
        })));
    } else if let Some(reply) = &state.reply {
        let field = id.with("reply");
        ui.focus(field);
        let hint = actions.and_then(|l| l.reply.clone()).unwrap_or_else(|| "Reply".into());
        let ty = FieldLook { text: BODY, ink: c.text, hint, hint_ink: c.text_quiet, accent: c.primary };
        let line = input(look, ui, field, reply, ty, move |t| Act::Notif(Do::ReplyText(key, t)));
        let send = stack().sized(32.0, 32.0).round(16.0).bg(c.primary).centered().kid(icon("send", 16.0, 1.0, c.on_primary)).click(act(Do::SendReply(key)));
        inside = inside.kid(row().fill_w().h(42.0).round(21.0).bg(c.surface_container_highest).middle().pad([14.0, 0.0, 5.0, 0.0]).gap(8.0).kid(line).kid(send));
    } else if !hidden {
        let mut buttons = vec![];
        if let Some(live) = actions {
            for (action, label) in &live.actions {
                let default = action == "default";
                if default && !hot && !k.popup || label.is_empty() && !default {
                    continue;
                }
                let p = Pill { id: id.with(action), text: if default { "Open".into() } else { label.clone() }, icon: default.then_some("open_in_new"), tonal: default };
                buttons.push(p.build(look, ui).click(act(Do::Invoke(key, action.clone()))));
            }
            if live.reply.is_some() {
                buttons.push(Pill { id: id.with("answer"), text: "Reply".into(), icon: Some("reply"), tonal: false }.build(look, ui).click(act(Do::Reply(key))));
            }
        }
        if hot {
            let (label, icon) = if state.copied { ("Copied", "check") } else { ("", "content_copy") };
            buttons.push(Pill { id: id.with("copy"), text: label.into(), icon: Some(icon), tonal: false }.build(look, ui).click(act(Do::Copy(key))));
        }
        if !buttons.is_empty() {
            inside = inside.kid(flow().fill_w().gap(6.0).pad([0.0, 2.0, 0.0, 0.0]).kids(buttons));
        }
    }

    // ── A pop-up's time ──
    let s = &look.s.settings.notifs;
    let life = if critical && s.critical_stays { 0.0 } else if e.timeout > 0 { e.timeout as f32 } else { s.timeout as f32 * 1000.0 };
    if k.popup && life > 0.0 {
        let left = ui.countdown(id.with("life"), life, hot || state.reply.is_some() || state.later || state.leaving.is_some());
        if left <= 0.0 {
            ui.emit(act(Do::Expired(key)));
        }
        let bar = stack().w(((k.width - 32.0) * left).max(0.0)).h(3.0).round(1.5).bg(if critical { c.error } else { c.primary });
        inside = inside.kid(row().fill_w().pad([0.0, 2.0, 4.0, 0.0]).kid(stack().fill_w().h(3.0).round(1.5).bg(c.surface_container_highest).kid(bar)));
    }

    // ── The card ──
    let bg = if k.popup {
        c.surface_container_high.alpha(0.0)
    } else if hot {
        c.surface_container_highest
    } else if e.read {
        c.surface_container
    } else {
        c.surface_container_high
    };
    let bg = ui.tint(id.with("bg"), bg, m.fast_ms());
    let radius = if k.compact { 18.0 } else { 24.0 };
    let edge = if k.selected { (2.0, c.primary) } else if critical && !k.popup { (1.5, c.error) } else { (0.0, c.error) };
    let pad = if k.compact { [12.0, 10.0, 10.0, 10.0] } else { [16.0, 14.0, 12.0, 14.0] };
    let front = col()
        .w(k.width)
        .pad(pad)
        .round(radius)
        .bg(bg)
        .edge(edge.0, edge.1)
        .opacity((1.0 - x.max(0.0) / (k.width * 0.9)).max(0.0))
        .shift(x, 0.0)
        .scale(grown * (1.0 - 0.06 * out.0))
        .id(id)
        .click(act(Do::View(key)))
        .pull(move |p| Act::Notif(Do::Pulled(key, p.x, p.done)))
        .kid(inside);

    let mut whole = stack().w(k.width).fold(1.0 - out.1);
    if x > 1.0 && state.leaving.is_none() && k.sweep.is_none() {
        // What letting go would do, underneath
        let sure = pulled > LET_GO;
        let grow = ui.glide(id.with("sure"), if sure { 1.2 } else { 1.0 }, m.island());
        let bin = icon(if sure { "delete_forever" } else { "delete" }, 22.0, 0.0, c.on_error_container).scale(grow);
        let says = text(if sure { "Let go to dismiss" } else { "Dismiss" }, Type { weight: DEMI, ..BODY }, c.on_error_container);
        let under = row().side(Side::Center).gap(8.0).pad([18.0, 0.0, 0.0, 0.0]).round(radius).bg(c.error_container).opacity((x / (k.width * 0.3)).min(1.0));
        let h = ui.place(id).map_or(60.0, |r| r.h);
        whole = whole.kid(under.sized(k.width, h).float((0.0, 0.0), (0.0, 0.0)).kid(bin).kid(says));
    }
    whole.when(out.1 > 0.0, |w| w.clip()).kid(front)
}
