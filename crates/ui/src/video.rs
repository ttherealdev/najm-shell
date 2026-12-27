//! Moving pictures, played by libmpv straight into a texture, on the graphics card where it can.
//! The library is opened when the first video is wanted; without it (or without a video) this costs nothing.

use crate::gl::Renderer;
use crate::images::Fit;
use crate::paint::Texture;
use anyhow::{Context, Result, bail};
use glow::HasContext;
use libloading::{Library, Symbol};
use std::ffi::{CString, c_char, c_int, c_void};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

type Handle = *mut c_void;
type RenderContext = *mut c_void;

#[repr(C)]
struct Param {
    kind: c_int,
    data: *mut c_void,
}
#[repr(C)]
struct GlInit {
    get_proc_address: extern "C" fn(*mut c_void, *const c_char) -> *mut c_void,
    context: *mut c_void,
}
#[repr(C)]
struct Fbo {
    fbo: c_int,
    w: c_int,
    h: c_int,
    format: c_int,
}
#[repr(C)]
struct Event {
    id: c_int,
    error: c_int,
    reply: u64,
    data: *mut c_void,
}
const END: Param = Param { kind: 0, data: std::ptr::null_mut() };
const API_TYPE: c_int = 1;
const GL_INIT: c_int = 2;
const GL_FBO: c_int = 3;
const FLIP_Y: c_int = 4;
const WL_DISPLAY: c_int = 9;
const BLOCK_FOR_TARGET_TIME: c_int = 12;
const NEW_FRAME: u64 = 1;
const EVENT_NONE: c_int = 0;
const EVENT_END_FILE: c_int = 7;
const ENDED_BADLY: c_int = 4;

macro_rules! library {
    ($($name:ident: fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        /// The few functions of libmpv that are needed
        struct Mpv { $($name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)* _library: Library }
        impl Mpv {
            fn open() -> Result<Self> {
                // On NixOS libraries have no common place, so the build says where it is
                let names = option_env!("NAJM_LIBMPV").into_iter().chain(["libmpv.so.2", "libmpv.so"]);
                let library = names.filter_map(|n| unsafe { Library::new(n) }.ok()).next().context("libmpv is needed to play videos")?;
                unsafe {
                    $(let $name: Symbol<unsafe extern "C" fn($($arg),*) $(-> $ret)?> = library.get(concat!("mpv_", stringify!($name)).as_bytes())?;
                    let $name = *$name;)*
                    Ok(Self { $($name,)* _library: library })
                }
            }
        }
    };
}
library! {
    create: fn() -> Handle;
    initialize: fn(Handle) -> c_int;
    terminate_destroy: fn(Handle);
    set_option_string: fn(Handle, *const c_char, *const c_char) -> c_int;
    set_property_string: fn(Handle, *const c_char, *const c_char) -> c_int;
    command: fn(Handle, *mut *const c_char) -> c_int;
    wait_event: fn(Handle, f64) -> *mut Event;
    render_context_create: fn(*mut RenderContext, Handle, *mut Param) -> c_int;
    render_context_set_update_callback: fn(RenderContext, extern "C" fn(*mut c_void), *mut c_void);
    render_context_update: fn(RenderContext) -> u64;
    render_context_render: fn(RenderContext, *mut Param) -> c_int;
    render_context_free: fn(RenderContext);
}

unsafe extern "C" {
    fn eglGetProcAddress(name: *const c_char) -> *mut c_void;
}
extern "C" fn gl_function(_: *mut c_void, name: *const c_char) -> *mut c_void {
    unsafe { eglGetProcAddress(name) }
}

type Wake = Arc<dyn Fn() + Send + Sync>;
extern "C" fn frame_is_due(wake: *mut c_void) {
    // mpv calls this on a thread of its own, and nothing of mpv may be called back from here
    unsafe { (*(wake as *const Wake))() }
}

struct Player {
    mpv: Arc<Mpv>,
    handle: Handle,
    context: RenderContext,
    /// Kept where mpv has its address
    _wake: Box<Wake>,
    file: PathBuf,
    size: (u32, u32),
    fit: Fit,
    texture: Texture,
    fbo: glow::Framebuffer,
    /// How many frames were drawn; 0 is "nothing to see yet"
    frame: u64,
    bad: bool,
    wanted: Instant,
}

impl Player {
    fn new(mpv: Arc<Mpv>, r: &Renderer, wl_display: *mut c_void, wake: Wake, file: &Path, size: (u32, u32), fit: Fit, paused: bool) -> Result<Self> {
        let text = |s: &str| CString::new(s).context("a name with a zero in it");
        let handle = unsafe { (mpv.create)() };
        if handle.is_null() {
            bail!("mpv doesn't start");
        }
        let options = [
            ("config", "no"),
            ("terminal", "no"),
            ("vo", "libmpv"),
            ("hwdec", "auto-safe"),
            ("loop-file", "inf"),
            ("aid", "no"),
            ("sid", "no"),
            ("osc", "no"),
            ("load-scripts", "no"),
            ("ytdl", "no"),
            ("profile", "fast"),
            // a wallpaper is a short local file: no need to read far ahead
            ("cache", "no"),
            ("demuxer-max-bytes", "8MiB"),
            ("demuxer-max-back-bytes", "0"),
            ("video-timing-offset", "0"),
            ("panscan", if fit == Fit::Cover { "1.0" } else { "0.0" }),
            ("video-unscaled", if fit == Fit::Center { "yes" } else { "no" }),
            ("pause", if paused { "yes" } else { "no" }),
        ];
        let (mut context, wake) = (std::ptr::null_mut(), Box::new(wake));
        unsafe {
            for (k, v) in options {
                (mpv.set_option_string)(handle, text(k)?.as_ptr(), text(v)?.as_ptr());
            }
            let started = (mpv.initialize)(handle);
            let mut init = GlInit { get_proc_address: gl_function, context: std::ptr::null_mut() };
            let mut params = [
                Param { kind: API_TYPE, data: c"opengl".as_ptr() as *mut c_void },
                Param { kind: GL_INIT, data: (&raw mut init).cast() },
                Param { kind: WL_DISPLAY, data: wl_display },
                END,
            ];
            if started < 0 || (mpv.render_context_create)(&raw mut context, handle, params.as_mut_ptr()) < 0 {
                (mpv.terminate_destroy)(handle);
                bail!("mpv can't draw here");
            }
            (mpv.render_context_set_update_callback)(context, frame_is_due, (&raw const *wake) as *mut c_void);
            let file = CString::new(file.as_os_str().as_encoded_bytes())?;
            let mut command = [c"loadfile".as_ptr(), file.as_ptr(), std::ptr::null()];
            (mpv.command)(handle, command.as_mut_ptr());
        }
        let texture = r.texture(size.0 as i32, size.1 as i32, false, None);
        let fbo = r.frame_for(texture)?;
        r.restore();
        Ok(Self { mpv, handle, context, _wake: wake, file: file.into(), size, fit, texture, fbo, frame: 0, bad: false, wanted: Instant::now() })
    }

    /// Draw the next frame if it is time for one
    fn follow(&mut self, r: &Renderer) -> bool {
        unsafe {
            loop {
                let e = (self.mpv.wait_event)(self.handle, 0.0);
                match e.as_ref() {
                    None => break,
                    Some(e) if e.id == EVENT_NONE => break,
                    Some(e) if e.id == EVENT_END_FILE && !e.data.is_null() => self.bad |= *(e.data as *const c_int) == ENDED_BADLY,
                    _ => {}
                }
            }
            if (self.mpv.render_context_update)(self.context) & NEW_FRAME == 0 {
                return false;
            }
            let mut to = Fbo { fbo: self.fbo.0.get() as c_int, w: self.size.0 as c_int, h: self.size.1 as c_int, format: glow::RGBA8 as c_int };
            // our textures have their first row at the top
            let (mut flip, mut wait) = (0 as c_int, 0 as c_int);
            let mut params = [
                Param { kind: GL_FBO, data: (&raw mut to).cast() },
                Param { kind: FLIP_Y, data: (&raw mut flip).cast() },
                Param { kind: BLOCK_FOR_TARGET_TIME, data: (&raw mut wait).cast() },
                END,
            ];
            r.gl.disable(glow::BLEND);
            r.gl.disable(glow::SCISSOR_TEST);
            r.gl.bind_vertex_array(None);
            (self.mpv.render_context_render)(self.context, params.as_mut_ptr());
            r.restore();
        }
        self.frame += 1;
        true
    }
    fn pause(&self, yes: bool) {
        unsafe { (self.mpv.set_property_string)(self.handle, c"pause".as_ptr(), if yes { c"yes" } else { c"no" }.as_ptr()) };
    }
    fn stop(self, r: &Renderer) {
        unsafe {
            (self.mpv.render_context_free)(self.context);
            (self.mpv.terminate_destroy)(self.handle);
            r.gl.delete_framebuffer(self.fbo);
        }
        r.drop_texture(self.texture);
        r.restore();
    }
}

/// Every video that is on some screen
pub struct Videos {
    library: Option<Option<Arc<Mpv>>>,
    all: Vec<Player>,
    wl_display: *mut c_void,
    wake: Wake,
    paused: bool,
}

/// A video nobody shows goes on this long, in case it comes back
const KEEP: Duration = Duration::from_millis(1500);

impl Videos {
    /// `wake` is called on another thread when a frame is due; [`Videos::follow`] draws it
    pub fn new(wl_display: *mut c_void, wake: impl Fn() + Send + Sync + 'static) -> Self {
        Self { library: None, all: vec![], wl_display, wake: Arc::new(wake), paused: false }
    }
    fn find(&self, file: &Path, size: (u32, u32), fit: Fit) -> Option<usize> {
        self.all.iter().position(|p| p.file == file && p.size == size && p.fit == fit)
    }
    /// The frame to show now and its number. The first time this starts the video, and there is none yet.
    pub fn get(&mut self, r: &Renderer, file: &Path, size: (u32, u32), fit: Fit) -> Option<(Texture, u64)> {
        let i = match self.find(file, size, fit) {
            Some(i) => i,
            None => {
                let library = self.library.get_or_insert_with(|| Mpv::open().map(Arc::new).inspect_err(|e| eprintln!("najm: {e:#}")).ok());
                let p = Player::new(library.clone()?, r, self.wl_display, self.wake.clone(), file, size, fit, self.paused);
                self.all.push(p.inspect_err(|e| eprintln!("najm: {}: {e:#}", file.display())).ok()?);
                self.all.len() - 1
            }
        };
        let p = &mut self.all[i];
        p.wanted = Instant::now();
        (p.frame > 0).then_some((p.texture, p.frame))
    }
    /// It can't be played
    pub fn is_bad(&self, file: &Path) -> bool {
        matches!(self.library, Some(None)) || self.all.iter().any(|p| p.file == file && p.bad)
    }
    /// Draw what is due. True if there is something new to show.
    pub fn follow(&mut self, r: &Renderer) -> bool {
        // every one of them, not only the first with news
        self.all.iter_mut().fold(false, |any, p| p.follow(r) | any)
    }
    pub fn pause(&mut self, yes: bool) {
        if self.paused != yes {
            self.paused = yes;
            self.all.iter().for_each(|p| p.pause(yes));
        }
    }
    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }
    /// Stop those that `used` doesn't know and nobody has asked for in a while
    pub fn tidy(&mut self, r: &Renderer, used: impl Fn(&Path, (u32, u32), Fit) -> bool) {
        let mut i = 0;
        while i < self.all.len() {
            let p = &self.all[i];
            if used(&p.file, p.size, p.fit) || p.wanted.elapsed() < KEEP {
                i += 1;
            } else {
                self.all.swap_remove(i).stop(r);
            }
        }
    }
}

/// What this can play, by its name
pub fn is_video(p: &Path) -> bool {
    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase();
    ["mp4", "webm", "mkv", "mov", "avi", "m4v"].contains(&ext.as_str())
}
