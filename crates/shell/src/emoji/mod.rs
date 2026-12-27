//! The emoji picker, and GIFs beside it

mod view;

pub use view::view;

use crate::act::Act;
use crate::services::emoji::{Emoji, Emojis};
use crate::services::gifs::{self, Gif};
use najm_core::config::Emoji as Settings;
use najm_ui::input::{Key, Sym};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tab {
    #[default]
    Emoji,
    Gifs,
}
#[derive(Clone, Debug)]
pub enum Do {
    Open(Tab),
    Toggle,
    Close,
    Tab(Tab),
    Query(String),
    Skin(u32),
    /// How many fit beside each other
    Columns(usize),
    /// Across and down
    Move(i32, i32),
    Current(usize),
    /// Copy this one, and stay open if that is wanted
    Pick(usize, bool),
    PickCurrent(bool),
    /// These very signs: another skin tone
    PickSign(String),
    ToSection(&'static str),

    Search(u32),
    Found(u32, Result<(Vec<Gif>, String), String>),
    Thumb(String, PathBuf),
    MoreGifs,
    Gif(usize),
    /// To the one beside, above…
    GifMove(i32, i32),
    PickGif(bool),
    Menu(Option<usize>),
    MenuMove(i32),
    MenuAt(usize),
    /// Do the one that is chosen in the menu, or this one
    Act(Option<usize>, bool),
    Made(&'static str, Result<String, String>),
    Done(u32, bool),
    /// Settings, or a page on the web
    Link(&'static str),
}
pub enum Effect {
    In(u64, Do),
    LoadEmojis,
    Copy(String),
    Recent(String),
    Skin(u32),
    Paste,
    Search(String, String, u32),
    Thumbs(Vec<Gif>),
    Make(Gif, &'static str),
    Link(&'static str),
}

pub struct Section {
    pub key: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    group: Option<u32>,
}
const fn section(key: &'static str, name: &'static str, icon: &'static str, group: Option<u32>) -> Section {
    Section { key, name, icon, group }
}
pub const SECTIONS: [Section; 10] = [
    section("recent", "Recent", "schedule", None),
    section("smileys", "Smileys", "sentiment_satisfied", Some(0)),
    section("people", "People", "waving_hand", Some(1)),
    section("nature", "Animals & nature", "pets", Some(3)),
    section("food", "Food & drink", "restaurant", Some(4)),
    section("travel", "Travel & places", "flight", Some(5)),
    section("activities", "Activities", "sports_soccer", Some(6)),
    section("objects", "Objects", "lightbulb", Some(7)),
    section("symbols", "Symbols", "emoji_symbols", Some(8)),
    section("flags", "Flags", "flag", Some(9)),
];

/// What a GIF can be taken as
pub struct Way {
    pub key: &'static str,
    pub name: &'static str,
    pub note: &'static str,
    pub icon: &'static str,
    busy: &'static str,
}
const fn way(key: &'static str, name: &'static str, note: &'static str, icon: &'static str, busy: &'static str) -> Way {
    Way { key, name, note, icon, busy }
}
pub const WAYS: [Way; 7] = [
    way("gif", "GIF", "The animation itself, as a file", "gif_box", "Getting the GIF…"),
    way("link", "Link", "Chats turn it into the GIF", "link", ""),
    way("mp4", "Video", "MP4: much smaller, plays the same", "movie", "Getting the video…"),
    way("sticker", "WhatsApp sticker", "Animated 512 px WebP for WhatsApp’s Create sticker", "sticky_note_2", "Making the sticker…"),
    way("still", "Still sticker", "First frame as a 512 px WebP sticker", "crop_square", "Getting the GIF…"),
    way("tg", "Telegram sticker", "3 s WebM video sticker, for @Stickers", "send", "Making the Telegram sticker…"),
    way("save", "Save", "Keep it in Pictures › GIFs", "download", "Saving…"),
];
pub fn usual_way(s: &Settings) -> usize {
    WAYS.iter().position(|w| w.key == s.gif_copy).unwrap_or(0)
}

/// A line in the list: the name of a section, or emoji beside each other
#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    Head(String, &'static str),
    Signs(std::ops::Range<usize>, &'static str),
}
impl Row {
    pub fn key(&self) -> &'static str {
        match self {
            Self::Head(_, k) | Self::Signs(_, k) => k,
        }
    }
}

/// Where a GIF lies: x, y, width, height and its column
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    col: usize,
}
/// Columns that are filled where they are shortest
pub fn places(all: &[Gif], width: f32) -> (Vec<Place>, f32) {
    const GAP: f32 = 8.0;
    let n = ((width / 210.0).round() as usize).max(2);
    let w = (width - GAP * (n as f32 - 1.0)) / n as f32;
    let mut down = vec![0.0f32; n];
    let one = |g: &Gif| {
        // the first of those that are about as short
        let col = (1..n).fold(0, |c, i| if down[i] < down[c] - 0.5 { i } else { c });
        let h = (w * g.h / g.w.max(1.0)).min(w * 1.6).max(60.0);
        let p = Place { x: col as f32 * (w + GAP), y: down[col], w, h, col };
        down[col] += h + GAP;
        p
    };
    let out = all.iter().map(one).collect();
    (out, down.iter().copied().fold(0.0, f32::max))
}

#[derive(Default)]
pub struct Picker {
    pub open: bool,
    tab: Tab,
    query: String,
    emojis: Option<Arc<Emojis>>,
    recent: Vec<String>,
    /// Those that are shown, as numbers in the whole list
    shown: Vec<usize>,
    rows: Vec<Row>,
    columns: usize,
    current: usize,
    /// Go there: a section, counted so that the same one can be asked for again
    jump: (u32, &'static str),
    turn: u32,

    gifs: Vec<Gif>,
    thumbs: HashMap<String, PathBuf>,
    gif: usize,
    next: String,
    searches: u32,
    loading: bool,
    error: String,
    menu: Option<usize>,
    menu_at: usize,
    /// The one that is being made, and the one that just was
    busy: Option<(String, bool)>,
    done: Option<String>,
    dones: u32,
    status: String,
    failed: bool,
}

impl Picker {
    fn all(&self) -> &[Emoji] {
        self.emojis.as_ref().map_or(&[], |e| &e.list)
    }
    fn focused(&self) -> Option<&Emoji> {
        self.all().get(*self.shown.get(self.current)?)
    }
    pub fn learned(&mut self, e: Arc<Emojis>) {
        self.emojis = Some(e);
        self.lay_out();
    }
    pub fn used_lately(&mut self, r: Vec<String>) {
        // while it is open nothing moves away under the hand
        if !self.open && self.recent != r {
            self.recent = r;
            self.lay_out();
        }
    }

    fn lay_out(&mut self) {
        let columns = self.columns.max(6);
        let q = self.query.trim().to_string();
        let mut parts: Vec<(String, &'static str, Vec<usize>)> = vec![];
        if !q.is_empty() {
            let hits = self.emojis.as_ref().map_or(vec![], |e| e.find_numbers(&q, 400));
            let head = if hits.is_empty() { String::new() } else { format!("{} found", hits.len()) };
            parts.push((head, "results", hits));
        } else {
            for s in &SECTIONS {
                let list = match s.group {
                    Some(g) => (0..self.all().len()).filter(|i| self.all()[*i].group == g).collect(),
                    None => self.recent.iter().filter_map(|r| self.all().iter().position(|e| e.sign == *r)).take(columns * 2).collect(),
                };
                parts.push((s.name.into(), s.key, list));
            }
        }
        (self.shown, self.rows) = (vec![], vec![]);
        for (head, key, list) in parts.into_iter().filter(|p| !p.2.is_empty()) {
            self.rows.push(Row::Head(head, key));
            let start = self.shown.len();
            self.shown.extend(&list);
            self.rows.extend((start..self.shown.len()).step_by(columns).map(|i| Row::Signs(i..(i + columns).min(start + list.len()), key)));
        }
        self.current = self.current.min(self.shown.len().saturating_sub(1));
    }
    fn row_of(&self, i: usize) -> usize {
        self.rows.iter().position(|r| matches!(r, Row::Signs(s, _) if s.contains(&i))).unwrap_or(0)
    }
    fn go(&mut self, dx: i32, dy: i32) {
        if dy == 0 {
            self.current = (self.current as i32 + dx).clamp(0, self.shown.len().saturating_sub(1) as i32) as usize;
            return;
        }
        let at = self.row_of(self.current);
        let Some(Row::Signs(s, _)) = self.rows.get(at) else { return };
        let col = self.current - s.start;
        let signs = |r: &Row| if let Row::Signs(s, _) = r { Some(s.clone()) } else { None };
        let to = if dy > 0 { self.rows[at + 1..].iter().find_map(signs) } else { self.rows[..at].iter().rev().find_map(signs) };
        if let Some(s) = to {
            self.current = (s.start + col).min(s.end - 1);
        }
    }

    /// Look for GIFs, but only when somebody can see them
    fn search(&mut self, s: &Settings, fresh: bool, out: &mut Vec<Effect>) {
        if gifs::key(s).is_empty() {
            self.gifs.clear();
            self.error.clear();
            return;
        }
        if !fresh && (self.loading || self.next.is_empty()) {
            return;
        }
        self.searches += 1;
        self.loading = true;
        self.error.clear();
        let from = if fresh { String::new() } else { self.next.clone() };
        if fresh {
            self.next.clear();
        }
        out.push(Effect::Search(self.query.trim().into(), from, self.searches));
    }
    /// It is copied: close, and type it if that is wanted
    fn finish(&mut self, s: &Settings, out: &mut Vec<Effect>) {
        self.open = false;
        if s.paste {
            out.push(Effect::Paste);
        }
    }
    fn said(&mut self, id: String, words: String, keep: bool, out: &mut Vec<Effect>) {
        (self.busy, self.done, self.status, self.failed) = (None, Some(id), words, false);
        self.dones += 1;
        out.push(Effect::In(650, Do::Done(self.dones, keep)));
    }
    fn make(&mut self, way: usize, keep: bool, out: &mut Vec<Effect>) {
        let Some(g) = self.gifs.get(self.gif).filter(|_| self.busy.is_none()).cloned() else { return };
        let w = &WAYS[way];
        if w.key == "link" {
            out.push(Effect::Copy(g.url.clone()));
            return self.said(g.id, "Link copied".into(), keep, out);
        }
        (self.busy, self.status, self.failed) = (Some((g.id.clone(), keep)), w.busy.into(), false);
        out.push(Effect::Make(g, w.key));
    }

    pub fn act(&mut self, d: Do, s: &Settings) -> Vec<Effect> {
        let mut out = vec![];
        match d {
            Do::Toggle if self.open => self.open = false,
            Do::Toggle => return self.act(Do::Open(Tab::Emoji), s),
            Do::Open(tab) => {
                (self.open, self.tab, self.current, self.menu, self.turn) = (true, tab, 0, None, self.turn + 1);
                self.query.clear();
                self.status.clear();
                self.lay_out();
                if self.emojis.is_none() {
                    out.push(Effect::LoadEmojis);
                }
                if tab == Tab::Gifs {
                    self.search(s, true, &mut out);
                }
            }
            Do::Close => (self.open, self.menu) = (false, None),
            Do::Tab(tab) => {
                (self.tab, self.menu) = (tab, None);
                if tab == Tab::Gifs && self.gifs.is_empty() {
                    self.search(s, true, &mut out);
                }
            }
            Do::Query(q) => {
                (self.query, self.current) = (q, 0);
                self.lay_out();
                if self.tab == Tab::Gifs {
                    self.searches += 1;
                    out.push(Effect::In(380, Do::Search(self.searches)));
                }
            }
            Do::Skin(n) => out.push(Effect::Skin(n % 6)),
            Do::Columns(n) => {
                self.columns = n;
                self.lay_out();
            }
            Do::Move(dx, dy) => (0..dy.abs().max(1)).for_each(|_| self.go(dx, dy.signum())),
            Do::Current(i) => self.current = i,
            Do::PickCurrent(keep) => return self.act(Do::Pick(self.current, keep), s),
            Do::Pick(i, keep) => {
                let Some(e) = self.shown.get(i).and_then(|n| self.all().get(*n)) else { return out };
                out.push(Effect::Copy(e.glyph(s.skin).into()));
                out.push(Effect::Recent(e.sign.clone()));
                if !keep {
                    self.finish(s, &mut out);
                }
            }
            Do::PickSign(sign) => {
                out.push(Effect::Copy(sign));
                self.finish(s, &mut out);
            }
            Do::ToSection(key) => {
                if let Some(Row::Signs(r, _)) = self.rows.iter().find(|r| matches!(r, Row::Signs(_, k) if *k == key)) {
                    self.current = r.start;
                    self.jump = (self.jump.0 + 1, key);
                }
            }

            Do::Search(n) => {
                if n == self.searches {
                    self.search(s, true, &mut out);
                }
            }
            Do::MoreGifs => self.search(s, false, &mut out),
            Do::Found(n, _) if n != self.searches => {}
            Do::Found(_, Err(e)) => (self.loading, self.error) = (false, e),
            Do::Found(_, Ok((list, next))) => {
                self.loading = false;
                // the first answer to a new search replaces what was there
                if self.next.is_empty() {
                    (self.gifs, self.gif, self.menu) = (vec![], 0, None);
                }
                let new: Vec<Gif> = list.into_iter().filter(|g| !self.gifs.iter().any(|o| o.id == g.id)).collect();
                self.gifs.extend(new.iter().cloned());
                self.next = next;
                out.push(Effect::Thumbs(new));
            }
            Do::Thumb(id, file) => drop(self.thumbs.insert(id, file)),
            Do::Gif(i) => {
                if self.menu.is_none() {
                    self.gif = i;
                }
            }
            Do::GifMove(dx, dy) => {
                // whatever the width: which one is beside which stays the same
                let (all, _) = places(&self.gifs, 800.0);
                let Some(p) = all.get(self.gif).copied() else { return out };
                let fits = |q: &Place| match (dx, dy) {
                    (0, d) => q.col == p.col && (q.y - p.y) * d as f32 > 0.0,
                    (d, _) => q.col as i32 == p.col as i32 + d,
                };
                let far = |q: &Place| (q.y + q.h / 2.0 - p.y - p.h / 2.0).abs() + (q.x - p.x).abs();
                let best = all.iter().enumerate().filter(|(_, q)| fits(q)).min_by(|a, b| far(a.1).total_cmp(&far(b.1)));
                self.gif = best.map_or(self.gif, |b| b.0);
            }
            Do::PickGif(keep) => self.make(usual_way(s), keep, &mut out),
            Do::Menu(i) => {
                if let Some(i) = i.filter(|i| *i < self.gifs.len()) {
                    (self.gif, self.menu_at) = (i, usual_way(s));
                }
                self.menu = i;
            }
            Do::MenuMove(by) => self.menu_at = (self.menu_at as i32 + by).rem_euclid(WAYS.len() as i32) as usize,
            Do::MenuAt(i) => self.menu_at = i,
            Do::Act(i, keep) => {
                self.menu = None;
                self.make(i.unwrap_or(self.menu_at).min(WAYS.len() - 1), keep, &mut out);
            }
            Do::Made(how, answer) => {
                let Some((id, keep)) = self.busy.take() else { return out };
                match answer {
                    Ok(place) => {
                        let words = match how {
                            "save" => format!("Saved to {place}"),
                            "sticker" | "still" => "Sticker ready · WhatsApp: 😊 › Stickers › Create, pick it from Pictures › Stickers".into(),
                            "tg" => "Saved and copied: send it to @Stickers".into(),
                            _ => "Copied, paste it anywhere".into(),
                        };
                        self.said(id, words, keep, &mut out);
                    }
                    Err(e) => (self.status, self.failed) = (e, true),
                }
            }
            Do::Done(n, keep) => {
                if n == self.dones {
                    self.done = None;
                    if !keep && self.open {
                        self.finish(s, &mut out);
                    }
                    self.status.clear();
                }
            }
            Do::Link(to) => {
                self.open = false;
                out.push(Effect::Link(to));
            }
        }
        out
    }

    /// Everything here is moved with the arrows, so they never get to the text field
    pub fn first(&self, k: &Key, skin: u32) -> Option<Do> {
        let gifs = self.tab == Tab::Gifs;
        let enter = matches!(k.sym, Sym::Return | Sym::KP_Enter);
        if self.menu.is_some() {
            return Some(match k.sym {
                Sym::Escape | Sym::Left => Do::Menu(None),
                Sym::Down | Sym::Tab => Do::MenuMove(1),
                Sym::Up | Sym::ISO_Left_Tab => Do::MenuMove(-1),
                Sym::Right => Do::Act(None, k.shift),
                _ if enter => Do::Act(None, k.shift),
                _ => {
                    let n = k.text.as_deref().and_then(|t| t.parse::<usize>().ok()).filter(|n| (1..=WAYS.len()).contains(n));
                    // other keys do nothing while it is open
                    n.map_or(Do::MenuMove(0), |n| Do::Act(Some(n - 1), k.shift))
                }
            });
        }
        Some(match k.sym {
            Sym::Menu if gifs => Do::Menu(Some(self.gif)),
            Sym::period if gifs && k.alt => Do::Menu(Some(self.gif)),
            _ if enter && gifs && k.alt => Do::Menu(Some(self.gif)),
            _ if enter && gifs => Do::PickGif(k.shift),
            _ if enter => Do::PickCurrent(k.shift),
            Sym::Escape if !self.query.is_empty() => Do::Query(String::new()),
            Sym::Escape => Do::Close,
            Sym::Tab | Sym::ISO_Left_Tab => Do::Tab(if gifs { Tab::Emoji } else { Tab::Gifs }),
            Sym::t if k.ctrl => Do::Skin(skin + 1),
            Sym::Right if gifs => Do::GifMove(1, 0),
            Sym::Left if gifs => Do::GifMove(-1, 0),
            Sym::Down if gifs => Do::GifMove(0, 1),
            Sym::Up if gifs => Do::GifMove(0, -1),
            Sym::Right => Do::Move(1, 0),
            Sym::Left => Do::Move(-1, 0),
            Sym::Down => Do::Move(0, 1),
            Sym::Up => Do::Move(0, -1),
            Sym::Page_Down => Do::Move(0, 5),
            Sym::Page_Up => Do::Move(0, -5),
            _ => return None,
        })
    }
}

fn act(d: Do) -> Act {
    Act::Emoji(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some() -> (Picker, Settings) {
        let e = |i: u32, group| Emoji { sign: format!("s{i}"), name: format!("sign {i}"), group, ..Emoji::default() };
        let list = (0..20).map(|i| e(i, 0)).chain((20..25).map(|i| e(i, 1))).collect();
        let mut p = Picker { recent: vec!["s7".into(), "gone".into(), "s21".into()], ..Picker::default() };
        p.act(Do::Columns(8), &Settings::default());
        p.learned(Arc::new(Emojis { list }));
        p.act(Do::Open(Tab::Emoji), &Settings::default());
        (p, Settings::default())
    }

    #[test]
    fn goes_over_the_names_of_sections() {
        let (mut p, s) = some();
        assert_eq!(p.rows[..3], [Row::Head("Recent".into(), "recent"), Row::Signs(0..2, "recent"), Row::Head("Smileys".into(), "smileys")]);
        assert_eq!(p.shown[..3], [7, 21, 0]);
        p.act(Do::Move(1, 0), &s);
        p.act(Do::Move(0, 1), &s);
        assert_eq!(p.current, 3, "below the second recent one");
        p.act(Do::Move(0, 5), &s);
        assert_eq!(p.current, 23, "the last row");
        p.act(Do::Move(0, -9), &s);
        assert_eq!(p.current, 1);
        p.act(Do::ToSection("people"), &s);
        assert_eq!((p.current, p.jump), (22, (1, "people")));
    }

    #[test]
    fn picking_closes_or_stays() {
        let (mut p, s) = some();
        let out = p.act(Do::Pick(0, true), &s);
        assert!(matches!(&out[..], [Effect::Copy(c), Effect::Recent(r)] if c == "s7" && r == "s7") && p.open);
        let out = p.act(Do::Pick(0, false), &Settings { paste: true, ..s });
        assert!(matches!(out.last(), Some(Effect::Paste)) && !p.open);
    }

    #[test]
    fn gifs_fill_the_shortest_column() {
        let g = |id: &str, h: f32| Gif { id: id.into(), url: "u".into(), w: 100.0, h, ..Gif::default() };
        let all = [g("a", 100.0), g("b", 50.0), g("c", 100.0), g("d", 100.0)];
        let (p, _) = places(&all, 428.0);
        assert_eq!(p.iter().map(|p| p.col).collect::<Vec<_>>(), [0, 1, 1, 0]);
        let (mut p, mut s) = (Picker { gifs: all.to_vec(), tab: Tab::Gifs, open: true, ..Picker::default() }, Settings::default());
        p.act(Do::GifMove(1, 0), &s);
        assert_eq!(p.gif, 1);
        s.gif_copy = "link".into();
        let out = p.act(Do::PickGif(false), &s);
        assert!(matches!(&out[..], [Effect::Copy(_), Effect::In(_, Do::Done(1, false))]) && p.status == "Link copied");
        p.act(Do::Done(1, false), &s);
        assert!(!p.open);
    }

    #[test]
    fn only_the_last_search_counts() {
        let mut p = Picker::default();
        let s = Settings { klipy_key: "k".into(), ..Settings::default() };
        let old = p.act(Do::Open(Tab::Gifs), &s);
        assert!(old.iter().any(|e| matches!(e, Effect::Search(_, _, 1))));
        p.act(Do::Query("cat".into()), &s);
        let g = Gif { id: "1".into(), ..Gif::default() };
        p.act(Do::Found(1, Ok((vec![g.clone()], "n".into()))), &s);
        assert!(p.gifs.is_empty());
        p.act(Do::Search(p.searches), &s);
        p.act(Do::Found(p.searches, Ok((vec![g.clone()], "n".into()))), &s);
        p.act(Do::MoreGifs, &s);
        p.act(Do::Found(p.searches, Ok((vec![g, Gif { id: "2".into(), ..Gif::default() }], String::new()))), &s);
        assert_eq!(p.gifs.len(), 2);
        assert!(p.act(Do::MoreGifs, &s).is_empty(), "that was all");
    }
}
