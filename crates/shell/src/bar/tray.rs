//! The tray: apps' icons, and the menu of one of them

use crate::act::Act;
use crate::app::Look;
use crate::services::tray::{self as service, Entry, Item, Mark};
use crate::theme::{BODY, SMALL};
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{Axis, El, Ui, col, icon, image, row, scroll, stack, text};
use najm_ui::images::{Fit, Source};
use najm_ui::text::{BOLD, Type};
use std::sync::Arc;

#[derive(Default)]
pub struct Tray {
    pub items: Arc<[Item]>,
    expanded: bool,
    menu: Option<Menu>,
}
struct Menu {
    of: (String, String),
    entries: Arc<[Entry]>,
    /// The parts of it that are folded out
    open: Vec<i32>,
}
#[derive(Clone, Debug)]
pub enum Do {
    /// Show all of them, or only the first
    More,
    Fold(i32),
    Choose(i32),
    Close,
}

impl Tray {
    pub fn is_open(&self) -> bool {
        self.menu.is_some()
    }
    pub fn listed(&mut self, items: Arc<[Item]>) {
        if self.menu.as_ref().is_some_and(|m| !items.iter().any(|i| i.key == m.of)) {
            self.menu = None;
        }
        self.items = items;
    }
    pub fn opened(&mut self, of: (String, String), entries: Arc<[Entry]>) {
        self.menu = (!entries.is_empty()).then_some(Menu { of, entries, open: vec![] });
    }
    pub fn act(&mut self, d: Do) {
        match d {
            Do::More => self.expanded = !self.expanded,
            Do::Fold(id) => {
                if let Some(m) = &mut self.menu {
                    match m.open.iter().position(|o| *o == id) {
                        Some(i) => drop(m.open.remove(i)),
                        None => m.open.push(id),
                    }
                }
            }
            Do::Choose(id) => {
                if let Some(m) = self.menu.take()
                    && let Some(i) = self.items.iter().find(|i| i.key == m.of)
                {
                    service::ask(service::Do::Choose(i.clone(), id));
                }
            }
            Do::Close => self.menu = None,
        }
    }
}

fn cell(i: &Item) -> Id {
    Id::new(("tray", &i.key))
}
fn face(look: &Look, i: &Item, size: f32) -> El<Act> {
    // Its own folder first: that is why it names one
    let own = || {
        let dir = std::path::Path::new(&i.theme);
        let names = i.icons.iter().flat_map(|n| [format!("{n}.svg"), format!("{n}.png"), format!("hicolor/scalable/apps/{n}.svg"), format!("hicolor/48x48/apps/{n}.png")]);
        (!i.theme.is_empty()).then(|| names.map(|n| dir.join(n)).find(|f| f.is_file())).flatten().map(Source::File)
    };
    let named = i.icons.iter().take(if i.picture.is_some() { i.icons.len() - 1 } else { usize::MAX }).find_map(|n| look.s.icons.find(n));
    let sent = i.picture.as_ref().map(|(n, p)| Source::Pixels(*n, p.clone()));
    match own().or(named).or(sent) {
        Some(s) => image(s, Fit::Contain).sized(size, size),
        None => icon("widgets", size, 0.0, look.c.text),
    }
}

pub fn view(look: &Look, ui: &mut Ui<Act>) -> Option<El<Act>> {
    let (b, c, m, t) = (&look.s.settings.bar, &look.c, &look.m, &look.s.tray);
    let all: Vec<&Item> = t.items.iter().filter(|i| !i.passive || b.tray_passive).collect();
    if !b.tray || all.is_empty() {
        return None;
    }
    let (most, size) = (b.tray_max.max(1), m.height - 12.0);
    let shown = if t.expanded { all.len() } else { all.len().min(most) };
    let over = |on| Act::Quick(crate::quick::Do::Tray(on));
    let mut line = row().h(m.height).gap(2.0).middle().id(Id::new("tray")).enter(over(true)).leave(over(false));
    for i in &all[..shown] {
        let id = cell(i);
        let bg = ui.tint(id.with("bg"), c.text.alpha(if ui.hot(id) { 0.10 } else { 0.0 }), m.fast_ms());
        let press = ui.glide(id.with("press"), if ui.held(id) { 0.88 } else { 1.0 }, m.fast());
        let seen = ui.glide_in(id.with("seen"), 0.0, 1.0, m.island()).clamp(0.0, 1.0);
        let blink = if i.attention { 0.65 + 0.35 * (ui.cycle(1000.0) * std::f32::consts::TAU).cos() } else { 1.0 };
        let at = ui.place(id).map_or((0, 0), |r| (r.x as i32, r.bottom() as i32));
        let item = (*i).clone();
        let menu = i.has_menu().then(|| Act::Ask(service::Do::OpenMenu(item.clone())));
        let first = if i.only_menu { menu.clone() } else { Some(Act::Ask(service::Do::Activate(item.clone(), at.0, at.1))) };
        let mut e = stack().sized(size, size).round(size / 2.0).bg(bg).scale(press).opacity(seen).centered().id(id).kid(face(look, i, 18.0).opacity(blink));
        if let Some(a) = first {
            e = e.click(a);
        }
        if let Some(a) = menu {
            e = e.right_click(a);
        }
        e = e.middle_click(Act::Ask(service::Do::Second(item.clone(), at.0, at.1)));
        line = line.kid(e.scroll(move |steps| Act::Ask(service::Do::Scroll(item.clone(), (steps * 120.0) as i32))));
    }
    if all.len() > most {
        let id = Id::new("tray more");
        let bg = ui.tint(id.with("bg"), c.text.alpha(if ui.hot(id) { 0.10 } else { 0.0 }), m.fast_ms());
        let turn = ui.glide(id.with("turn"), if t.expanded { 180.0 } else { 0.0 }, m.island());
        let mut e = stack().sized(size, size).round(size / 2.0).bg(bg).centered().id(id).click(Act::TrayDo(Do::More)).kid(icon("chevron_left", 18.0, 0.0, c.text_quiet).turn(turn));
        if !t.expanded {
            let left = text((all.len() - most).to_string(), Type { size: 9.0, weight: BOLD, ..BODY }, c.primary);
            e = e.kid(left.float((1.0, 0.0), (-1.0, 0.0)));
        }
        line = line.kid(e);
    }
    Some(line)
}

/// The name of the one under the pointer, or the menu that is open
pub fn over(look: &Look, ui: &mut Ui<Act>) -> Option<El<Act>> {
    let (c, t) = (&look.c, &look.s.tray);
    let whole = |e: El<Act>| stack().fill_w().fill_h().kid(e);
    let Some(m) = &t.menu else {
        let i = t.items.iter().find(|i| ui.hot(cell(i)) && !i.hint.is_empty())?;
        let at = ui.place(cell(i))?;
        let w = ui.text_width(&i.hint, &SMALL).min(320.0) + 16.0;
        let x = (at.x + at.w / 2.0 - w / 2.0).min(ui.size.0 - look.m.frame - w - 4.0);
        let tip = row().sized(w, 24.0).centered().round(12.0).bg(c.surface_container_highest).kid(text(&i.hint, SMALL, c.text));
        return Some(whole(tip.float((0.0, 0.0), (x, at.bottom() + 8.0))));
    };
    const W: f32 = 260.0;
    let at = t.items.iter().find(|i| i.key == m.of).and_then(|i| ui.place(cell(i)))?;
    let id = Id::new(("tray menu", &m.of));
    let grown = ui.glide_in(id.with("in"), 0.0, 1.0, Tween::new(220.0 * look.m.pace, Curve::OutCubic));
    let mut list = col().w(W - 12.0).gap(2.0);
    entries(look, ui, id, &m.entries, m, 0.0, &mut list);
    let x = (at.x + at.w / 2.0 - W / 2.0).min(ui.size.0 - look.m.frame - W - 6.0);
    let high = (ui.size.1 - at.bottom() - 60.0).max(200.0);
    let long = ui.place(id.with("list")).map_or(200.0, |r| r.h);
    let list = scroll(id.with("scroll"), Axis::Y, list.id(id.with("list"))).sized(W - 12.0, long.min(high)).link_ink(c.outline);
    let card = stack().pad_all(6.0).round(18.0).bg(c.surface_container).edge(1.0, c.outline_quiet.fade(0.5)).shadow(18.0, najm_ui::paint::Color([0.0, 0.0, 0.0, 0.35])).solid();
    let card = card.kid(list).opacity(grown).scale(0.96 + 0.04 * grown);
    Some(whole(card.float((0.0, 0.0), (x, at.bottom() + 8.0))))
}

fn entries(look: &Look, ui: &mut Ui<Act>, id: Id, all: &[Entry], m: &Menu, deep: f32, out: &mut El<Act>) {
    let c = &look.c;
    for e in all {
        let line = if e.line {
            stack().fill_w().pad_xy(10.0, 4.0).kid(stack().fill_w().h(1.0).bg(c.outline_quiet.fade(0.6)))
        } else {
            let id = id.with(e.id);
            let (more, open) = (!e.kids.is_empty(), m.open.contains(&e.id));
            let bg = ui.tint(id.with("bg"), c.surface_container_highest.fade(if ui.hot(id) && e.enabled { 1.0 } else { 0.0 }), look.m.fast_ms());
            let mark = match e.mark {
                Mark::Check(true) => Some("check"),
                Mark::Radio(true) => Some("radio_button_checked"),
                Mark::Radio(false) => Some("radio_button_unchecked"),
                _ => None,
            };
            let mut line = row().fill_w().h(32.0).pad([10.0 + deep * 14.0, 0.0, 10.0, 0.0]).gap(8.0).middle().round(12.0).bg(bg).id(id).opacity(if e.enabled { 1.0 } else { 0.45 });
            line = line.kids(mark.map(|n| icon(n, 16.0, 1.0, c.primary))).kid(text(&e.label, BODY, c.text).fill_w());
            line = line.kids(more.then(|| icon(if open { "expand_less" } else { "expand_more" }, 18.0, 0.0, c.text_quiet)));
            if e.enabled { line.click(Act::TrayDo(if more { Do::Fold(e.id) } else { Do::Choose(e.id) })) } else { line }
        };
        *out = std::mem::replace(out, col()).kid(line);
        if m.open.contains(&e.id) {
            entries(look, ui, id, &e.kids, m, deep + 1.0, out);
        }
    }
}
