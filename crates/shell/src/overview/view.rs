use super::{Do, LABEL, Life, Overview, act, number, place, slots};
use crate::act::Act;
use crate::app::{Look, Shape};
use crate::services::apps;
use crate::services::hypr::{Space, Win};
use crate::theme::{BODY, SMALL};
use crate::widgets::input;
use najm_ui::anim::{Curve, EMPHASIZED, EXPRESSIVE, Id, Tween};
use najm_ui::el::{El, FieldLook, Ui, icon, image, row, stack, text};
use najm_ui::images::{Fit, Source};
use najm_ui::paint::{Color, Rect};
use najm_ui::text::{BOLD, DEMI, MEDIUM, Type};

const ROUND: f32 = 20.0;

fn black(a: f32) -> Color {
    Color([0.0, 0.0, 0.0, a])
}

pub fn view(look: &Look, ui: &mut Ui<Act>) -> El<Act> {
    let (o, c, id, size) = (&look.s.overview, &look.c, Id::new("overview"), ui.size);
    let to = if o.life == Life::Leaving { 0.0 } else { 1.0 };
    let k = ui.glide_in(id.with("zoom"), 0.0, to, Tween::new(if to > 0.0 { 460.0 } else { 340.0 } * look.m.pace, EMPHASIZED));
    // NOTE: At both ends it lies exactly over the desktop, so the change from one to the other isn't seen. On
    // the way out it waits a little: below it the workspaces are still sliding into place.
    let fade = if to > 0.0 { Tween::new(60.0, Curve::Linear) } else { Tween::new(130.0, Curve::Linear).after(210.0 * look.m.pace) };
    let seen = ui.glide_in(id.with("seen"), 0.0, to, fade);
    if to == 0.0 && k <= 0.002 && seen <= 0.002 {
        ui.emit(act(Do::Gone));
    }
    let places = slots(o.spaces.len(), size);
    let centre = o.spaces.iter().position(|s| s.id == o.centre).and_then(|i| places.get(i)).copied().unwrap_or(Rect::new(0.0, 0.0, size.0, size.1));

    // NOTE: One camera for everything: it starts so close to one workspace that it fills the screen.
    let near = (size.0 / centre.w).powf(1.0 - k);
    let full = size.0 / centre.w;
    let lean = if full > 1.001 { (near - 1.0) / (full - 1.0) } else { 0.0 };
    let (ax, ay) = (centre.x + centre.w / 2.0 - size.0 / 2.0, centre.y + centre.h / 2.0 - size.1 / 2.0);
    let shift = (-ax * full * lean, -ay * full * lean);

    let wall = look.s.walls.still();
    let mut stage = stack().fill_w().fill_h();
    for (s, r) in o.spaces.iter().zip(&places) {
        stage = stage.kid(card(look, ui, id.with(("space", s.id)), s, *r, wall.as_ref()).float((0.0, 0.0), (r.x, r.y)));
    }
    stage = stage.kids(ring(look, ui, id.with("ring"), o, &places));
    if let (Some(p), true) = (&wall, lean > 0.01) {
        let whole = image(Source::File(p.clone()), Fit::Cover).sized(size.0, size.1).scale(1.0 / full).opacity((lean * 2.0).min(1.0));
        stage = stage.kid(whole.float((0.0, 0.0), (ax, ay)));
    }
    let found: Vec<&str> = o.found().iter().map(|w| w.address.as_str()).collect();
    let picked = o.picked().map(|w| w.address.as_str());
    let mut above = None;
    for (s, r) in o.spaces.iter().zip(&places) {
        for (w, _) in &s.windows {
            let state = State { dim: o.searching() && !found.contains(&w.address.as_str()), picked: picked == Some(&w.address) };
            let (e, front) = window(look, ui, id.with(("window", &w.address)), s, w, *r, state);
            if front { above = Some(e) } else { stage = stage.kid(e) }
        }
    }
    let stage = stage.kids(above).scale(near).shift(shift.0, shift.1);

    let back = stack().fill_w().fill_h().click(act(Do::Close)).bg(c.surface);
    let soft = wall.as_ref().map(|p| Source::Blurred(look.s.walls.small(p)));
    // NOTE: The sharp one is there at once, it is the wallpaper itself. The soft one takes a moment.
    let ready = soft.as_ref().is_some_and(|s| ui.ready(s, None, Fit::Cover));
    let blur = ui.glide(id.with("blur"), if ready { 1.0 } else { 0.0 }, Tween::new(200.0, Curve::Linear));
    let back = back.kids(wall.map(|p| image(Source::File(p), Fit::Cover).fill_w().fill_h()));
    let back = back.kids(soft.map(|s| image(s, Fit::Cover).fill_w().fill_h().opacity(blur))).kid(stack().fill_w().fill_h().bg(c.surface.alpha(0.5 * k.clamp(0.0, 1.0))));
    let top = search(look, ui, id.with("search"), o, found.len());
    let top = top.opacity(k.clamp(0.0, 1.0)).float((0.5, 0.0), (0.0, 34.0 - (1.0 - k) * 60.0));
    stack().fill_w().fill_h().id(id).scroll(|by| act(Do::Step(if by < 0.0 { 1 } else { -1 }, 0))).opacity(seen).kid(back).kid(stage).kid(top)
}

fn search(look: &Look, ui: &mut Ui<Act>, id: Id, o: &Overview, found: usize) -> El<Act> {
    let c = &look.c;
    let field = id.with("field");
    if o.open() {
        ui.focus(field);
    }
    let none = o.searching() && found == 0;
    let shape = if none { Shape::Ghostish } else if o.searching() { Shape::Cookie9Sided } else { Shape::SoftBurst };
    let tone = ui.tint(id.with("tone"), if none { c.error_container } else { c.primary }, look.m.medium_ms());
    let turn = ui.glide(id.with("turn"), o.query.chars().count() as f32 * 24.0, look.m.island());
    let plate = ui.shape(id.with("lens"), shape, 38.0, tone, look.m.island()).turn(turn);
    let lens = stack().sized(38.0, 38.0).centered().kid(plate).kid(icon(if none { "search_off" } else { "search" }, 20.0, 1.0, if none { c.on_error_container } else { c.on_primary }));
    let how = FieldLook { text: Type { size: 17.0, ..BODY }, ink: c.text, hint: "Find a window".into(), hint_ink: c.text_quiet, accent: c.primary };
    let words = input(look, ui, field, &o.query, how, |t| act(Do::Query(t)));
    let count = o.searching().then(|| text(found.to_string(), Type { weight: DEMI, ..BODY }, c.text_quiet));
    let line = row().sized(420.0, 52.0).pad([7.0, 0.0, 14.0, 0.0]).gap(12.0).middle().round(26.0).bg(c.surface_container.alpha(0.94)).solid().id(id.with("bar"));
    line.shadow(24.0, black(0.3)).kid(lens).kid(words).kids(count)
}

fn space_name(s: &Space) -> String {
    match s.name.strip_prefix("special:") {
        Some("minimized") => "Hidden".into(),
        Some(n) => n.chars().take(1).flat_map(char::to_uppercase).chain(n.chars().skip(1)).collect(),
        None if s.id < 0 => "Special".into(),
        None => s.name.clone(),
    }
}

fn card(look: &Look, ui: &mut Ui<Act>, id: Id, s: &Space, r: Rect, wall: Option<&std::path::PathBuf>) -> El<Act> {
    let (o, c, m) = (&look.s.overview, &look.c, &look.m);
    let (here, empty) = (s.id == look.s.desk.focused(), s.windows.is_empty());
    let target = o.drag.as_ref().is_some_and(|d| o.over == Some(s.id) && o.space_of(&d.window) != Some(s.id));
    let lit = ui.glide(id.with("lit"), if target { 1.0 } else { 0.0 }, m.fast());

    let mut inside = stack().sized(r.w, r.h).round(ROUND).clip().bg(c.surface_container_high).centered();
    if empty && !here {
        let size = ui.glide(id.with("plus"), if target || ui.hot(id) { 74.0 } else { 58.0 }, m.island());
        let plate = ui.shape(id.with("plate"), Shape::Cookie9Sided, 74.0, if target { c.primary } else { c.surface_container_highest }, m.island()).scale(size / 74.0);
        inside = inside.opacity(0.75).kid(stack().sized(74.0, 74.0).centered().kid(plate).kid(icon("add", 28.0, 0.0, if target { c.on_primary } else { c.text_quiet })));
    } else {
        inside = inside.kids(wall.map(|p| {
            let (p, px) = (Source::File(p.clone()), |v: f32| (v * ui.fonts.scale).round().max(1.0) as u32);
            let size = (px(r.w), px(r.h));
            if ui.ready(&p, Some(size), Fit::Cover) {
                return image(p, Fit::Cover).sized(r.w, r.h);
            }
            let (w, h) = ui.size;
            stack().sized(r.w, r.h).kid(image(p, Fit::Cover).sized(w, h).scale(r.w / w).float((0.0, 0.0), ((r.w - w) / 2.0, (r.h - h) / 2.0)))
        }));
        inside = inside.kids((s.id < 0).then(|| stack().sized(r.w, r.h).bg(black(0.35))));
    }
    inside = inside.kids((lit > 0.0).then(|| stack().sized(r.w, r.h).bg(c.primary.alpha(0.28 * lit))));

    let (bg, ink) = if here { (c.primary, c.on_primary) } else { (c.surface_container.alpha(0.9), c.text) };
    let count = s.windows.len();
    let mut chip = row().h(26.0).pad_xy(11.0, 0.0).gap(7.0).middle().round(13.0).bg(bg);
    chip = chip.kids((s.id < 0).then(|| icon(if s.name.ends_with("minimized") { "visibility_off" } else { "star" }, 14.0, 1.0, ink)));
    chip = chip.kid(text(if empty && !here { format!("{} · new", s.id) } else { space_name(s) }, Type { weight: BOLD, ..BODY }, ink));
    chip = chip.kids((count > 0).then(|| text(if count == 1 { "1 window".into() } else { format!("{count} windows") }, SMALL, ink.fade(0.75))));

    let whole = stack().sized(r.w, r.h + LABEL).id(id).enter(act(Do::Over(s.id, true))).leave(act(Do::Over(s.id, false))).click(act(Do::Go(s.id)));
    whole.kid(stack().sized(r.w, r.h).round(ROUND).shadow(30.0, black(0.35)).kid(inside)).kid(chip.float((0.5, 1.0), (0.0, -4.0)))
}

fn ring(look: &Look, ui: &mut Ui<Act>, id: Id, o: &Overview, places: &[Rect]) -> Option<El<Act>> {
    let r = places.get(o.spaces.iter().position(|s| s.id == o.chosen)?)?;
    let t = Tween::new(320.0 * look.m.pace, EMPHASIZED);
    let (x, y) = (ui.glide(id.with("x"), r.x, t), ui.glide(id.with("y"), r.y, t));
    let seen = ui.glide(id.with("seen"), if o.open() && !o.searching() { 1.0 } else { 0.0 }, look.m.fast());
    Some(stack().sized(r.w + 10.0, r.h + 10.0).round(ROUND + 5.0).edge(3.0, look.c.primary).opacity(seen).float((0.0, 0.0), (x - 5.0, y - 5.0)))
}

struct State {
    dim: bool,
    picked: bool,
}

// NOTE: Also says whether it belongs above everything, because it is in the hand.
fn window(look: &Look, ui: &mut Ui<Act>, id: Id, s: &Space, w: &Win, slot: Rect, state: State) -> (El<Act>, bool) {
    let (o, c, m) = (&look.s.overview, &look.c, &look.m);
    let scale = slot.w / s.area.2.max(1) as f32;
    let own = place(s, w, slot);
    let held = o.drag.as_ref().filter(|d| d.window == w.address);
    // NOTE: What would change places with the one in the hand is already there, before it is let go.
    let gives = o.drag.as_ref().filter(|d| o.partner(&d.window).is_some_and(|p| p.address == w.address));
    let goes = gives.and_then(|d| s.windows.iter().find(|x| x.0.address == d.window)).map_or(own, |x| place(s, &x.0, slot));

    let lift = ui.glide(id.with("lift"), if held.is_some() { 1.0 } else { 0.0 }, Tween::new(if held.is_some() { 180.0 } else { 420.0 } * m.pace, Curve::OutCubic));
    let small = 1.0 - 0.26 * lift;
    let by = held.map_or((0.0, 0.0), |d| d.by);
    let pointer = ui.pointer_in(Id::new("overview")).unwrap_or((own.x, own.y));
    let press = (pointer.0 - by.0, pointer.1 - by.1);
    // NOTE: It shrinks around the spot it was taken by, so that spot never leaves the pointer.
    let grip = held.map_or((0.0, 0.0), |_| ((press.0 - own.x - own.w / 2.0) * (1.0 - small), (press.1 - own.y - own.h / 2.0) * (1.0 - small)));
    // NOTE: In the hand it is where the hand is. Only what is let go, or makes room, takes its time.
    let t = if held.is_some() { Tween::new(0.0, Curve::Linear) } else { Tween::new(460.0 * m.pace, EXPRESSIVE) };
    let (x, y) = (ui.glide(id.with("x"), goes.x + by.0 + grip.0, t), ui.glide(id.with("y"), goes.y + by.1 + grip.1, t));
    let t = Tween::new(420.0 * m.pace, EMPHASIZED);
    let (ww, wh) = (ui.glide(id.with("w"), goes.w, t), ui.glide(id.with("h"), goes.h, t));
    let sway = if lift > 0.0 { ui.jelly(id.with("sway"), (x, y), 0.35 * lift * look.s.settings.motion.deform) } else { [1.0, 0.0, 0.0, 1.0] };

    let hot = ui.hot(id) && o.open() && o.drag.is_none();
    let near = ui.glide(id.with("near"), if hot || state.picked { 1.0 } else { 0.0 }, m.fast());
    let seen = ui.glide(id.with("seen"), if state.dim { 0.18 } else { 1.0 }, m.fast());
    let round = (look.s.settings.look.rounding as f32 * scale).clamp(5.0, 14.0);

    let far = ui.now_at(Id::new("overview").with("zoom")).map_or(1.0, |k| (k * 2.0 - 1.0).clamp(0.0, 1.0));
    let app = apps::of_class(look.s.launcher.apps(), &w.class);
    let face = |size: f32| {
        let own = app.and_then(|a| look.s.icons.find(&a.icon)).or_else(|| look.s.icons.find(&w.class));
        own.map_or_else(|| icon("widgets", size, 0.0, c.text), |i| image(i, Fit::Contain).sized(size, size))
    };
    let mut e = stack().sized(ww, wh).round(round).shadow(10.0 + 24.0 * lift, black(0.35)).id(id);
    let n = number(&w.address);
    e = match o.shots.get(&n) {
        Some(shot) => e.kid(image(Source::Live(n, shot.frame, shot.pixels.clone()), Fit::Cover).sized(ww, wh).round(round)).kid(face((wh * 0.2).clamp(16.0, 34.0)).opacity(far).float((0.5, 1.0), (0.0, -7.0))),
        None => e.bg(c.surface_container).centered().kid(face((wh * 0.4).clamp(16.0, 56.0))),
    };
    if near > 0.0 {
        e = e.kid(stack().sized(ww, wh).round(round).edge(2.5, c.primary.fade(near)));
        let words = if w.title.is_empty() { &w.class } else { &w.title };
        let width = (ui.text_width(words, &BODY).ceil() + 1.0).min((slot.w * 0.8).max(120.0));
        let pill = row().h(26.0).pad_xy(11.0, 0.0).middle().round(13.0).bg(c.surface_container_highest).kid(text(words, Type { weight: MEDIUM, ..BODY }, c.text).w(width));
        e = e.kid(pill.opacity(near).float((0.5, 0.0), (0.0, -13.0)));
    }
    if hot && ww > 70.0 {
        let id = id.with("quit");
        let bg = ui.tint(id.with("bg"), if ui.hot(id) { c.error } else { c.surface_container_highest }, m.fast_ms());
        let ink = if ui.hot(id) { c.surface } else { c.text };
        e = e.kid(stack().sized(26.0, 26.0).round(13.0).bg(bg).centered().id(id).click(act(Do::Quit(w.address.clone()))).kid(icon("close", 16.0, 0.0, ink)).float((1.0, 0.0), (-6.0, 18.0)));
    }
    let name = w.address.clone();
    e = e.click(act(Do::Take(name.clone()))).middle_click(act(Do::Quit(name.clone()))).pull(move |p| act(Do::Drag(name.clone(), (p.x, p.y), (press.0 + p.x, press.1 + p.y), p.done)));
    let e = e.jelly(sway).scale((1.0 + 0.02 * near) * small).opacity(seen).float((0.0, 0.0), (x, y));
    (e, lift > 0.01)
}
