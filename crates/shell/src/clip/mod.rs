//! The clipboard: everything that was copied, to find and to use again

mod view;

pub use view::view;

use crate::act::Act;
use crate::services::clip::{Entry, Kind};
use najm_ui::input::{Key, Sym};
use najm_ui::paint::Color;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub enum Do {
    Toggle,
    Open,
    Close,
    Query(String),
    Filter(Filter),
    Cycle(i32),
    Step(i32),
    Click(usize),
    Pick,
    Forget(Option<usize>),
    Pin,
    /// Open a link or a file, edit a picture
    Use,
    Clear,

    List(Arc<[Entry]>),
    Whole(i64, String),
    /// Something changed: look again
    Again,
}
pub enum Effect {
    List,
    Whole(i64),
    Change(Vec<String>),
    Run(Vec<String>),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Filter {
    #[default]
    All,
    Pinned,
    Of(Kind),
}
pub const FILTERS: [(Filter, &str, &str); 8] = [
    (Filter::All, "All", "apps"),
    (Filter::Pinned, "Pinned", "push_pin"),
    (Filter::Of(Kind::Text), "Text", "notes"),
    (Filter::Of(Kind::Link), "Links", "link"),
    (Filter::Of(Kind::Image), "Images", "image"),
    (Filter::Of(Kind::Code), "Code", "code"),
    (Filter::Of(Kind::Colour), "Colours", "palette"),
    (Filter::Of(Kind::File), "Files", "folder"),
];

#[derive(Default)]
pub struct Clips {
    pub open: bool,
    all: Arc<[Entry]>,
    /// Numbers of those that fit, in `all`
    results: Vec<usize>,
    query: String,
    filter: Filter,
    current: usize,
    /// All of the one that is looked at, once it is there
    whole: Option<(i64, String)>,
    asked: Option<i64>,
    clicked: Option<(usize, Instant)>,
    /// New with every opening: it starts at the top
    turn: u32,
}

/// Two clicks within this are one double click
const DOUBLE: Duration = Duration::from_millis(400);

impl Entry {
    fn fits(&self, f: Filter) -> bool {
        match f {
            Filter::All => true,
            Filter::Pinned => self.pinned,
            Filter::Of(k) => self.kind == k,
        }
    }
    /// The colour it is, if it is one
    pub fn colour(&self) -> Option<Color> {
        let s = self.text.trim();
        if let Some(rest) = s.to_lowercase().strip_prefix("rgb") {
            let n: Vec<f32> = rest.split(|c: char| !c.is_ascii_digit() && c != '.').filter_map(|v| v.parse().ok()).collect();
            return (n.len() >= 3).then(|| Color([n[0] / 255.0, n[1] / 255.0, n[2] / 255.0, 1.0]));
        }
        let hex = s.trim_start_matches('#');
        if hex.len() == 3 {
            return Color::hex(&format!("#{}", hex.chars().flat_map(|c| [c, c]).collect::<String>()));
        }
        Color::hex(&format!("#{}", hex.get(..6)?))
    }
    /// "github.com"
    pub fn host(&self) -> &str {
        let t = self.text.trim();
        let after = t.split_once("://").map_or(t, |p| p.1);
        let host = after.split(['/', '?', '#']).next().unwrap_or(after);
        host.strip_prefix("www.").unwrap_or(host)
    }
}

impl Clips {
    fn entry(&self) -> Option<&Entry> {
        self.all.get(*self.results.get(self.current)?)
    }
    fn count(&self, f: Filter) -> usize {
        self.all.iter().filter(|e| e.fits(f)).count()
    }
    fn look(&mut self) {
        let q = self.query.trim().to_lowercase();
        let has = |e: &Entry| q.is_empty() || e.text.to_lowercase().contains(&q) || e.kind == Kind::Image && "image picture".contains(&q);
        self.results = (0..self.all.len()).filter(|i| self.all[*i].fits(self.filter) && has(&self.all[*i])).collect();
        self.current = self.current.min(self.results.len().saturating_sub(1));
    }
    /// A long one comes in two parts: its beginning at once, all of it when somebody looks
    fn read(&mut self) -> Vec<Effect> {
        let Some((id, long)) = self.entry().map(|e| (e.id, e.kind != Kind::Image && e.chars > e.text.chars().count())) else { return vec![] };
        if !long || self.asked == Some(id) {
            return vec![];
        }
        self.asked = Some(id);
        vec![Effect::Whole(id)]
    }
    fn text(&self) -> &str {
        match (&self.whole, self.entry()) {
            (Some((id, t)), Some(e)) if *id == e.id => t,
            (_, Some(e)) => &e.text,
            _ => "",
        }
    }
    fn change(&self, what: &str, id: i64) -> Effect {
        Effect::Change(vec!["clip".into(), what.into(), id.to_string()])
    }

    pub fn act(&mut self, d: Do) -> Vec<Effect> {
        match d {
            Do::Toggle => return self.act(if self.open { Do::Close } else { Do::Open }),
            Do::Open => {
                (self.open, self.filter, self.current, self.turn) = (true, Filter::All, 0, self.turn + 1);
                self.query.clear();
                self.look();
                return vec![Effect::List];
            }
            Do::Close => self.open = false,
            Do::Query(q) => {
                self.query = q;
                self.look();
            }
            Do::Filter(f) => {
                (self.filter, self.current) = (f, 0);
                self.look();
            }
            Do::Cycle(by) => {
                let there: Vec<Filter> = FILTERS.iter().map(|f| f.0).filter(|f| *f == Filter::All || self.count(*f) > 0).collect();
                let at = there.iter().position(|f| *f == self.filter).unwrap_or(0) as i32;
                return self.act(Do::Filter(there[(at + by).rem_euclid(there.len() as i32) as usize]));
            }
            Do::Step(by) => self.current = (self.current as i32 + by).clamp(0, self.results.len().saturating_sub(1) as i32) as usize,
            Do::Click(i) => {
                self.current = i;
                if self.clicked.replace((i, Instant::now())).is_some_and(|(j, at)| i == j && at.elapsed() < DOUBLE) {
                    return self.act(Do::Pick);
                }
            }
            Do::Pick => {
                self.open = false;
                return self.entry().map(|e| self.change("copy", e.id)).into_iter().collect();
            }
            Do::Forget(i) => {
                let Some(id) = i.or(Some(self.current)).and_then(|i| self.results.get(i)).map(|i| self.all[*i].id) else { return vec![] };
                self.all = self.all.iter().filter(|e| e.id != id).cloned().collect();
                self.look();
                return vec![self.change("rm", id)];
            }
            Do::Pin => {
                let Some(id) = self.entry().map(|e| e.id) else { return vec![] };
                self.all = self.all.iter().map(|e| if e.id == id { Entry { pinned: !e.pinned, ..e.clone() } } else { e.clone() }).collect();
                self.look();
                return vec![self.change("pin", id)];
            }
            Do::Use => {
                let Some(e) = self.entry() else { return vec![] };
                let t = e.text.trim();
                let run = match e.kind {
                    Kind::Link if t.starts_with("www.") => vec!["xdg-open".into(), format!("https://{t}")],
                    Kind::Link => vec!["xdg-open".into(), t.into()],
                    Kind::File => vec!["xdg-open".into(), crate::services::walls::whole(t.trim_start_matches("file://")).to_string_lossy().into_owned()],
                    Kind::Image => vec!["swappy".into(), "-f".into(), e.path.clone()],
                    _ => return vec![],
                };
                self.open = false;
                return vec![Effect::Run(run)];
            }
            Do::Clear => {
                self.all = self.all.iter().filter(|e| e.pinned).cloned().collect();
                self.look();
                return vec![Effect::Change(vec!["clip".into(), "clear".into()])];
            }

            Do::List(all) => {
                // The one that was looked at stays looked at
                let id = self.entry().map(|e| e.id).filter(|_| self.current > 0);
                self.all = all;
                self.look();
                if let Some(at) = id.and_then(|id| self.results.iter().position(|i| self.all[*i].id == id)) {
                    self.current = at;
                }
            }
            Do::Whole(id, t) => self.whole = Some((id, t)),
            Do::Again => return if self.open { vec![Effect::List] } else { vec![] },
        }
        if self.open { self.read() } else { vec![] }
    }

    pub fn key(&self, k: &Key) -> Option<Do> {
        Some(match k.sym {
            Sym::Escape if !self.query.is_empty() => Do::Query(String::new()),
            Sym::Escape => Do::Close,
            Sym::Down => Do::Step(1),
            Sym::Up => Do::Step(-1),
            Sym::Page_Down => Do::Step(8),
            Sym::Page_Up => Do::Step(-8),
            Sym::ISO_Left_Tab => Do::Cycle(-1),
            Sym::Tab => Do::Cycle(if k.shift { -1 } else { 1 }),
            Sym::Return | Sym::KP_Enter => Do::Pick,
            Sym::p if k.ctrl => Do::Pin,
            Sym::o if k.ctrl => Do::Use,
            _ => return None,
        })
    }
    /// Keys that mean something else here than in a text field
    pub fn first(&self, k: &Key) -> Option<Do> {
        (k.sym == Sym::Delete).then_some(Do::Forget(None))
    }
}

fn act(d: Do) -> Act {
    Act::Clip(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: i64, kind: Kind, text: &str) -> Entry {
        Entry { id, kind, text: text.into(), chars: text.chars().count(), ..Entry::default() }
    }
    fn some() -> Clips {
        let mut c = Clips::default();
        c.act(Do::Open);
        c.act(Do::List([entry(1, Kind::Text, "Hello there"), entry(2, Kind::Link, "https://www.github.com/x?y"), entry(3, Kind::Image, ""), entry(4, Kind::Colour, "#88C0D0")].into()));
        c
    }

    #[test]
    fn finds_and_filters() {
        let mut c = some();
        c.act(Do::Query("PICT".into()));
        assert_eq!(c.entry().unwrap().id, 3);
        c.act(Do::Query(String::new()));
        c.act(Do::Cycle(-1));
        assert_eq!((c.filter, c.entry().unwrap().id), (Filter::Of(Kind::Colour), 4));
        c.act(Do::Cycle(1));
        assert_eq!((c.filter, c.results.len()), (Filter::All, 4));
    }

    #[test]
    fn what_is_forgotten_is_gone_at_once() {
        let mut c = some();
        c.act(Do::Step(9));
        assert!(matches!(&c.act(Do::Forget(None))[..], [Effect::Change(a)] if a[..] == ["clip", "rm", "4"]));
        assert_eq!((c.results.len(), c.current), (3, 2));
        c.act(Do::Step(-1));
        c.act(Do::List([entry(9, Kind::Text, "new"), entry(1, Kind::Text, "Hello there"), entry(2, Kind::Link, "x"), entry(3, Kind::Image, "")].into()));
        assert_eq!(c.entry().unwrap().id, 2, "still the same one");
    }

    #[test]
    fn long_ones_are_read_when_looked_at() {
        let mut c = Clips::default();
        c.act(Do::Open);
        let long = Entry { chars: 5000, ..entry(7, Kind::Text, "The beginning") };
        assert!(matches!(c.act(Do::List([long].into()))[..], [Effect::Whole(7)]));
        assert!(c.act(Do::Step(0)).is_empty(), "once is enough");
        assert_eq!(c.text(), "The beginning");
        c.act(Do::Whole(7, "All of it".into()));
        assert_eq!(c.text(), "All of it");
    }

    #[test]
    fn a_double_click_takes_it() {
        let mut c = some();
        c.act(Do::Click(1));
        assert!(c.open);
        assert!(matches!(&c.act(Do::Click(1))[..], [Effect::Change(a)] if a[1] == "copy") && !c.open);
    }

    #[test]
    fn understands_colours_and_links() {
        let colour = |t: &str| entry(0, Kind::Colour, t).colour().map(|c| c.0.map(|v| (v * 255.0).round() as u8));
        assert_eq!(colour("#88C0D0"), Some([136, 192, 208, 255]));
        assert_eq!(colour("88c0d0"), colour("rgb(136, 192, 208)"));
        assert_eq!(colour("#fff"), Some([255; 4]));
        assert_eq!(entry(0, Kind::Link, " https://www.github.com/x?y ").host(), "github.com");
        assert_eq!(entry(0, Kind::Link, "www.kernel.org").host(), "kernel.org");
    }
}
