//! The notification centre: a sheet on the right with everything that came in

use super::card::{Kind, card};
use super::{Do, Entry, Notifs, Quiet, quiet, quiet_label};
use crate::act::Act;
use crate::app::{Look, Shape};
use crate::bar::Island;
use crate::panel::{Hang, arrival};
use crate::theme::{BODY, SMALL, Style};
use crate::widgets::{IconButton, Pill, input, spinning};
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{Axis, El, FieldLook, Side, Ui, col, filler, icon, image, row, scroll, space, stack, text};
use najm_ui::images::Fit;
use najm_ui::input::{Key, Sym};
use najm_ui::liquid::Melt;
use najm_ui::text::{BOLD, DEMI, Type, plain};
use std::rc::Rc;
use std::sync::Arc;

const WIDTH: f32 = 430.0;
const INNER: f32 = WIDTH - 32.0;
/// From the same app in a row: this many are shown, the rest wait behind "more"
const RUN: usize = 3;

enum Row {
    Head(&'static str),
    /// How many in a row, from whom, about what
    Run(Vec<Rc<Entry>>),
    Card(Rc<Entry>, bool),
    More(u64, usize),
}

fn when(time: i64, midnight: i64) -> &'static str {
    match time {
        t if super::now() - t < 3600 => "Last hour",
        t if t >= midnight => "Today",
        t if t >= midnight - 86400 => "Yesterday",
        _ => "Earlier",
    }
}

fn rows(n: &Notifs) -> Vec<Row> {
    let s = &n.sheet;
    let midnight = jiff::Zoned::now().start_of_day().map_or(0, |z| z.timestamp().as_second());
    let query = s.query.to_lowercase();
    let wanted = |e: &&Rc<Entry>| {
        (s.filter.is_empty() || e.app == s.filter)
            && !(s.unread_only && e.read)
            && (query.is_empty() || format!("{} {} {}", e.app, plain(&e.summary), plain(&e.body)).to_lowercase().contains(&query))
    };
    // First the runs: the same app, one after the other, in the same part of the day
    let mut runs: Vec<(&'static str, Vec<Rc<Entry>>)> = vec![];
    for e in n.list.iter().filter(wanted) {
        let part = when(e.time, midnight);
        match runs.last_mut() {
            Some((p, run)) if *p == part && run[0].app == e.app => run.push(e.clone()),
            _ => runs.push((part, vec![e.clone()])),
        }
    }
    let mut out = vec![];
    let mut last = "";
    for (part, run) in runs {
        if part != last {
            out.push(Row::Head(part));
            last = part;
        }
        let (first, all) = (run[0].key, run.len());
        let shown = if s.unfolded.contains(&first) { all } else { all.min(RUN) };
        if all >= RUN {
            out.push(Row::Run(run.clone()));
        }
        out.extend(run.into_iter().take(shown).enumerate().map(|(i, e)| Row::Card(e, i > 0)));
        if all > shown {
            out.push(Row::More(first, all - shown));
        }
    }
    out
}
/// The cards in the order they are on screen
pub fn cards(n: &Notifs) -> Vec<u64> {
    rows(n).iter().filter_map(|r| if let Row::Card(e, _) = r { Some(e.key) } else { None }).collect()
}

/// What a key does in the centre
pub fn key(n: &Notifs, k: &Key) -> Option<Do> {
    let at = n.sheet.cursor;
    Some(match k.sym {
        Sym::Escape if n.sheet.searching => Do::Search,
        Sym::Escape => Do::Close,
        Sym::Down => Do::Step(1),
        Sym::Up => Do::Step(-1),
        Sym::Return | Sym::KP_Enter => Do::View(at?),
        Sym::Delete => Do::Leave(at?, super::After::Dismiss),
        Sym::s => Do::Leave(at?, super::After::Snooze(super::now() + 3600)),
        Sym::f if k.ctrl => Do::Search,
        _ => return None,
    })
}

fn act(d: Do) -> Act {
    Act::Notif(d)
}

pub fn view(look: &Look, ui: &mut Ui<Act>) -> Option<(El<Act>, Hang)> {
    let (n, m) = (&look.s.notifs, look.m);
    let id = Id::new("sheet");
    let away = arrival(look, ui, id, n.sheet.open)?;

    // Under the island that is above it, or as high as the frame lets it
    let x = ui.size.0 - m.frame - WIDTH;
    let right = ui.size.0 - m.frame;
    let above = Island::ALL.into_iter().rev().find(|i| ui.place(i.id()).is_some_and(|r| r.right() > x && r.x < right));
    let island = above.filter(|_| m.style == Style::Islands);
    let top = match m.style {
        Style::Band => m.frame + m.height,
        Style::Islands if island.is_some() => m.edge() + m.height,
        _ if above.is_some() => m.reserve() + 6.0,
        _ => m.frame,
    };
    let h = ui.size.1 - top - m.frame - 12.0;
    let grows = look.s.settings.bar.panels == "morph" && island.is_some() && top > m.frame + 4.0;
    let slide = if grows { (0.0, -(h + 8.0) * away) } else { ((WIDTH + 30.0) * away, 0.0) };
    let middle = (x + WIDTH / 2.0 + slide.0, top + h / 2.0 + slide.1);
    let jelly = ui.jelly(id, middle, 0.08 * look.s.settings.motion.deform.max(0.0));

    let inside = content(look, ui, id).sized(WIDTH, h).opacity((1.0 - away).clamp(0.0, 1.0)).jelly(jelly).shift(slide.0, slide.1);
    let sheet = stack().sized(WIDTH, h).solid().id(id).when(grows, |s| s.clip()).kid(inside);
    let hang = Hang { island: island.filter(|_| grows), id, slide, radius: 28.0, m: jelly, melt: Melt::Yes, grows };
    Some((stack().fill_w().fill_h().kid(sheet.float((0.0, 0.0), (x, top))), hang))
}

fn content(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let (n, c) = (&look.s.notifs, &look.c);
    let s = &n.sheet;
    let rows = rows(n);
    let mut all = col().pad_all(16.0).gap(12.0).kid(header(look, ui, id));

    // ── Search ──
    let k = ui.glide(id.with("search"), if s.searching { 1.0 } else { 0.0 }, look.m.emphasized());
    if k > 0.01 {
        let field = id.with("query");
        if s.searching {
            ui.focus(field);
        }
        let ty = FieldLook { text: BODY, ink: c.text, hint: "Search what they said".into(), hint_ink: c.text_quiet, accent: c.primary };
        let line = input(look, ui, field, &s.query, ty, |t| act(Do::Query(t)));
        let mut bar = row().fill_w().h(44.0).round(22.0).bg(c.surface_container_high).middle().gap(8.0).pad([14.0, 0.0, 14.0, 0.0]);
        bar = bar.kid(icon("search", 18.0, 0.0, c.primary)).kid(line);
        if !s.query.is_empty() {
            bar = bar.kid(text(cards(n).len().to_string(), SMALL, c.text_quiet));
        }
        all = all.kid(bar.fold(k).opacity(k));
    }

    // ── How long to be quiet ──
    let k = ui.glide(id.with("quiet"), if s.quiet_menu { 1.0 } else { 0.0 }, look.m.emphasized());
    if k > 0.01 {
        let settings = &look.s.settings.notifs;
        let choices = [
            ("Off", "notifications", Quiet::Off, !quiet(settings)),
            ("1 hour", "timer", Quiet::Hour, false),
            ("Till 8:00", "bedtime", Quiet::Morning, false),
            ("Always", "all_inclusive", Quiet::Always, quiet(settings) && settings.dnd_until <= 0.0),
        ];
        let chips = choices.map(|(label, icon_name, q, on)| {
            let key = id.with(label);
            let ink = if on { c.on_secondary_container } else { c.text };
            let bg = if on { c.secondary_container } else if ui.hot(key) { c.surface_container_highest } else { c.surface_container_high };
            let bg = ui.tint(key.with("bg"), bg, look.m.fast_ms());
            let r = ui.glide(key.with("r"), if on { 12.0 } else { 18.0 }, look.m.island());
            row().h(36.0).pad_xy(11.0, 0.0).gap(6.0).middle().round(r).bg(bg).id(key).click(act(Do::Quiet(q))).kid(icon(icon_name, 16.0, 0.0, ink)).kid(text(label, Type { weight: DEMI, ..SMALL }, ink))
        });
        all = all.kid(row().fill_w().along(Side::Center).gap(6.0).kids(chips).fold(k).opacity(k).clip());
    } else {
        // its place stays, so the rest doesn't jump by a gap when it opens
        all = all.kid(space(1.0, 0.0));
    }

    // ── Unread ──
    let unread = n.unread();
    if unread > 0 || s.unread_only {
        let key = id.with("unread");
        let (ink, bg) = if s.unread_only { (c.on_primary, c.primary) } else { (c.text, if ui.hot(key) { c.surface_container_highest } else { c.surface_container_high }) };
        let bg = ui.tint(key.with("bg"), bg, look.m.fast_ms());
        let r = ui.glide(key.with("r"), if s.unread_only { 10.0 } else { 16.0 }, look.m.island());
        let only = row().h(32.0).pad_xy(12.0, 0.0).gap(6.0).middle().round(r).bg(bg).id(key).click(act(Do::UnreadOnly));
        let only = only.kid(icon("mark_email_unread", 16.0, if s.unread_only { 1.0 } else { 0.0 }, ink)).kid(text(format!("Unread  {unread}"), Type { weight: DEMI, ..SMALL }, ink));
        let mut line = row().fill_w().middle().gap(8.0).kid(only).kid(filler()).kid(text("↑ ↓ · Enter · Del · S", Type::new(10.0), c.text_quiet.fade(0.6)));
        if unread > 0 {
            let key = id.with("read all");
            let bg = ui.tint(key.with("bg"), c.surface_container_highest.fade(if ui.hot(key) { 1.0 } else { 0.0 }), look.m.fast_ms());
            line = line.kid(row().h(32.0).pad_xy(10.0, 0.0).middle().round(16.0).bg(bg).id(key).click(act(Do::ReadAll)).kid(text("Mark all read", Type { weight: DEMI, ..SMALL }, c.primary)));
        }
        all = all.kid(line);
    }

    // ── Which app ──
    let apps = n.apps();
    if apps.len() > 1 {
        let every = std::iter::once(("", n.list.len())).chain(apps);
        let chips: Vec<_> = every.map(|(app, count)| chip(look, ui, id.with(("app", app)), app, count)).collect();
        all = all.kid(scroll(id.with("apps"), Axis::X, row().h(36.0).gap(6.0).kids(chips)).fill_w().h(36.0));
    }

    // ── The notifications ──
    if rows.is_empty() {
        all = all.kid(filler()).kid(nothing(look, ui)).kid(space(1.0, 120.0)).kid(filler());
    } else {
        let gone = ui.glide(id.with("clearing"), if s.clearing { 0.0 } else { 1.0 }, look.m.fast());
        let mut index = 0;
        let mut feed = col().fill_w().gap(4.0);
        for (i, r) in rows.iter().enumerate() {
            feed = feed.kid(match r {
                Row::Head(h) => {
                    let line = row().fill_w().h(26.0).middle().gap(10.0).pad([6.0, 0.0, 0.0, 0.0]);
                    let line = line.kid(text(*h, Type { weight: BOLD, ..SMALL }, if *h == "Last hour" { c.primary } else { c.text_quiet }));
                    let line = line.kid(stack().fill_w().h(1.0).bg(c.outline_quiet.fade(0.6))).opacity(gone);
                    col().fill_w().pad([0.0, if i > 0 { 12.0 } else { 0.0 }, 0.0, 0.0]).kid(line).settle(id.with(("head", h)), SHUFFLE)
                }
                Row::Run(run) => run_line(look, ui, id, run).opacity(gone).settle(id.with(("run", run[0].key)), SHUFFLE),
                Row::Card(e, compact) => {
                    let sweep = s.clearing.then_some(index.min(12) as f32 * 45.0);
                    index += 1;
                    let kind = Kind { popup: false, compact: *compact, selected: s.cursor == Some(e.key), width: INNER, sweep };
                    if s.cursor == Some(e.key)
                        && let (Some(at), Some(top)) = (ui.place(Id::new(("card", e.key, false))), ui.place(id.with("feed")))
                    {
                        ui.reveal(id.with("list"), at.y - top.y, at.bottom() - top.y);
                    }
                    let new = ui.glide_in(id.with(("new", e.key)), 0.0, 1.0, look.m.fast());
                    card(look, ui, e, kind).opacity(new).settle(id.with(("place", e.key)), SHUFFLE)
                }
                Row::More(key, count) => more(look, ui, id.with(("more", key)), *key, *count).settle(id.with(("more place", key)), SHUFFLE),
            });
        }
        all = all.kid(scroll(id.with("list"), Axis::Y, feed.id(id.with("feed"))).fill_w().fill_h().link_ink(c.outline));
    }

    if n.snoozed.is_empty() { all } else { all.kid(sleeping(look, ui, id)) }
}
/// When one goes, the others move up
const SHUFFLE: Tween = Tween::new(300.0, Curve::OutCubic);

fn header(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let (n, c, s) = (&look.s.notifs, &look.c, &look.s.notifs.sheet);
    let settings = &look.s.settings.notifs;
    let dnd = quiet(settings);
    let (shape, name) = if dnd { (Shape::Ghostish, "notifications_off") } else { (Shape::Cookie9Sided, "notifications") };
    let color = ui.tint(id.with("mark"), if dnd { c.tertiary } else { c.primary }, look.m.medium_ms());
    let mark = spinning(ui, id.with("shape"), shape, 48.0, color, icon(name, 24.0, 1.0, if dnd { c.surface } else { c.on_primary }));

    let (count, unread) = (n.list.len(), n.unread());
    let line = if dnd {
        format!("Quiet {}", quiet_label(settings))
    } else if count == 0 {
        "Nothing new".into()
    } else {
        let new = if unread > 0 { format!(" · {unread} new") } else { String::new() };
        format!("{count} notification{}{new}", if count == 1 { "" } else { "s" })
    };
    let ty = Type { weight: if dnd { DEMI } else { SMALL.weight }, ..SMALL };
    let title = col().fill_w().kid(text("Notifications", Type { size: 20.0, weight: BOLD, ..BODY }, c.text)).kid(text(line, ty, if dnd { c.tertiary } else { c.text_quiet }).fill_w());

    let mut bar = row().fill_w().middle().gap(12.0).kid(mark).kid(title);
    bar = bar.kid(IconButton { ghost: false, filled: s.searching, ..IconButton::new(id.with("find"), if s.searching { "search_off" } else { "search" }) }.build(look, ui).click(act(Do::Search)));
    let moon = if dnd { "do_not_disturb_on" } else { "do_not_disturb_off" };
    bar = bar.kid(IconButton { ghost: false, filled: dnd || s.quiet_menu, ..IconButton::new(id.with("dnd"), moon) }.build(look, ui).click(act(Do::QuietMenu)));
    if count > 0 {
        let key = id.with("clear");
        let (ink, bg) = if s.armed { (c.surface, c.error) } else { (c.text, if ui.hot(key) { c.surface_container_highest } else { c.surface_container_high }) };
        let bg = ui.tint(key.with("bg"), bg, look.m.fast_ms());
        let label = if s.armed { "Sure?" } else if s.filter.is_empty() { "Clear" } else { "Clear app" };
        let b = row().h(40.0).pad_xy(14.0, 0.0).gap(6.0).middle().round(20.0).bg(bg).id(key).click(act(Do::Clear)).leave(act(Do::Unarm));
        bar = bar.kid(b.kid(icon(if s.armed { "delete_forever" } else { "clear_all" }, 18.0, 0.0, ink)).kid(text(label, Type { weight: DEMI, ..BODY }, ink)));
    }
    bar
}

fn chip(look: &Look, ui: &mut Ui<Act>, id: Id, app: &str, count: usize) -> El<Act> {
    let (c, s) = (&look.c, look.s);
    let on = s.notifs.sheet.filter == app;
    let muted = s.settings.notifs.muted.iter().any(|m| m == app);
    let ink = if on { c.on_secondary_container } else { c.text };
    let quiet = if on { c.on_secondary_container } else { c.text_quiet };
    let bg = if on { c.secondary_container } else if ui.hot(id) { c.surface_container_highest } else { c.surface_container_high };
    let bg = ui.tint(id.with("bg"), bg, look.m.fast_ms());
    let r = ui.glide(id.with("r"), if on { 12.0 } else { 18.0 }, look.m.island());
    let mut e = row().h(36.0).pad_xy(12.0, 0.0).gap(6.0).middle().round(r).bg(bg).edge(if on { 0.0 } else { 1.0 }, c.outline_quiet.fade(0.7)).id(id);
    let picture = s.notifs.list.iter().find(|e| e.app == app).and_then(|e| e.icon.clone()).filter(|_| !app.is_empty());
    if let Some(p) = &picture {
        e = e.kid(image(p.clone(), Fit::Contain).sized(18.0, 18.0));
    }
    if picture.is_none() || muted {
        e = e.kid(icon(if muted { "notifications_off" } else if app.is_empty() { "stacks" } else { "apps" }, 17.0, 0.0, quiet));
    }
    let name = if app.is_empty() { "All" } else { app };
    e = e.kid(text(name, Type { weight: DEMI, ..BODY }, ink)).kid(text(count.to_string(), Type { size: 11.0, weight: BOLD, ..BODY }, quiet.fade(0.8)));
    let e = e.click(act(Do::Filter(app.into())));
    if app.is_empty() { e } else { e.right_click(act(Do::Mute(app.into()))) }
}

fn run_line(look: &Look, ui: &mut Ui<Act>, id: Id, run: &[Rc<Entry>]) -> El<Act> {
    let c = &look.c;
    let mut about: Vec<String> = vec![];
    for t in run.iter().map(|e| plain(&e.summary)).filter(|t| !t.is_empty()) {
        if !about.contains(&t) {
            about.push(t);
        }
    }
    let rest = about.len().saturating_sub(2);
    let mut names = about.iter().take(2).cloned().collect::<Vec<_>>().join(", ");
    if rest > 0 {
        names += &format!(" and {rest} other{}", if rest > 1 { "s" } else { "" });
    }
    let escape = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;");
    let line = format!("<b>{} from {}</b>  ·  {}", run.len(), escape(&run[0].app), escape(&names));
    let key = id.with(("clear run", run[0].key));
    let bg = ui.tint(key.with("bg"), if ui.hot(key) { c.surface_container_highest } else { c.surface_container_high }, look.m.fast_ms());
    let keys: Arc<[u64]> = run.iter().map(|e| e.key).collect();
    let clear = row().h(24.0).pad_xy(9.0, 0.0).middle().round(12.0).bg(bg).id(key).click(act(Do::ClearRun(keys)));
    row()
        .fill_w()
        .h(28.0)
        .middle()
        .gap(8.0)
        .pad([8.0, 0.0, 0.0, 0.0])
        .kid(icon("stacks", 15.0, 0.0, c.primary))
        .kid(text(line, Type { marked: true, ..SMALL }, c.text_quiet).fill_w())
        .kid(clear.kid(text(format!("Clear {}", run.len()), Type { size: 11.0, weight: DEMI, ..BODY }, c.primary)))
}

/// The ones behind the third, as edges of a stack that spreads when the pointer comes
fn more(look: &Look, ui: &mut Ui<Act>, id: Id, key: u64, count: usize) -> El<Act> {
    let (c, hot) = (&look.c, ui.hot(id));
    let spread = ui.glide(id.with("spread"), if hot { 1.6 } else { 1.0 }, look.m.island());
    let mut pile = stack().sized(INNER, 44.0);
    for i in (0..count.min(3)).rev() {
        let (k, i) = (2.0 - spread, i as f32);
        let bg = if i > 0.0 { c.surface_container_high.fade(0.75 - i * 0.25) } else if hot { c.surface_container_highest } else { c.surface_container_high };
        let bg = ui.tint(id.with(("bg", i as u8)), bg, look.m.fast_ms());
        pile = pile.kid(stack().sized(INNER - 20.0 - i * 20.0 * k, 34.0).round(17.0).bg(bg).float((0.0, 0.0), (10.0 + i * 10.0 * k, i * 4.0 * spread)));
    }
    let label = row().gap(6.0).middle().kid(icon("unfold_more", 16.0, 0.0, c.primary)).kid(text(format!("{count} more"), Type { weight: DEMI, ..SMALL }, c.primary));
    pile.kid(stack().sized(INNER, 34.0).centered().id(id).click(act(Do::Unfold(key))).kid(label).float((0.0, 0.0), (0.0, 0.0)))
}

fn nothing(look: &Look, ui: &mut Ui<Act>) -> El<Act> {
    let (c, settings) = (&look.c, &look.s.settings.notifs);
    let dnd = quiet(settings);
    let mark = spinning(ui, Id::new("nothing"), Shape::Flower, 96.0, c.surface_container_high, icon(if dnd { "bedtime" } else { "done_all" }, 40.0, 0.0, c.primary));
    let (title, note) = if dnd {
        (format!("Quiet, {}", quiet_label(settings)), "They still land here, without popping up")
    } else {
        ("You're all caught up".into(), "New ones pop out of the bar")
    };
    col().fill_w().side(Side::Center).gap(12.0).kid(mark).kid(text(title, Type { weight: DEMI, ..BODY }, c.text)).kid(text(note, SMALL, c.text_quiet))
}

fn sleeping(look: &Look, ui: &mut Ui<Act>, id: Id) -> El<Act> {
    let (n, c) = (&look.s.notifs, &look.c);
    let open = n.sheet.show_snoozed;
    let toggle = IconButton { size: 30.0, icon_size: 18.0, ..IconButton::new(id.with("snoozed"), if open { "expand_more" } else { "expand_less" }) };
    let head = row().fill_w().middle().gap(8.0).pad([6.0, 0.0, 0.0, 0.0]);
    let head = head.kid(icon("snooze", 18.0, 0.0, c.tertiary)).kid(text(format!("{} snoozed", n.snoozed.len()), Type { weight: DEMI, ..BODY }, c.text).fill_w());
    let mut tray = col().fill_w().pad_all(8.0).gap(4.0).round(20.0).bg(c.surface_container).kid(head.kid(toggle.build(look, ui).click(act(Do::ShowSnoozed))));
    for (e, until) in n.snoozed.iter().filter(|_| open) {
        let at = jiff::Timestamp::from_second(*until).unwrap_or_default().to_zoned(jiff::tz::TimeZone::system());
        let back = Pill { id: id.with(("wake", e.key)), text: String::new(), icon: Some("replay"), tonal: false }.build(look, ui).click(act(Do::Wake(e.key)));
        let line = text(format!("{}  {}", e.app, plain(&e.summary)), SMALL, c.text).fill_w();
        tray = tray.kid(row().fill_w().middle().gap(8.0).pad([8.0, 0.0, 0.0, 0.0]).kid(line).kid(text(crate::clock::format(&at, "ddd HH:mm"), SMALL, c.text_quiet)).kid(back));
    }
    tray
}
