// NOTE: Emoji fonts of the newest kind (COLR version 1) describe each picture as shapes with paints. The
// text engine can't draw those, so this does.

use resvg::tiny_skia::{
    BlendMode, Color, FillRule, GradientStop, LinearGradient, Mask, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Point,
    RadialGradient, Shader, SpreadMode, Transform,
};
use ttf_parser::colr::{self, CompositeMode, GradientExtend};
use ttf_parser::{Face, GlyphId, OutlineBuilder, RgbaColor};

pub struct Picture {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

// NOTE: Drawn this much larger without smoothing and then shrunk: smoothing each shape by itself would
// leave thin lines where two of them touch, and a pixel emoji is nothing but touching squares.
const FINER: u32 = 4;

#[derive(Default)]
struct Pen(PathBuilder);
impl OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, y);
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.0.quad_to(a, b, x, y);
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.0.cubic_to(a, b, c, d, x, y);
    }
    fn close(&mut self) {
        self.0.close();
    }
}

struct Canvas<'a, 'f> {
    face: &'a Face<'f>,
    at: Vec<Transform>,
    outline: Option<Path>,
    clips: Vec<Option<Path>>,
    sheets: Vec<(Pixmap, BlendMode)>,
}
impl Canvas<'_, '_> {
    fn now(&self) -> Transform {
        self.at.last().copied().unwrap_or_default()
    }
    fn mask(&self, clips: &[Option<Path>]) -> Option<Mask> {
        let sheet = &self.sheets.last()?.0;
        let mut paths = clips.iter().flatten();
        let mut m = Mask::new(sheet.width(), sheet.height())?;
        m.fill_path(paths.next()?, FillRule::Winding, false, Transform::identity());
        paths.for_each(|p| m.intersect_path(p, FillRule::Winding, false, Transform::identity()));
        Some(m)
    }
    fn shader(&self, paint: colr::Paint) -> Option<Shader<'static>> {
        let ink = |c: RgbaColor| Color::from_rgba8(c.red, c.green, c.blue, c.alpha);
        let spread = |e: GradientExtend| match e {
            GradientExtend::Pad => SpreadMode::Pad,
            GradientExtend::Repeat => SpreadMode::Repeat,
            GradientExtend::Reflect => SpreadMode::Reflect,
        };
        let stops = |all: &mut dyn Iterator<Item = colr::ColorStop>| all.map(|s| GradientStop::new(s.stop_offset, ink(s.color))).collect::<Vec<_>>();
        let to = self.now();
        match paint {
            colr::Paint::Solid(c) => Some(Shader::SolidColor(ink(c))),
            colr::Paint::LinearGradient(g) => {
                let (dx, dy) = (g.x1 - g.x0, g.y1 - g.y0);
                let (nx, ny) = (-(g.y2 - g.y0), g.x2 - g.x0);
                let long = nx * nx + ny * ny;
                let k = if long > 0.0 { (dx * nx + dy * ny) / long } else { 0.0 };
                let end = if k == 0.0 { Point::from_xy(g.x1, g.y1) } else { Point::from_xy(g.x0 + nx * k, g.y0 + ny * k) };
                LinearGradient::new(Point::from_xy(g.x0, g.y0), end, stops(&mut g.stops(0, &[])), spread(g.extend), to)
            }
            colr::Paint::RadialGradient(g) => {
                RadialGradient::new(Point::from_xy(g.x0, g.y0), g.r0, Point::from_xy(g.x1, g.y1), g.r1, stops(&mut g.stops(0, &[])), spread(g.extend), to)
            }
            colr::Paint::SweepGradient(g) => g.stops(0, &[]).next().map(|s| Shader::SolidColor(ink(s.color))),
        }
    }
}

impl<'f> colr::Painter<'f> for Canvas<'_, 'f> {
    fn outline_glyph(&mut self, glyph: GlyphId) {
        let mut pen = Pen::default();
        self.face.outline_glyph(glyph, &mut pen);
        self.outline = pen.0.finish().and_then(|p| p.transform(self.now()));
    }
    fn paint(&mut self, paint: colr::Paint<'f>) {
        let Some(shader) = self.shader(paint) else { return };
        // NOTE: The innermost shape is filled directly: a mask for each would be far slower.
        let (path, rest) = match self.clips.iter().rposition(Option::is_some) {
            Some(i) => (self.clips[i].clone(), &self.clips[..i]),
            None => (self.outline.clone(), &self.clips[..]),
        };
        let mask = self.mask(rest);
        let Some((path, sheet)) = path.zip(self.sheets.last_mut()) else { return };
        let paint = Paint { shader, anti_alias: false, ..Default::default() };
        sheet.0.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), mask.as_ref());
    }
    fn push_clip(&mut self) {
        self.clips.push(Some(self.outline.take().unwrap_or_else(|| PathBuilder::from_rect(resvg::tiny_skia::Rect::from_xywh(-9.0, -9.0, 1.0, 1.0).unwrap()))));
    }
    fn push_clip_box(&mut self, _: colr::ClipBox) {
        self.clips.push(None);
    }
    fn pop_clip(&mut self) {
        self.clips.pop();
    }
    fn push_layer(&mut self, mode: CompositeMode) {
        let Some((w, h)) = self.sheets.last().map(|s| (s.0.width(), s.0.height())) else { return };
        let how = match mode {
            CompositeMode::Clear => BlendMode::Clear,
            CompositeMode::Source => BlendMode::Source,
            CompositeMode::Destination => BlendMode::Destination,
            CompositeMode::DestinationOver => BlendMode::DestinationOver,
            CompositeMode::SourceIn => BlendMode::SourceIn,
            CompositeMode::DestinationIn => BlendMode::DestinationIn,
            CompositeMode::SourceOut => BlendMode::SourceOut,
            CompositeMode::DestinationOut => BlendMode::DestinationOut,
            CompositeMode::SourceAtop => BlendMode::SourceAtop,
            CompositeMode::DestinationAtop => BlendMode::DestinationAtop,
            CompositeMode::Xor => BlendMode::Xor,
            CompositeMode::Plus => BlendMode::Plus,
            CompositeMode::Screen => BlendMode::Screen,
            CompositeMode::Overlay => BlendMode::Overlay,
            CompositeMode::Darken => BlendMode::Darken,
            CompositeMode::Lighten => BlendMode::Lighten,
            CompositeMode::Multiply => BlendMode::Multiply,
            _ => BlendMode::SourceOver,
        };
        self.sheets.extend(Pixmap::new(w, h).map(|p| (p, how)));
    }
    fn pop_layer(&mut self) {
        if self.sheets.len() < 2 {
            return;
        }
        if let Some((top, blend_mode)) = self.sheets.pop()
            && let Some(under) = self.sheets.last_mut()
        {
            under.0.draw_pixmap(0, 0, top.as_ref(), &PixmapPaint { blend_mode, ..Default::default() }, Transform::identity(), None);
        }
    }
    fn push_transform(&mut self, t: ttf_parser::Transform) {
        self.at.push(self.now().pre_concat(Transform::from_row(t.a, t.b, t.c, t.d, t.e, t.f)));
    }
    fn pop_transform(&mut self) {
        self.at.pop();
    }
}

// NOTE: Nothing for a glyph of another kind: the text engine does those.
pub fn draw(data: &[u8], index: u32, glyph: u16, size: f32) -> Option<Picture> {
    let face = Face::parse(data, index).ok()?;
    let (glyph, table) = (GlyphId(glyph), face.raw_face().table(ttf_parser::Tag::from_bytes(b"COLR"))?);
    if table.get(..2)? != [0, 1] || !face.is_color_glyph(glyph) || !(1.0..=1024.0).contains(&size) {
        return None;
    }
    let em = face.units_per_em() as f32;
    let wide = face.glyph_hor_advance(glyph).map_or(1.0, |a| a as f32 / em);
    let (aside, above) = ((size * 0.25).ceil(), (size * 1.25).ceil());
    let (w, h) = ((aside * 2.0 + size * wide).ceil() as u32, (above + size * 0.5).ceil() as u32);
    let k = size / em * FINER as f32;
    let base = Transform::from_row(k, 0.0, 0.0, -k, aside * FINER as f32, above * FINER as f32);
    let sheet = Pixmap::new(w * FINER, h * FINER)?;
    let mut c = Canvas { face: &face, at: vec![base], outline: None, clips: vec![], sheets: vec![(sheet, BlendMode::SourceOver)] };
    face.paint_color_glyph(glyph, 0, RgbaColor::new(128, 128, 128, 255), &mut c)?;
    let sheet = c.sheets.swap_remove(0).0;
    let (row, fine) = ((w * FINER * 4) as usize, FINER as usize);
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h as usize {
        for x in 0..w as usize {
            let mut sum = [0u32; 4];
            for line in 0..fine {
                let from = (y * fine + line) * row + x * fine * 4;
                sheet.data()[from..from + fine * 4].as_chunks::<4>().0.iter().for_each(|p| (0..4).for_each(|i| sum[i] += p[i] as u32));
            }
            let a = sum[3];
            let straight = |v: u32| (v * 255).checked_div(a).unwrap_or(0).min(255) as u8;
            data.extend([straight(sum[0]), straight(sum[1]), straight(sum[2]), (a / (FINER * FINER)) as u8]);
        }
    }
    data.iter().skip(3).step_by(4).any(|a| *a > 0).then_some(Picture { left: -(aside as i32), top: above as i32, width: w, height: h, data })
}
