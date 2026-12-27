//! Letters and icons. Text is shaped once and remembered while it is on screen; every letter is drawn once into an atlas.

use crate::gl::Renderer;
use crate::paint::{Color, Painter, Rect, Texture};
use cosmic_text::{
    Align, Attrs, Buffer, CacheKey, CacheKeyFlags, Ellipsize, EllipsizeHeightLimit, Family, FeatureTag, FontFeatures, FontSystem, Hinting, Metrics, Shaping,
    SwashCache, SwashContent, Weight, Wrap, fontdb,
};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

pub const REGULAR: u16 = 400;
pub const MEDIUM: u16 = 500;
pub const DEMI: u16 = 600;
pub const BOLD: u16 = 700;
pub const BLACK: u16 = 900;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    Sans,
    Mono,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Type {
    pub size: f32,
    pub weight: u16,
    pub face: Face,
    /// Every digit equally wide, so a clock doesn't shiver
    pub tabular: bool,
    pub line_height: f32,
    /// Extra room between letters, in pixels
    pub spacing: f32,
    /// 1 = one line, cut with "…"; 0 = as many as it needs
    pub lines: usize,
    pub centered: bool,
    /// `<b>`, `<i>`, `<a href>` and `&amp;` mean something
    pub marked: bool,
}
impl Type {
    pub const fn new(size: f32) -> Self {
        Self { size, weight: REGULAR, face: Face::Sans, tabular: false, line_height: 1.0, spacing: 0.0, lines: 1, centered: false, marked: false }
    }
}

type Key = (Box<str>, [u32; 4], u16, Face, [bool; 3], usize);

struct Letter {
    key: CacheKey,
    link: bool,
    x: f32,
    baseline: f32,
}
/// Text laid out: what to draw and how big it is
pub struct Shaped {
    pub w: f32,
    pub h: f32,
    /// It reads from right to left, so it starts at the right
    pub rtl: bool,
    letters: Vec<Letter>,
    /// Where the caret goes before each byte of the text (single line)
    carets: Vec<(usize, f32)>,
}
impl Shaped {
    pub fn caret(&self, byte: usize) -> f32 {
        self.carets.iter().rev().find(|(b, _)| *b <= byte).map_or(0.0, |(_, x)| *x)
    }
    pub fn byte_at(&self, x: f32) -> usize {
        self.carets.iter().min_by(|a, b| (a.1 - x).abs().total_cmp(&(b.1 - x).abs())).map_or(0, |(b, _)| *b)
    }
}

#[derive(Clone, Copy)]
struct Spot {
    /// In the atlas, in pixels
    at: [u16; 2],
    size: [u16; 2],
    /// From the pen to its top left
    offset: [i16; 2],
    emoji: bool,
}

/// A stretch of text that looks the same all along
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub link: Option<String>,
}

/// The little HTML notifications may use. What it doesn't know is left out, never shown as tags.
pub fn markup(s: &str) -> Vec<Run> {
    let mut out = vec![Run::default()];
    let mut rest = s;
    let turn = |out: &mut Vec<Run>, f: &dyn Fn(&mut Run)| {
        let mut next = Run { text: String::new(), ..out[out.len() - 1].clone() };
        f(&mut next);
        if out[out.len() - 1].text.is_empty() { *out.last_mut().expect("never empty") = next } else { out.push(next) }
    };
    while let Some(at) = rest.find(['<', '&']) {
        let push = |out: &mut Vec<Run>, t: &str| out.last_mut().expect("never empty").text.push_str(t);
        push(&mut out, &rest[..at]);
        rest = &rest[at..];
        if let Some(entity) = rest.strip_prefix('&') {
            let known = [("amp;", "&"), ("lt;", "<"), ("gt;", ">"), ("quot;", "\""), ("apos;", "'"), ("#39;", "'"), ("nbsp;", "\u{a0}")];
            let hit = known.iter().find(|(name, _)| entity.starts_with(name));
            push(&mut out, hit.map_or("&", |(_, c)| c));
            rest = &entity[hit.map_or(0, |(name, _)| name.len())..];
            continue;
        }
        // "a < b" is not a tag
        let Some(end) = rest.find('>').filter(|_| rest[1..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '/')) else {
            push(&mut out, "<");
            rest = &rest[1..];
            continue;
        };
        let tag = &rest[1..end];
        let name = tag.split([' ', '/']).find(|n| !n.is_empty()).unwrap_or_default().to_ascii_lowercase();
        let on = !tag.starts_with('/');
        match name.as_str() {
            "b" | "strong" => turn(&mut out, &|r| r.bold = on),
            "i" | "em" => turn(&mut out, &|r| r.italic = on),
            "a" => {
                let href = tag.split_once("href=").and_then(|(_, h)| h.trim_start().split(['"', '\'']).find(|p| !p.is_empty()));
                turn(&mut out, &|r| r.link = href.filter(|_| on).map(String::from));
            }
            "br" | "p" if out.iter().any(|r| !r.text.is_empty()) => push(&mut out, "\n"),
            _ => {}
        }
        rest = &rest[end + 1..];
    }
    out.last_mut().expect("never empty").text.push_str(rest);
    // spaces in a row are one, as in HTML; line breaks stay, because people write them
    let mut space = false;
    for r in &mut out {
        r.text.retain(|c| {
            let again = std::mem::replace(&mut space, c == ' ') && c == ' ';
            !again
        });
    }
    out.retain(|r| !r.text.is_empty());
    out
}
/// Without the markup
pub fn plain(s: &str) -> String {
    markup(s).into_iter().map(|r| r.text).collect()
}

/// A texture filled shelf by shelf
struct Atlas {
    texture: Texture,
    side: i32,
    one_channel: bool,
    /// (top, height, used width)
    shelves: Vec<(i32, i32, i32)>,
}
impl Atlas {
    fn new(r: &Renderer, side: i32, one_channel: bool) -> Self {
        Self { texture: r.texture(side, side, one_channel, None), side, one_channel, shelves: vec![] }
    }
    fn place(&mut self, w: i32, h: i32) -> Option<[i32; 2]> {
        let (w, h) = (w + 1, h + 1);
        let fits = |s: &&mut (i32, i32, i32)| s.1 >= h && s.1 <= h + h / 3 + 2 && s.2 + w <= self.side;
        if let Some(s) = self.shelves.iter_mut().find(fits) {
            s.2 += w;
            return Some([s.2 - w, s.0]);
        }
        let top = self.shelves.last().map_or(0, |s| s.0 + s.1);
        (top + h <= self.side && w <= self.side).then(|| {
            self.shelves.push((top, h, w));
            [0, top]
        })
    }
}

fn emoji_font() -> String {
    let said = std::process::Command::new("fc-match").args(["-f", "%{family[0]}", "emoji"]).output();
    said.ok().and_then(|o| String::from_utf8(o.stdout).ok()).filter(|n| !n.is_empty()).unwrap_or_else(|| "Noto Color Emoji".into())
}
/// How much smaller than their nominal size the pictures of a bitmap font are drawn: they are as high as the
/// line they were made for, like Qt has them. 1 for fonts that are drawn.
fn picture_size(system: &FontSystem, family: &str) -> f32 {
    let wanted = fontdb::Query { families: &[Family::Name(family)], ..Default::default() };
    let read = |data: &[u8], index: u32| -> Option<f32> {
        let table = swash::FontRef::from_index(data, index as usize)?.table(swash::tag_from_bytes(b"CBLC"))?;
        // the first of its sizes starts after 8 bytes: ascent and descent are bytes 16 and 17 of it, its nominal size is byte 45
        let (up, down, nominal) = (*table.get(24)? as i8, *table.get(25)? as i8, *table.get(53)?);
        let high = up as f32 - down as f32;
        (high > 0.0).then_some(nominal as f32 / high)
    };
    let db = system.db();
    db.query(&wanted).and_then(|id| db.with_face_data(id, read)?).unwrap_or(1.0)
}
/// A picture unless something says otherwise
fn is_emoji(c: char) -> bool {
    const SINGLE: &str = "⌚⌛⏩⏪⏫⏬⏰⏳◽◾☔☕♈♉♊♋♌♍♎♏♐♑♒♓♿⚓⚡⚪⚫⚽⚾⛄⛅⛎⛔⛪⛲⛳⛵⛺⛽✅✊✋✨❌❎❓❔❕❗➕➖➗➰➿⬛⬜⭐⭕";
    matches!(c, '\u{1F1E6}'..='\u{1F1FF}' | '\u{1F300}'..='\u{1FAFF}' | '🀄' | '🃏' | '🆎' | '🆑'..='🆚') || (('⌚'..='⭕').contains(&c) && SINGLE.contains(c))
}
/// "Show the sign before me as a picture"
const PICTURE: char = '\u{FE0F}';
fn may_be_emoji(c: char) -> bool {
    c == PICTURE || is_emoji(c)
}
/// Cut text where emoji begin and end. Joiners, skin tones and flags' tags stay with their emoji.
fn split_emoji(s: &str) -> Vec<(&str, bool)> {
    let mut out: Vec<(usize, bool)> = vec![];
    let mut chars = s.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let inside = out.last().is_some_and(|l| l.1);
        let joins = matches!(c, '\u{200D}' | PICTURE | '\u{20E3}' | '\u{E0020}'..='\u{E007F}') && inside;
        let emoji = joins || is_emoji(c) || chars.peek().is_some_and(|n| n.1 == PICTURE);
        if out.last().is_none_or(|l| l.1 != emoji) {
            out.push((i, emoji));
        }
    }
    let ends = out.iter().skip(1).map(|p| p.0).chain([s.len()]);
    out.iter().zip(ends).map(|((from, is), to)| (&s[*from..to], *is)).collect()
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct IconKey {
    name: &'static str,
    size: u32,
    fill: u8,
    /// Quarter pixels
    sub: [u8; 2],
}

struct IconFont {
    data: Arc<dyn AsRef<[u8]> + Send + Sync>,
    index: u32,
    glyphs: HashMap<&'static str, Option<u16>>,
}

pub struct Fonts {
    system: FontSystem,
    raster: SwashCache,
    scaler: swash::scale::ScaleContext,
    icons: Option<IconFont>,
    letters: Atlas,
    emoji: Atlas,
    spots: HashMap<CacheKey, Option<Spot>>,
    icon_spots: HashMap<IconKey, Option<Spot>>,
    shaped: HashMap<Key, (Rc<Shaped>, u64)>,
    frame: u64,
    /// The system's emoji font, once there is an emoji
    emoji_font: Option<(String, f32)>,
    /// The one that was asked for
    emoji_wish: Option<String>,
    /// The atlas was full and started again: what was drawn from it is wrong
    pub restarted: bool,
    pub scale: f32,
}

const ICONS: &str = "Material Symbols Rounded";
const SANS: &str = "Inter";
const MONO: &str = "JetBrainsMono Nerd Font";

impl Fonts {
    pub fn new(r: &Renderer) -> Self {
        let system = FontSystem::new();
        let id = system.db().query(&fontdb::Query { families: &[fontdb::Family::Name(ICONS)], ..Default::default() });
        let icons = id.and_then(|id| system.db().face_source(id)).and_then(|(source, index)| {
            let data: Arc<dyn AsRef<[u8]> + Send + Sync> = match source {
                fontdb::Source::Binary(d) | fontdb::Source::SharedFile(_, d) => d,
                fontdb::Source::File(p) => Arc::new(std::fs::read(p).ok()?),
            };
            Some(IconFont { data, index, glyphs: HashMap::new() })
        });
        let (letters, emoji) = (Atlas::new(r, 1024, true), Atlas::new(r, 256, false));
        r.atlases(letters.texture, emoji.texture);
        Self {
            system,
            raster: SwashCache::new(),
            scaler: Default::default(),
            icons,
            letters,
            emoji,
            spots: HashMap::new(),
            icon_spots: HashMap::new(),
            shaped: HashMap::new(),
            frame: 0,
            emoji_font: None,
            emoji_wish: None,
            restarted: false,
            scale: 1.0,
        }
    }

    /// Call after every frame: text not on screen for a while is forgotten
    pub fn tidy(&mut self) {
        self.frame += 1;
        if self.frame.is_multiple_of(256) {
            let old = self.frame - 256;
            self.shaped.retain(|_, (_, seen)| *seen >= old);
        }
    }

    /// Draw emoji with this font from now on; an empty name is the system's
    pub fn use_emoji(&mut self, family: &str) {
        let new = if family.is_empty() { None } else { Some(family.to_string()) };
        if self.emoji_wish != new {
            (self.emoji_font, self.emoji_wish) = (None, new);
            self.shaped.clear();
        }
    }

    pub fn shape(&mut self, text: &str, t: &Type, width: Option<f32>) -> Rc<Shaped> {
        // A line that is allowed to be as wide as it likes is the same however much room there is
        let numbers = [t.size.to_bits(), t.line_height.to_bits(), t.spacing.to_bits(), width.map_or(u32::MAX, f32::to_bits)];
        let key: Key = (text.into(), numbers, t.weight, t.face, [t.tabular, t.centered, t.marked], t.lines);
        if let Some((s, seen)) = self.shaped.get_mut(&key) {
            *seen = self.frame;
            return s.clone();
        }
        let s = Rc::new(self.lay_out(text, t, width));
        self.shaped.insert(key, (s.clone(), self.frame));
        s
    }

    fn lay_out(&mut self, text: &str, t: &Type, width: Option<f32>) -> Shaped {
        // Qt's line height for Inter: ascent 0.96875 + descent 0.2412, rounded up
        let natural = (t.size * 1.21).ceil();
        let line = natural * t.line_height;
        let mut b = Buffer::new_empty(Metrics::new(t.size, line));
        b.set_hinting(Hinting::Disabled);
        b.set_wrap(if t.lines == 1 { Wrap::None } else { Wrap::WordOrGlyph });
        if t.lines > 0 && width.is_some() {
            b.set_ellipsize(Ellipsize::End(EllipsizeHeightLimit::Lines(t.lines)));
        }
        // half a pixel of grace: a width that came from measuring this very text has to be enough for it
        b.set_size(width.map(|w| w.max(0.0) + 0.5), None);
        let mut features = FontFeatures::new();
        if t.tabular {
            features.enable(FeatureTag::new(b"tnum"));
        }
        let family = if t.face == Face::Mono { Family::Name(MONO) } else { Family::Name(SANS) };
        let attrs = Attrs::new().family(family).weight(Weight(t.weight)).font_features(features).cache_key_flags(CacheKeyFlags::DISABLE_HINTING);
        let attrs = if t.spacing == 0.0 { attrs } else { attrs.letter_spacing(t.spacing / t.size) };
        let align = t.centered.then_some(Align::Center);
        let runs = if t.marked { markup(text) } else { vec![] };
        let styled: Vec<(&str, Attrs)> = if t.marked {
            let style = |r: &Run| {
                let a = attrs.clone().weight(Weight(if r.bold { t.weight.max(BOLD) } else { t.weight })).metadata(r.link.is_some() as usize);
                if r.italic { a.style(cosmic_text::Style::Italic) } else { a }
            };
            runs.iter().map(|r| (r.text.as_str(), style(r))).collect()
        } else {
            vec![(text, attrs.clone())]
        };
        if styled.iter().any(|(s, _)| s.chars().any(may_be_emoji)) {
            // Text fonts have some of them too, in black and white, and would be asked first
            let (emoji, size) = match self.emoji_font.clone() {
                Some(f) => f,
                None => {
                    let name = self.emoji_wish.clone().unwrap_or_else(emoji_font);
                    let size = picture_size(&self.system, &name);
                    self.emoji_font.insert((name, size)).clone()
                }
            };
            let metrics = Metrics::new(t.size * size, line);
            let spans = styled.iter().flat_map(|(s, a)| split_emoji(s).into_iter().map(move |(part, is)| (part, is, a)));
            let spans = spans.map(|(part, is, a)| (part, if is { a.clone().family(Family::Name(&emoji)).metrics(metrics) } else { a.clone() }));
            b.set_rich_text(spans, &attrs, Shaping::Advanced, align);
        } else {
            b.set_rich_text(styled, &attrs, Shaping::Advanced, align);
        }
        b.shape_until_scroll(&mut self.system, false);

        let (mut w, mut h) = (0.0f32, 0.0f32);
        let (mut letters, mut carets, mut rtl) = (vec![], vec![(0, 0.0)], None);
        for run in b.layout_runs() {
            w = w.max(run.line_w);
            rtl.get_or_insert(run.rtl);
            h = run.line_top + run.line_height;
            for g in run.glyphs {
                let (key, ..) = CacheKey::new(g.font_id, g.glyph_id, g.font_size, (0.0, 0.0), g.font_weight, g.cache_key_flags);
                letters.push(Letter { key, link: g.metadata == 1, x: g.x + g.font_size * g.x_offset, baseline: run.line_y + g.y - g.font_size * g.y_offset });
                let (before, after) = if g.level.is_rtl() { (g.x + g.w, g.x) } else { (g.x, g.x + g.w) };
                carets.push((g.start, before));
                carets.push((g.end, after));
            }
        }
        carets.sort_by_key(|c| c.0);
        carets.dedup_by_key(|c| c.0);
        if text.is_empty() {
            h = line;
        }
        Shaped { w: w.ceil(), h, rtl: rtl == Some(true), letters, carets }
    }

    pub fn draw(&mut self, r: &Renderer, p: &mut Painter, s: &Shaped, x: f32, y: f32, color: Color, link: Color) {
        let scale = self.scale;
        // Straight text sits on whole pixels and is drawn sharp; turned or stretched text just goes where it goes
        let straight = p.at.0[..4] == [1.0, 0.0, 0.0, 1.0];
        let (ox, oy) = if straight { (p.at.0[4], p.at.0[5]) } else { (0.0, 0.0) };
        for l in &s.letters {
            let (px, py) = ((x + l.x + ox) * scale, ((y + l.baseline + oy) * scale).round());
            let size = f32::from_bits(l.key.font_size_bits) * scale;
            let pos = if straight { (px, py) } else { (px.round(), py) };
            let (key, ix, iy) = CacheKey::new(l.key.font_id, l.key.glyph_id, size, pos, l.key.font_weight, l.key.flags);
            let Some(spot) = self.spot(r, key) else { continue };
            let at = Rect::new((ix + spot.offset[0] as i32) as f32 / scale - ox, (iy + spot.offset[1] as i32) as f32 / scale - oy, spot.size[0] as f32 / scale, spot.size[1] as f32 / scale);
            p.glyph(at, self.uv(&spot), (!spot.emoji).then_some(if l.link { link } else { color }));
        }
    }

    /// An icon by its Material Symbols name, in the middle of `at`
    pub fn icon(&mut self, r: &Renderer, p: &mut Painter, name: &'static str, at: Rect, size: f32, fill: f32, color: Color) {
        let (scale, straight) = (self.scale, p.at.0[..4] == [1.0, 0.0, 0.0, 1.0]);
        let (ox, oy) = if straight { (p.at.0[4], p.at.0[5]) } else { (0.0, 0.0) };
        let (cx, cy) = at.centre();
        // The pen: the em square's bottom left
        let (px, py) = ((cx - size / 2.0 + ox) * scale, (cy + size / 2.0 + oy) * scale);
        let quarter = |v: f32| ((v * 4.0).round() as i32).rem_euclid(4) as u8;
        let whole = |v: f32| ((v * 4.0).round() as i32).div_euclid(4);
        let key = IconKey { name, size: (size * scale).to_bits(), fill: (fill.clamp(0.0, 1.0) * 16.0).round() as u8, sub: [quarter(px), quarter(py)] };
        let Some(spot) = self.icon_spot(r, key) else { return };
        let (x, y) = ((whole(px) + spot.offset[0] as i32) as f32 / scale - ox, (whole(py) + spot.offset[1] as i32) as f32 / scale - oy);
        p.glyph(Rect::new(x, y, spot.size[0] as f32 / scale, spot.size[1] as f32 / scale), self.uv(&spot), Some(color));
    }

    /// A one-colour drawing from an SVG path on a `canvas`-sized square
    pub fn vector(&mut self, r: &Renderer, p: &mut Painter, path: &'static str, canvas: f32, at: Rect, size: f32, color: Color) {
        let (scale, straight) = (self.scale, p.at.0[..4] == [1.0, 0.0, 0.0, 1.0]);
        let (ox, oy) = if straight { (p.at.0[4], p.at.0[5]) } else { (0.0, 0.0) };
        let (cx, cy) = at.centre();
        let (px, py) = ((cx - size / 2.0 + ox) * scale, (cy - size / 2.0 + oy) * scale);
        let sub = [px, py].map(|v| ((v - v.floor()) * 4.0) as u8);
        let key = IconKey { name: path, size: (size * scale).to_bits(), fill: 0, sub };
        let spot = match self.icon_spots.get(&key) {
            Some(s) => *s,
            None => {
                let k = size * scale / canvas;
                let to = swash::zeno::Transform::new(k, 0.0, 0.0, k, sub[0] as f32 / 4.0, sub[1] as f32 / 4.0);
                let (data, placement) = swash::zeno::Mask::new(path).transform(Some(to)).render();
                let spot = self.keep(r, placement, &data, false);
                self.icon_spots.insert(key, spot);
                spot
            }
        };
        let Some(spot) = spot else { return };
        // unlike letters, a path's y points down
        let (x, y) = ((px.floor() + spot.offset[0] as f32) / scale - ox, (py.floor() - spot.offset[1] as f32) / scale - oy);
        p.glyph(Rect::new(x, y, spot.size[0] as f32 / scale, spot.size[1] as f32 / scale), self.uv(&spot), Some(color));
    }

    fn uv(&self, s: &Spot) -> [f32; 4] {
        let side = if s.emoji { self.emoji.side } else { self.letters.side } as f32;
        let [x, y] = s.at.map(f32::from);
        [x / side, y / side, (x + s.size[0] as f32) / side, (y + s.size[1] as f32) / side]
    }

    fn spot(&mut self, r: &Renderer, key: CacheKey) -> Option<Spot> {
        if let Some(s) = self.spots.get(&key) {
            return *s;
        }
        let image = self.raster.get_image_uncached(&mut self.system, key);
        let spot = image.and_then(|i| self.keep(r, i.placement, &i.data, i.content == SwashContent::Color));
        self.spots.insert(key, spot);
        spot
    }

    fn icon_spot(&mut self, r: &Renderer, key: IconKey) -> Option<Spot> {
        if let Some(s) = self.icon_spots.get(&key) {
            return *s;
        }
        let spot = self.draw_icon(&key).and_then(|i| self.keep(r, i.placement, &i.data, false));
        self.icon_spots.insert(key, spot);
        spot
    }

    /// Icons are ligatures: the letters of the name become one glyph
    fn icon_glyph(&mut self, name: &'static str) -> Option<u16> {
        if let Some(g) = self.icons.as_ref()?.glyphs.get(name) {
            return *g;
        }
        let mut b = Buffer::new_empty(Metrics::new(24.0, 24.0));
        b.set_text(name, &Attrs::new().family(Family::Name(ICONS)), Shaping::Advanced, None);
        b.shape_until_scroll(&mut self.system, false);
        let mut glyphs = b.layout_runs().flat_map(|r| r.glyphs.iter().map(|g| g.glyph_id));
        let glyph = glyphs.next().filter(|_| glyphs.next().is_none());
        if glyph.is_none() {
            eprintln!("najm: there is no icon called {name}");
        }
        self.icons.as_mut()?.glyphs.insert(name, glyph);
        glyph
    }

    fn draw_icon(&mut self, key: &IconKey) -> Option<swash::scale::image::Image> {
        let glyph = self.icon_glyph(key.name)?;
        let icons = self.icons.as_ref()?;
        let font = swash::FontRef::from_index((*icons.data).as_ref(), icons.index as usize)?;
        let axes = [("FILL", key.fill as f32 / 16.0)];
        let mut scaler = self.scaler.builder(font).size(f32::from_bits(key.size)).hint(false).variations(axes.iter().copied()).build();
        let offset = swash::zeno::Vector::new(key.sub[0] as f32 / 4.0, -(key.sub[1] as f32) / 4.0);
        swash::scale::Render::new(&[swash::scale::Source::Outline]).offset(offset).render(&mut scaler, glyph)
    }

    fn keep(&mut self, r: &Renderer, at: swash::zeno::Placement, data: &[u8], emoji: bool) -> Option<Spot> {
        let (w, h) = (at.width as i32, at.height as i32);
        if w == 0 || h == 0 {
            return None;
        }
        let atlas = if emoji { &mut self.emoji } else { &mut self.letters };
        let place = match atlas.place(w, h) {
            Some(p) => p,
            None => {
                // Full: a bigger one while that is reasonable, and either way start again
                let side = (atlas.side * 2).min(4096);
                let next = Atlas::new(r, side, atlas.one_channel);
                r.drop_texture(std::mem::replace(atlas, next).texture);
                r.atlases(self.letters.texture, self.emoji.texture);
                self.spots.clear();
                self.icon_spots.clear();
                self.restarted = true;
                let atlas = if emoji { &mut self.emoji } else { &mut self.letters };
                atlas.place(w, h)?
            }
        };
        let atlas = if emoji { &self.emoji } else { &self.letters };
        let premultiplied: Vec<u8>;
        let data = if emoji {
            premultiplied = data.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]].map(|c| (c as u16 * p[3] as u16 / 255) as u8).into_iter().chain([p[3]])).collect();
            &premultiplied
        } else {
            data
        };
        r.update(atlas.texture, [place[0], place[1], w, h], atlas.one_channel, data);
        Some(Spot { at: place.map(|v| v as u16), size: [w as u16, h as u16], offset: [at.left as i16, -at.top as i16], emoji })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_emoji() {
        assert_eq!(split_emoji("Moon 🌖 up"), [("Moon ", false), ("🌖", true), (" up", false)]);
        assert_eq!(split_emoji("👩🏽‍💻"), [("👩🏽‍💻", true)]);
        assert_eq!(split_emoji("I ❤️ 1️⃣ → 5"), [("I ", false), ("❤️", true), (" ", false), ("1️⃣", true), (" → 5", false)]);
        assert_eq!(split_emoji("مرحبا"), [("مرحبا", false)]);
        assert!(split_emoji("").is_empty());
    }

    #[test]
    fn reads_what_notifications_write() {
        let runs = markup("Hi <b>Sam</b> &amp; co, 1 < 2 <img src=x/>see <a href=\"https://a.b/?c=1\">this</a>");
        let got: Vec<_> = runs.iter().map(|r| (r.text.as_str(), r.bold, r.link.as_deref())).collect();
        let want = [("Hi ", false, None), ("Sam", true, None), (" & co, 1 < 2 see ", false, None), ("this", false, Some("https://a.b/?c=1"))];
        assert_eq!(got, want);
        assert_eq!(plain("<i>a</i><br>b  &  c &unknown;"), "a\nb & c &unknown;");
    }
}
