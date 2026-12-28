use crate::gl::Renderer;
use crate::paint::Texture;
use crate::video::{Videos, is_video};
use image::{AnimationDecoder, RgbaImage, codecs::gif::GifDecoder, imageops::FilterType};
use std::collections::{HashMap, HashSet};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub struct Pixels {
    pub w: u32,
    pub h: u32,
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    File(PathBuf),
    Blurred(PathBuf),
    Moving(PathBuf),
    Pixels(u64, Arc<Pixels>),
    // NOTE: Which one, and which frame of it: a new frame takes the place of the last without a gap.
    Live(u64, u64, Arc<Pixels>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fit {
    Contain,
    Cover,
    Center,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Key {
    file: Option<PathBuf>,
    blurred: bool,
    moving: bool,
    number: u64,
    size: (u32, u32),
    fit: Fit,
}

enum State {
    Loading,
    Ready(Texture),
    Bad,
}

struct Job {
    key: Key,
    source: Source,
}
pub struct Loaded {
    key: Key,
    pixels: Option<RgbaImage>,
}

pub struct Images {
    all: HashMap<Key, (State, Instant)>,
    jobs: mpsc::Sender<Job>,
    videos: Videos,
    gifs: HashMap<Key, Gif>,
    live: HashMap<Key, (Texture, (u32, u32), u64)>,
    done: Arc<dyn Fn(Loaded) + Send + Sync>,
    now: HashSet<Key>,
    shown: HashMap<u64, HashSet<Key>>,
}

const WORKERS: usize = 2;
const KEEP: Duration = Duration::from_secs(4);
const KEEP_BIG: Duration = Duration::from_millis(500);

impl Images {
    pub fn new(done: impl Fn(Loaded) + Send + Sync + Clone + 'static, videos: Videos) -> Self {
        let (jobs, queue) = mpsc::channel::<Job>();
        let queue = Arc::new(Mutex::new(queue));
        for _ in 0..WORKERS {
            let (queue, done) = (queue.clone(), done.clone());
            std::thread::spawn(move || {
                loop {
                    let next = queue.lock().map(|q| q.recv());
                    let Ok(Ok(Job { key, source })) = next else { return };
                    let pixels = read(&source, key.size, key.fit);
                    done(Loaded { key, pixels });
                }
            });
        }
        Self { all: HashMap::new(), jobs, videos, gifs: HashMap::new(), live: HashMap::new(), done: Arc::new(done), now: HashSet::new(), shown: HashMap::new() }
    }

    pub fn get(&mut self, r: &Renderer, source: &Source, size: (u32, u32), fit: Fit) -> Option<(Texture, u64)> {
        let (file, number) = match source {
            Source::Live(id, frame, p) => {
                let key = Key { file: None, blurred: false, moving: true, number: *id, size: (0, 0), fit: Fit::Center };
                self.now.insert(key.clone());
                let (w, h) = (p.w as i32, p.h as i32);
                match self.live.get_mut(&key) {
                    Some((t, size, seen)) if *size == (p.w, p.h) => {
                        if seen != frame {
                            r.update(*t, [0, 0, w, h], false, &p.data);
                            *seen = *frame;
                        }
                        return Some((*t, *frame));
                    }
                    old => {
                        old.inspect(|o| r.drop_texture(o.0));
                        let t = r.texture(w, h, false, Some(&p.data));
                        self.live.insert(key, (t, (p.w, p.h), *frame));
                        return Some((t, *frame));
                    }
                }
            }
            Source::File(p) | Source::Blurred(p) | Source::Moving(p) => (Some(p.clone()), 0),
            Source::Pixels(n, _) => (None, *n),
        };
        let key = Key { file, blurred: matches!(source, Source::Blurred(_)), moving: matches!(source, Source::Moving(_)), number, size, fit };
        self.now.insert(key.clone());
        if key.moving {
            let g = self.gifs.entry(key.clone()).or_insert_with(|| Gif::play(key, self.done.clone()));
            return g.texture.map(|t| (t, g.frame));
        }
        if let Some(file) = key.file.as_ref().filter(|f| is_video(f)) {
            return self.videos.get(r, file, size, fit);
        }
        let (state, seen) = self.all.entry(key.clone()).or_insert_with(|| {
            let sent = self.jobs.send(Job { key, source: source.clone() });
            (if sent.is_ok() { State::Loading } else { State::Bad }, Instant::now())
        });
        *seen = Instant::now();
        if let State::Ready(t) = state { Some((*t, 0)) } else { None }
    }
    pub fn is_bad(&self, source: &Source) -> bool {
        let (Source::File(p) | Source::Blurred(p) | Source::Moving(p)) = source else { return false };
        self.all.iter().any(|(k, (s, _))| k.file.as_ref() == Some(p) && matches!(s, State::Bad)) || is_video(p) && self.videos.is_bad(p)
    }
    pub fn follow(&mut self, r: &Renderer) -> bool {
        self.videos.follow(r)
    }
    pub fn pause(&mut self, yes: bool) {
        self.videos.pause(yes);
    }
    pub fn moves(&self, window: u64) -> bool {
        self.shown.get(&window).is_some_and(|s| s.iter().any(|k| k.file.as_ref().is_some_and(|f| is_video(f))))
    }

    pub fn arrived(&mut self, r: &Renderer, l: Loaded) -> Option<Vec<u64>> {
        if l.key.moving {
            if let (Some(g), Some(p)) = (self.gifs.get_mut(&l.key), l.pixels) {
                match g.texture {
                    Some(t) => r.update(t, [0, 0, p.width() as i32, p.height() as i32], false, p.as_raw()),
                    None => g.texture = Some(r.texture(p.width() as i32, p.height() as i32, false, Some(p.as_raw()))),
                }
                g.frame += 1;
                g.wanted.store(true, Ordering::Release);
            }
            return Some(self.shown.iter().filter(|s| s.1.contains(&l.key)).map(|s| *s.0).collect());
        }

        if let Some((state, _)) = self.all.get_mut(&l.key) {
            *state = match l.pixels {
                Some(p) => State::Ready(r.texture(p.width() as i32, p.height() as i32, false, Some(p.as_raw()))),
                None => State::Bad,
            };
        }
        None
    }
    pub fn tidy(&mut self, r: &Renderer, window: u64) {
        self.shown.insert(window, std::mem::take(&mut self.now));
        self.clean(r);
    }
    pub fn closed(&mut self, r: &Renderer, window: u64) {
        self.shown.remove(&window);
        self.clean(r);
    }
    fn clean(&mut self, r: &Renderer) {
        let shown = &self.shown;
        let used = |k: &Key| shown.values().any(|s| s.contains(k));
        self.gifs.retain(|key, g| {
            let keep = used(key);
            if let (false, Some(t)) = (keep, g.texture) {
                r.drop_texture(t);
            }
            keep
        });
        self.live.retain(|key, (t, ..)| {
            let keep = used(key);
            if !keep {
                r.drop_texture(*t);
            }
            keep
        });
        self.videos.tidy(r, |file, size, fit| used(&Key { file: Some(file.into()), blurred: false, moving: false, number: 0, size, fit }));
        self.all.retain(|key, (state, seen)| {
            let long = if key.size.0 * key.size.1 > 1_000_000 { KEEP_BIG } else { KEEP };
            let keep = matches!(state, State::Loading) || seen.elapsed() < long || used(key);
            if let (false, State::Ready(t)) = (keep, state) {
                r.drop_texture(*t);
            }
            keep
        });
    }
}

struct Gif {
    texture: Option<Texture>,
    frame: u64,
    wanted: Arc<AtomicBool>,
    going: Arc<AtomicBool>,
}
impl Drop for Gif {
    fn drop(&mut self) {
        self.going.store(false, Ordering::Release);
    }
}
impl Gif {
    fn play(key: Key, done: Arc<dyn Fn(Loaded) + Send + Sync>) -> Self {
        let (wanted, going) = (Arc::new(AtomicBool::new(true)), Arc::new(AtomicBool::new(true)));
        let (want, go) = (wanted.clone(), going.clone());
        std::thread::spawn(move || {
            let Some(file) = key.file.clone() else { return };
            while go.load(Ordering::Acquire) {
                let Some(decoder) = std::fs::File::open(&file).ok().and_then(|f| GifDecoder::new(BufReader::new(f)).ok()) else { return };
                let (mut due, mut shown) = (Instant::now(), 0u32);
                for f in decoder.into_frames().map_while(Result::ok) {
                    if !go.load(Ordering::Acquire) {
                        return;
                    }
                    let wait = Duration::from(f.delay()).max(Duration::from_millis(20));
                    if want.swap(false, Ordering::AcqRel) {
                        done(Loaded { key: key.clone(), pixels: Some(fitted(f.into_buffer(), key.size, key.fit)) });
                    }
                    (shown, due) = (shown + 1, due + wait);
                    std::thread::sleep(due.saturating_duration_since(Instant::now()));
                }
                if shown < 2 {
                    return;
                }
            }
        });
        Self { texture: None, frame: 0, wanted, going }
    }
}

const COARSE: u32 = 4;

fn read(source: &Source, size: (u32, u32), fit: Fit) -> Option<RgbaImage> {
    if let Source::Blurred(p) = source {
        let small = read(&Source::File(p.clone()), (size.0 / COARSE, size.1 / COARSE), fit)?;
        let mut soft = image::imageops::fast_blur(&small, 22.0 / COARSE as f32);
        for p in soft.pixels_mut() {
            let [r, g, b, _] = p.0.map(f32::from);
            let grey = r * 0.2126 + g * 0.7152 + b * 0.0722;
            p.0[..3].iter_mut().zip([r, g, b]).for_each(|(c, v)| *c = (grey + (v - grey) * 1.1).clamp(0.0, 255.0) as u8);
        }
        return Some(soft);
    }
    let whole = match source {
        Source::Blurred(_) | Source::Moving(_) | Source::Live(..) => return None,
        Source::Pixels(_, p) => RgbaImage::from_raw(p.w, p.h, p.data.clone())?,
        Source::File(p) if p.extension().is_some_and(|e| e == "svg" || e == "svgz") => return draw_svg(p, size),
        Source::File(p) => image::ImageReader::open(p).ok()?.with_guessed_format().ok()?.decode().ok()?.into_rgba8(),
    };
    Some(fitted(whole, size, fit))
}

fn fitted(whole: RgbaImage, size: (u32, u32), fit: Fit) -> RgbaImage {
    let (w, h) = (whole.width().max(1) as f32, whole.height().max(1) as f32);
    let (bw, bh) = (size.0.max(1) as f32, size.1.max(1) as f32);
    let k = match fit {
        Fit::Cover => (bw / w).max(bh / h),
        Fit::Contain => (bw / w).min(bh / h),
        Fit::Center => 1.0,
    };
    let (sw, sh) = (((w * k).round() as u32).max(1), ((h * k).round() as u32).max(1));
    let mut small = if (sw, sh) == whole.dimensions() { whole } else { image::imageops::resize(&whole, sw, sh, FilterType::CatmullRom) };
    premultiply(&mut small);
    let mut out = RgbaImage::new(size.0.max(1), size.1.max(1));
    image::imageops::replace(&mut out, &small, (size.0 as i64 - sw as i64) / 2, (size.1 as i64 - sh as i64) / 2);
    out
}

fn premultiply(i: &mut RgbaImage) {
    for p in i.pixels_mut().filter(|p| p.0[3] < 255) {
        let a = p.0[3] as u16;
        for c in &mut p.0[..3] {
            *c = (*c as u16 * a / 255) as u8;
        }
    }
}

fn draw_svg(path: &Path, size: (u32, u32)) -> Option<RgbaImage> {
    use resvg::{tiny_skia, usvg};
    // NOTE: Icons come from other programs: a picture inside may be in the file itself, never in another
    // one.
    let image_href = usvg::ImageHrefResolver { resolve_string: Box::new(|_, _, _| None), ..Default::default() };
    let tree = usvg::Tree::from_data(&std::fs::read(path).ok()?, &usvg::Options::default(), &usvg::Resolvers { image_href }).ok()?;
    let mut map = tiny_skia::Pixmap::new(size.0.max(1), size.1.max(1))?;
    let (w, h) = (tree.size().width(), tree.size().height());
    let k = (size.0 as f32 / w).min(size.1 as f32 / h);
    let to = tiny_skia::Transform::from_scale(k, k).post_translate((size.0 as f32 - w * k) / 2.0, (size.1 as f32 - h * k) / 2.0);
    resvg::render(&tree, to, &mut map.as_mut());
    RgbaImage::from_raw(map.width(), map.height(), map.take())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_and_contains() {
        let data = (0..8 * 4).flat_map(|i| if i % 8 < 4 { [255, 0, 0, 255] } else { [255, 0, 0, 0] }).collect();
        let s = Source::Pixels(1, Arc::new(Pixels { w: 8, h: 4, data }));
        let all = read(&s, (8, 8), Fit::Contain).unwrap();
        assert_eq!((all.get_pixel(0, 0).0, all.get_pixel(1, 4).0, all.get_pixel(7, 4).0), ([0; 4], [255, 0, 0, 255], [0; 4]));
        let cut = read(&s, (4, 4), Fit::Cover).unwrap();
        assert_eq!((cut.get_pixel(0, 0).0, cut.get_pixel(3, 3).0), ([255, 0, 0, 255], [0; 4]));
        assert!(read(&Source::File("/nope.png".into()), (4, 4), Fit::Cover).is_none());
    }
}
