//! Wallpapers in a row, for choosing one without leaving the launcher (or under the clock)

use super::Do as WallDo;
use crate::act::Act;
use crate::app::Look;
use crate::services::walls::Wall;
use najm_ui::anim::{Curve, Id, Tween};
use najm_ui::el::{El, Ui, icon, row, stack};
use najm_ui::images::{Fit, Source};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub enum Do {
    /// Look for this: words of a name, "animated", "still"
    Find(String),
    Step(i32),
    Jump(usize),
    First,
    Last,
    /// The pointer moved over them
    Over,
    /// It came onto this one, or left it
    On(usize, bool),
    /// It is still there
    Held(u32),
    LookSoon(u32),
    Apply(Option<usize>),
}

#[derive(Default)]
pub struct Strip {
    pub words: String,
    pub items: Vec<Wall>,
    pub index: usize,
    hover: Option<usize>,
    holds: u32,
    looks: u32,
}
pub enum Out {
    In(u64, Do),
    Preview(Option<String>),
    Chosen(String),
}

impl Strip {
    pub fn focused(&self) -> Option<&Wall> {
        self.items.get(self.index)
    }
    pub fn listed(&mut self, all: &Arc<[Wall]>, used: &str) {
        let is = |w: &str, all: &[&str]| all.contains(&w);
        let (mut video, mut name) = (None, vec![]);
        for w in self.words.split_whitespace() {
            if is(w, &["animated", "animation", "video", "videos", "live", "moving"]) {
                video = Some(true);
            } else if is(w, &["image", "images", "still", "stills", "static", "picture", "pictures"]) {
                video = Some(false);
            } else {
                name.push(w);
            }
        }
        let name = name.join(" ");
        let kind = all.iter().filter(|w| video.is_none_or(|v| v == w.video)).cloned();
        self.items = crate::launcher::rank(&name, kind, |w, look| look(&w.name));
        // With nothing to look for it starts at the one in use
        let at = self.items.iter().position(|w| w.path == used).filter(|_| self.words.is_empty());
        self.index = at.unwrap_or(0);
    }
    fn go(&mut self, i: usize) -> Vec<Out> {
        self.index = i.min(self.items.len().saturating_sub(1));
        self.looks += 1;
        vec![Out::In(220, Do::LookSoon(self.looks))]
    }
    pub fn act(&mut self, d: Do, all: &Arc<[Wall]>, used: &str, preview: bool) -> Vec<Out> {
        let n = self.items.len() as i32;
        match d {
            Do::Find(words) => {
                self.words = words;
                self.listed(all, used);
                self.go(self.index)
            }
            Do::Step(_) | Do::First | Do::Last if n == 0 => vec![],
            Do::Step(by) => self.go((self.index as i32 + by).rem_euclid(n) as usize),
            Do::First => self.go(0),
            Do::Last => self.go(n as usize - 1),
            Do::Jump(i) => self.go(i),
            Do::Over => vec![],
            Do::On(i, on) => {
                self.holds += 1;
                self.hover = on.then_some(i);
                if on && i != self.index { vec![Out::In(180, Do::Held(self.holds))] } else { vec![] }
            }
            Do::Held(turn) => match self.hover.filter(|_| turn == self.holds) {
                Some(i) => self.go(i),
                None => vec![],
            },
            Do::LookSoon(turn) => {
                let show = self.focused().filter(|w| preview && w.path != used).map(|w| w.path.clone());
                if turn == self.looks { vec![Out::Preview(show)] } else { vec![] }
            }
            Do::Apply(i) => {
                self.index = i.unwrap_or(self.index);
                self.focused().map(|w| Out::Chosen(w.path.clone())).into_iter().collect()
            }
        }
    }
}

pub fn act(d: Do) -> Act {
    Act::Wall(WallDo::Strip(d))
}

/// `dock` makes them swell under the pointer, like a dock does
pub fn view(look: &Look, ui: &mut Ui<Act>, id: Id, s: &Strip, (w, h): (f32, f32), room: (f32, f32), dock: bool) -> El<Act> {
    let (c, m, gap) = (&look.c, &look.m, if dock { 8.0 } else { 12.0 });
    let step = w + gap;
    let long = s.items.len() as f32 * step - gap;
    // The chosen one is in the middle, as far as the ends let it
    let to = (s.index as f32 * step + w / 2.0 - room.0 / 2.0).clamp(0.0, (long - room.0).max(0.0));
    let x = ui.glide(id.with("x"), to, Tween::new(300.0 * m.pace, Curve::InOutQuad)).round();
    let pointer = ui.pointer_in(id).map(|p| p.0 + x);

    let mut all = stack().sized(room.0, room.1).clip().id(id).over(act(Do::Over)).scroll(|steps| act(Do::Step(if steps < 0.0 { 1 } else { -1 })));
    let mut cards: Vec<(f32, El<Act>)> = vec![];
    for (i, wall) in s.items.iter().enumerate() {
        let left = i as f32 * step;
        if left + w < x - step || left > x + room.0 + step {
            continue;
        }
        let id = id.with(("card", &wall.path));
        let on = i == s.index;
        let near = match pointer {
            Some(p) if dock => (1.0 - (p - left - w / 2.0).abs() / (w * 1.6)).max(0.0),
            _ => on as u8 as f32,
        };
        let size = ui.glide(id.with("size"), 1.0 + if dock { 0.45 } else { 0.12 } * near, m.fast());
        let rim = ui.glide(id.with("rim"), if on { 3.0 } else { 0.0 }, m.fast());
        let (radius, inset) = (if dock { 14.0 } else { 18.0 }, if on { 3.0 } else { 0.0 });
        let mut card = stack().sized(w, h).round(radius).bg(c.surface_container_highest).edge(rim, c.primary).id(id);
        if let Some(t) = &wall.thumb {
            let (iw, ih) = (w - inset * 2.0, h - inset * 2.0);
            // loaded once, however much it swells
            let source = Source::File(t.clone());
            let there = ui.ready(&source, Some(((w * 1.5) as u32, (h * 1.5) as u32)), Fit::Cover);
            let seen = ui.glide(id.with("seen"), if there { 1.0 } else { 0.0 }, m.fast());
            let round = radius - inset;
            let line = move |r| najm_ui::paint::rounded(r, round);
            let picture = najm_ui::el::cut(source, ((w * 1.5) as u32, (h * 1.5) as u32), line);
            card = card.kid(picture.sized(iw, ih).opacity(seen).float((0.0, 0.0), (inset, inset)));
        }
        let dot = |bg, name, fill, ink| stack().sized(22.0, 22.0).round(11.0).bg(bg).centered().kid(icon(name, 15.0, fill, ink));
        let marks = row().gap(4.0).kids(wall.video.then(|| dot(c.surface.fade(0.85), "play_arrow", 1.0, c.text)));
        let marks = marks.kids((wall.path == look.s.settings.wallpaper.path).then(|| dot(c.primary, "check", 0.0, c.on_primary)));
        card = card.kid(marks.float((0.0, 1.0), (7.0, -7.0)));
        card = card.click(act(Do::Apply(Some(i)))).enter(act(Do::On(i, true))).leave(act(Do::On(i, false)));
        // in a dock they grow upwards
        let up = if dock { (size - 1.0) * h / 2.0 } else { 0.0 };
        cards.push((near, card.scale(size).shift(0.0, -up).float((0.0, 0.0), (left - x, room.1 - h - 4.0))));
    }
    cards.sort_by(|a, b| a.0.total_cmp(&b.0));
    all = all.kids(cards.into_iter().map(|c| c.1));
    all
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_by_name_and_kind() {
        let wall = |n: &str, video| Wall { path: format!("/{n}"), name: n.into(), video, thumb: None };
        let all: Arc<[Wall]> = [wall("Moon", true), wall("Lake", false), wall("Moonlit lake", false), wall("Rain", true)].into();
        let mut s = Strip::default();
        let mut find = |words: &str| {
            s.act(Do::Find(words.into()), &all, "/Lake", true);
            (s.items.iter().map(|w| w.name.clone()).collect::<Vec<_>>(), s.index)
        };
        assert_eq!(find("").1, 1, "it starts at the one in use");
        assert_eq!(find("moon").0, ["Moon", "Moonlit lake"]);
        assert_eq!(find("still moon").0, ["Moonlit lake"]);
        assert_eq!(find("animated").0, ["Moon", "Rain"]);
        s.act(Do::Step(-1), &all, "/Lake", true);
        assert_eq!(s.index, 1);
        assert!(matches!(&s.act(Do::Apply(None), &all, "", true)[..], [Out::Chosen(p)] if p == "/Rain"));
    }
}
