//! The GPU side: one context for every window, and the programs that draw a [`Scene`].

use crate::effect::{Drawn, Value, for_es};
use crate::liquid::Liquid;
use crate::paint::{Clip, Corner, Item, Quad, Rect, Scene, Texture, Vertex};
use anyhow::{Context as _, Result, bail};
use glow::HasContext;
use khronos_egl as egl;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::mem::size_of;
use std::path::{Path, PathBuf};

type Egl = egl::Instance<egl::Static>;

/// EGL: where contexts and window surfaces come from
pub struct Display {
    egl: Egl,
    display: egl::Display,
    config: egl::Config,
    context: egl::Context,
    swap_damage: Option<SwapDamage>,
    has_age: bool,
}
type SwapDamage = extern "system" fn(egl::EGLDisplay, egl::EGLSurface, *const egl::Int, egl::Int) -> egl::Boolean;
const BUFFER_AGE: egl::Int = 0x313D;

impl Display {
    /// # Safety
    /// `wl_display` has to be a live `wl_display*`, and stay so while this exists.
    pub unsafe fn new(wl_display: *mut std::ffi::c_void) -> Result<Self> {
        let egl = Egl::new(egl::Static);
        let display = unsafe { egl.get_display(wl_display) }.context("no EGL display")?;
        egl.initialize(display).context("starting EGL")?;
        egl.bind_api(egl::OPENGL_ES_API)?;
        let want = [
            egl::SURFACE_TYPE,
            egl::WINDOW_BIT,
            egl::RENDERABLE_TYPE,
            egl::OPENGL_ES3_BIT,
            egl::RED_SIZE,
            8,
            egl::GREEN_SIZE,
            8,
            egl::BLUE_SIZE,
            8,
            egl::ALPHA_SIZE,
            8,
            egl::NONE,
        ];
        let config = egl.choose_first_config(display, &want)?.context("no see-through GL surface here")?;
        let version = [egl::CONTEXT_MAJOR_VERSION, 3, egl::CONTEXT_MINOR_VERSION, 1, egl::NONE];
        let context = egl.create_context(display, config, None, &version).context("OpenGL ES 3.1 is needed")?;
        egl.make_current(display, None, None, Some(context)).context("a context without a window")?;
        let has = egl.query_string(Some(display), egl::EXTENSIONS)?.to_string_lossy().into_owned();
        let named = |name: &str| has.split(' ').any(|e| e == name);
        let swap = ["KHR", "EXT"].iter().find(|v| named(&format!("EGL_{v}_swap_buffers_with_damage")));
        let swap_damage = swap.and_then(|v| egl.get_proc_address(&format!("eglSwapBuffersWithDamage{v}")));
        Ok(Self {
            swap_damage: swap_damage.map(|f| unsafe { std::mem::transmute::<extern "system" fn(), SwapDamage>(f) }),
            has_age: named("EGL_EXT_buffer_age"),
            egl,
            display,
            config,
            context,
        })
    }
    pub fn load(&self) -> glow::Context {
        unsafe { glow::Context::from_loader_function(|s| self.egl.get_proc_address(s).map_or(std::ptr::null(), |f| f as *const _)) }
    }
}

/// A window's picture. It remembers the last scene and what the buffers in flight are missing.
pub struct Canvas {
    surface: egl::Surface,
    // dropped after the surface that draws into it
    window: wayland_egl::WlEglSurface,
    size: (i32, i32),
    last: Scene,
    /// What changed in each of the last frames, newest first
    history: Vec<Rect>,
}

impl Canvas {
    pub fn new(d: &Display, surface: wayland_client::backend::ObjectId, w: i32, h: i32) -> Result<Self> {
        let window = wayland_egl::WlEglSurface::new(surface, w, h)?;
        let native = window.ptr() as egl::NativeWindowType;
        let surface = unsafe { d.egl.create_window_surface(d.display, d.config, native, None) }.context("a GL surface for the window")?;
        Ok(Self { surface, window, size: (w, h), last: Scene::default(), history: vec![] })
    }
    pub fn resize(&mut self, w: i32, h: i32) {
        if self.size != (w, h) {
            self.size = (w, h);
            self.window.resize(w, h, 0, 0);
            self.forget();
        }
    }
    /// Draw everything next time
    pub fn forget(&mut self) {
        self.last.clear();
        self.history.clear();
    }
    pub fn destroy(self, d: &Display) {
        let _ = d.egl.make_current(d.display, None, None, Some(d.context));
        let _ = d.egl.destroy_surface(d.display, self.surface);
    }

    /// Show `scene`, drawing only where it differs. False if there was nothing to draw.
    pub fn show(&mut self, d: &Display, r: &mut Renderer, scene: &mut Scene, scale: f32) -> Result<bool> {
        let (w, h) = self.size;
        let all = Rect::new(0.0, 0.0, w as f32 / scale, h as f32 / scale);
        let fresh = self.history.is_empty();
        let changed = if fresh { all } else { scene.changed_since(&self.last).meet(&all) };
        if changed.is_empty() {
            return Ok(false);
        }
        d.egl.make_current(d.display, Some(self.surface), Some(self.surface), Some(d.context))?;
        // The buffer we get was shown `age` frames ago: it misses what changed in every frame since
        let age = if d.has_age && !fresh { d.egl.query_surface(d.display, self.surface, BUFFER_AGE).unwrap_or(0) } else { 0 };
        self.history.insert(0, changed);
        self.history.truncate(4);
        let stale = match age {
            1.. if age as usize <= self.history.len() => self.history[..age as usize].iter().fold(Rect::default(), |a, b| a.join(b)),
            _ => all,
        };
        let px = |r: &Rect| {
            let (x0, y0) = ((r.x * scale).floor().max(0.0) as i32, (r.y * scale).floor().max(0.0) as i32);
            let (x1, y1) = ((r.right() * scale).ceil().min(w as f32) as i32, (r.bottom() * scale).ceil().min(h as f32) as i32);
            // GL counts from the bottom
            [x0, h - y1, x1 - x0, y1 - y0]
        };
        r.draw(scene, (w, h), scale, px(&stale), &stale);
        match d.swap_damage {
            Some(swap) => {
                let damage = px(&changed);
                if swap(d.display.as_ptr(), self.surface.as_ptr(), damage.as_ptr(), 1) == egl::FALSE {
                    bail!("showing the frame failed");
                }
            }
            None => d.egl.swap_buffers(d.display, self.surface)?,
        }
        std::mem::swap(&mut self.last, scene);
        Ok(true)
    }
    pub fn no_vsync(&self, d: &Display) {
        // Frames are paced by the compositor's callbacks; the driver must not wait as well
        let _ = d.egl.make_current(d.display, Some(self.surface), Some(self.surface), Some(d.context));
        let _ = d.egl.swap_interval(d.display, 0);
    }
}

// ── Drawing ─────────────────────────────────────────────────────────────

const QUAD_VERT: &str = "#version 310 es
layout(location=0) in vec4 rect; layout(location=1) in vec4 matrix; layout(location=2) in vec4 place;
layout(location=3) in vec4 radii; layout(location=4) in vec4 color; layout(location=5) in vec4 edge;
layout(location=6) in vec4 uv; layout(location=7) in vec4 clip; layout(location=8) in vec2 kind;
uniform vec2 area;
out vec2 at; out vec2 screen; out vec2 tex;
flat out vec2 half_size; flat out vec4 v_radii; flat out vec4 v_color; flat out vec4 v_edge; flat out vec4 v_clip; flat out vec4 v_params;
void main() {
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1);
    float pad = kind.y < 1.5 || kind.y > 3.5 ? 1.0 + place.w * 1.5 : 0.0;
    vec2 p = rect.xy - pad + corner * (rect.zw + pad * 2.0);
    half_size = rect.zw * 0.5;
    at = p - rect.xy - half_size;
    tex = mix(uv.xy, uv.zw, (p - rect.xy) / rect.zw);
    screen = mat2(matrix.xy, matrix.zw) * p + place.xy;
    v_radii = radii; v_color = color; v_edge = edge; v_clip = clip;
    v_params = vec4(place.zw, kind);
    gl_Position = vec4(screen / area * 2.0 - 1.0, 0.0, 1.0) * vec4(1.0, -1.0, 1.0, 1.0);
}";

const QUAD_FRAG: &str = "#version 310 es
precision highp float;
in vec2 at; in vec2 screen; in vec2 tex;
flat in vec2 half_size; flat in vec4 v_radii; flat in vec4 v_color; flat in vec4 v_edge; flat in vec4 v_clip; flat in vec4 v_params;
layout(binding=0) uniform sampler2D letters; layout(binding=1) uniform sampler2D emoji; layout(binding=2) uniform sampler2D image;
out vec4 result;
float box(vec2 p, vec2 b, float r) { vec2 q = abs(p) - b + r; return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r; }
float inside(float d) { float w = max(fwidth(d), 1e-4); return clamp(0.5 - d / w, 0.0, 1.0); }
void main() {
    float kind = v_params.w;
    vec4 c;
    if (kind > 1.5 && kind < 2.5) {
        c = vec4(v_color.rgb, 1.0) * (texture(letters, tex).r * v_color.a);
    } else if (kind > 2.5 && kind < 3.5) {
        c = texture(emoji, tex) * v_color.a;
    } else {
        float r = at.x < 0.0 ? (at.y < 0.0 ? v_radii.x : v_radii.w) : (at.y < 0.0 ? v_radii.y : v_radii.z);
        float d = box(at, half_size, r);
        if (kind > 0.5 && kind < 1.5) {
            float s = max(v_params.y, 0.5);
            float a = 1.0 - smoothstep(-s, s, d);
            c = vec4(v_color.rgb, 1.0) * (v_color.a * a * a);
        } else {
            vec4 body = vec4(v_color.rgb, 1.0) * v_color.a;
            if (kind > 4.5) body = mix(body, vec4(v_edge.rgb, 1.0) * v_edge.a, clamp(at.x / half_size.x * 0.5 + 0.5, 0.0, 1.0));
            else if (kind > 3.5) body = texture(image, tex) * v_color.a;
            else if (v_params.x > 0.0) body = mix(vec4(v_edge.rgb, 1.0) * v_edge.a, body, inside(d + v_params.x));
            c = body * inside(d);
        }
    }
    vec2 mid = (v_clip.xy + v_clip.zw) * 0.5;
    result = c * inside(box(screen - mid, (v_clip.zw - v_clip.xy) * 0.5, v_params.z));
}";

const MESH_VERT: &str = "#version 310 es
layout(location=0) in vec2 at; layout(location=1) in vec4 color;
uniform vec2 area; out vec2 screen; out vec4 v_color;
void main() { screen = at; v_color = color; gl_Position = vec4(at.x / area.x * 2.0 - 1.0, 1.0 - at.y / area.y * 2.0, 0.0, 1.0); }";

const MESH_FRAG: &str = "#version 310 es
precision highp float;
in vec2 screen; in vec4 v_color; uniform vec4 clip; uniform float clip_radius; out vec4 result;
void main() {
    vec2 b = (clip.zw - clip.xy) * 0.5, q = abs(screen - (clip.xy + clip.zw) * 0.5) - b + clip_radius;
    float d = min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - clip_radius;
    result = v_color * clamp(0.5 - d, 0.0, 1.0);
}";

const CUT_VERT: &str = "#version 310 es
layout(location=0) in vec2 at; layout(location=1) in vec2 uv; layout(location=2) in float there;
uniform vec2 area;
out vec2 screen; out vec2 tex; out float v_there;
void main() { screen = at; tex = uv; v_there = there; gl_Position = vec4(at.x / area.x * 2.0 - 1.0, 1.0 - at.y / area.y * 2.0, 0.0, 1.0); }";

const CUT_FRAG: &str = "#version 310 es
precision highp float;
in vec2 screen; in vec2 tex; in float v_there; out vec4 result; uniform vec4 clip; uniform float clip_radius; uniform sampler2D image;
void main() {
    vec2 b = (clip.zw - clip.xy) * 0.5, q = abs(screen - (clip.xy + clip.zw) * 0.5) - b + clip_radius;
    float d = min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - clip_radius;
    result = texture(image, tex) * v_there * clamp(0.5 - d, 0.0, 1.0);
}";

const LIQUID_VERT: &str = "#version 310 es
layout(location=0) out vec2 qt_TexCoord0;
void main() { vec2 p = vec2(gl_VertexID & 1, gl_VertexID >> 1); qt_TexCoord0 = p; gl_Position = vec4(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0); }";

/// najm's surface shader as it is, with the soft shadow Qt adds in a blur pass worked out from the distance instead.
/// The falloff is fitted to what that pass draws; like a blur, the shadows of the frame and an island add up.
fn liquid_frag() -> String {
    let source = include_str!("../../../shaders/surface.frag");
    let head = "#version 310 es\nprecision highp float;\nuniform float shadow;\nfloat shade(float d) { return 0.265 * exp(-max(d, 0.0) / 3.1); }";
    let tail = "
    float below = (shade(smin(melted, dFrame, k)) + shade(hard)) * shadow * color.a * qt_Opacity;
    fragColor += vec4(0.0, 0.0, 0.0, below) * (1.0 - fragColor.a);\n}";
    let (body, _) = source.rsplit_once('}').expect("the shader ends with main's bracket");
    body.replacen("#version 440", head, 1) + tail
}

pub struct Renderer {
    pub gl: glow::Context,
    quads: Program,
    mesh: Program,
    liquid: Program,
    cut: Program,
    block: glow::Buffer,
    /// Compiled when first wanted; nothing for those that don't
    effects: RefCell<HashMap<PathBuf, Option<Program>>>,
    /// The textures letters and emoji are in
    atlases: Cell<[Option<Texture>; 2]>,
}

struct Program {
    program: glow::Program,
    vao: glow::VertexArray,
    vbo: glow::Buffer,
}

fn bytes<T: Copy>(v: &[T]) -> &[u8] {
    // Quad, Vertex, Corner and f32 are plain floats without padding
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast(), std::mem::size_of_val(v)) }
}

impl Program {
    /// `layout` is the number of floats in each attribute
    unsafe fn new(gl: &glow::Context, vert: &str, frag: &str, layout: &[i32], per_instance: bool) -> Result<Self> {
        unsafe {
            let program = gl.create_program().map_err(anyhow::Error::msg)?;
            for (kind, source) in [(glow::VERTEX_SHADER, vert), (glow::FRAGMENT_SHADER, frag)] {
                let s = gl.create_shader(kind).map_err(anyhow::Error::msg)?;
                gl.shader_source(s, source);
                gl.compile_shader(s);
                if !gl.get_shader_compile_status(s) {
                    bail!("shader: {}", gl.get_shader_info_log(s));
                }
                gl.attach_shader(program, s);
                gl.delete_shader(s);
            }
            gl.link_program(program);
            if !gl.get_program_link_status(program) {
                bail!("shader: {}", gl.get_program_info_log(program));
            }
            let (vao, vbo) = (gl.create_vertex_array().map_err(anyhow::Error::msg)?, gl.create_buffer().map_err(anyhow::Error::msg)?);
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            let stride = layout.iter().sum::<i32>() * size_of::<f32>() as i32;
            let mut offset = 0;
            for (i, n) in layout.iter().enumerate() {
                gl.enable_vertex_attrib_array(i as u32);
                gl.vertex_attrib_pointer_f32(i as u32, *n, glow::FLOAT, false, stride, offset);
                gl.vertex_attrib_divisor(i as u32, per_instance.into());
                offset += n * size_of::<f32>() as i32;
            }
            Ok(Self { program, vao, vbo })
        }
    }
    unsafe fn start(&self, gl: &glow::Context, area: (f32, f32)) {
        unsafe {
            gl.use_program(Some(self.program));
            gl.bind_vertex_array(Some(self.vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.vbo));
            gl.uniform_2_f32(gl.get_uniform_location(self.program, "area").as_ref(), area.0, area.1);
        }
    }
}

impl Renderer {
    pub fn new(gl: glow::Context) -> Result<Self> {
        unsafe {
            let quads = Program::new(&gl, QUAD_VERT, QUAD_FRAG, &[4, 4, 4, 4, 4, 4, 4, 4, 2], true)?;
            let mesh = Program::new(&gl, MESH_VERT, MESH_FRAG, &[2, 4], false)?;
            let liquid = Program::new(&gl, LIQUID_VERT, &liquid_frag(), &[], false)?;
            let cut = Program::new(&gl, CUT_VERT, CUT_FRAG, &[2, 2, 1], false)?;
            let block = gl.create_buffer().map_err(anyhow::Error::msg)?;
            let r = Self { gl, quads, mesh, liquid, cut, block, effects: RefCell::default(), atlases: Cell::new([None; 2]) };
            r.restore();
            Ok(r)
        }
    }
    /// Put back what somebody else who draws with this context may have changed
    pub fn restore(&self) {
        let gl = &self.gl;
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            for off in [glow::DEPTH_TEST, glow::STENCIL_TEST, glow::CULL_FACE, glow::DITHER] {
                gl.disable(off);
            }
            gl.color_mask(true, true, true, true);
            gl.enable(glow::BLEND);
            gl.blend_equation(glow::FUNC_ADD);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            for buffer in [glow::PIXEL_UNPACK_BUFFER, glow::PIXEL_PACK_BUFFER] {
                gl.bind_buffer(buffer, None);
            }
            for (k, v) in [(glow::UNPACK_ROW_LENGTH, 0), (glow::UNPACK_SKIP_PIXELS, 0), (glow::UNPACK_SKIP_ROWS, 0)] {
                gl.pixel_store_i32(k, v);
            }
            for (unit, t) in [glow::TEXTURE0, glow::TEXTURE1].into_iter().zip(self.atlases.get()) {
                gl.active_texture(unit);
                gl.bind_texture(glow::TEXTURE_2D, t.and_then(Self::native));
                gl.bind_sampler(unit - glow::TEXTURE0, None);
            }
        }
    }
    /// Something to draw into that ends up in this texture
    pub fn frame_for(&self, t: Texture) -> Result<glow::Framebuffer> {
        let gl = &self.gl;
        unsafe {
            let f = gl.create_framebuffer().map_err(anyhow::Error::msg)?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(f));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Self::native(t), 0);
            let fine = gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            if fine { Ok(f) } else { bail!("the graphics card doesn't draw into textures") }
        }
    }
    /// Read and compile a shader before it is needed: that can take a moment. False if it can't be used.
    pub fn prepare(&self, shader: &Path) -> bool {
        if let Some(p) = self.effects.borrow().get(shader) {
            return p.is_some();
        }
        let source = std::fs::read_to_string(shader).map_err(anyhow::Error::from);
        let program = source.and_then(|s| unsafe { Program::new(&self.gl, LIQUID_VERT, &for_es(&s), &[], false) });
        let program = program.inspect_err(|e| eprintln!("najm: {}: {e:#}", shader.display())).ok();
        let fine = program.is_some();
        self.effects.borrow_mut().insert(shader.into(), program);
        fine
    }

    pub fn texture(&self, w: i32, h: i32, one_channel: bool, data: Option<&[u8]>) -> Texture {
        let gl = &self.gl;
        let (inside, outside) = if one_channel { (glow::R8, glow::RED) } else { (glow::RGBA8, glow::RGBA) };
        unsafe {
            let t = gl.create_texture().expect("a texture name");
            gl.active_texture(glow::TEXTURE2);
            gl.bind_texture(glow::TEXTURE_2D, Some(t));
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            gl.tex_image_2d(glow::TEXTURE_2D, 0, inside as i32, w, h, 0, outside, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(data));
            for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
            }
            Texture(t.0.get())
        }
    }
    fn native(t: Texture) -> Option<glow::Texture> {
        std::num::NonZeroU32::new(t.0).map(glow::NativeTexture)
    }
    pub fn update(&self, t: Texture, [x, y, w, h]: [i32; 4], one_channel: bool, data: &[u8]) {
        let outside = if one_channel { glow::RED } else { glow::RGBA };
        unsafe {
            self.gl.active_texture(glow::TEXTURE2);
            self.gl.bind_texture(glow::TEXTURE_2D, Self::native(t));
            self.gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            self.gl.tex_sub_image_2d(glow::TEXTURE_2D, 0, x, y, w, h, outside, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(data)));
        }
    }
    pub fn drop_texture(&self, t: Texture) {
        if let Some(t) = Self::native(t) {
            unsafe { self.gl.delete_texture(t) };
        }
    }
    /// Which textures letters and emoji are in
    pub fn atlases(&self, letters: Texture, emoji: Texture) {
        self.atlases.set([Some(letters), Some(emoji)]);
        self.restore();
    }

    /// Draw the part of `scene` inside `part`; `scissor` is the same in GL's pixels
    fn draw(&mut self, scene: &Scene, size: (i32, i32), scale: f32, scissor: [i32; 4], part: &Rect) {
        let area = (size.0 as f32 / scale, size.1 as f32 / scale);
        let gl = &self.gl;
        unsafe {
            gl.viewport(0, 0, size.0, size.1);
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(scissor[0], scissor[1], scissor[2], scissor[3]);
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
        }
        let mut batch: Vec<Quad> = vec![];
        let mut image: Option<Texture> = None;
        for (_, item) in scene.items.iter().filter(|(r, _)| !r.meet(part).is_empty()) {
            match item {
                Item::Quad(q) => batch.push(*q),
                Item::Picture(t, q) => {
                    if image.is_some_and(|i| i != *t) {
                        self.flush(&mut batch, area, image);
                    }
                    image = Some(*t);
                    batch.push(*q);
                }
                Item::Mesh(v, clip) => {
                    self.flush(&mut batch, area, image);
                    self.draw_mesh(v, clip, area);
                }
                Item::Liquid(l) => {
                    self.flush(&mut batch, area, image);
                    self.draw_liquid(l);
                }
                Item::Cut(t, _, v, clip) => {
                    self.flush(&mut batch, area, image);
                    // it takes the place of the last picture
                    image = None;
                    self.draw_cut(*t, v, clip, area);
                }
                Item::Effect(at, e) => {
                    self.flush(&mut batch, area, image);
                    image = None;
                    self.prepare(&e.shader);
                    self.draw_effect(e, at, size, scale);
                }
            }
        }
        self.flush(&mut batch, area, image);
    }
    fn flush(&self, batch: &mut Vec<Quad>, area: (f32, f32), image: Option<Texture>) {
        if batch.is_empty() {
            return;
        }
        let gl = &self.gl;
        unsafe {
            if let Some(t) = image {
                gl.active_texture(glow::TEXTURE2);
                gl.bind_texture(glow::TEXTURE_2D, Self::native(t));
            }
            self.quads.start(gl, area);
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(batch), glow::STREAM_DRAW);
            gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, batch.len() as i32);
        }
        batch.clear();
    }
    fn draw_mesh(&self, v: &[Vertex], clip: &Clip, area: (f32, f32)) {
        let gl = &self.gl;
        unsafe {
            self.mesh.start(gl, area);
            let r = &clip.rect;
            gl.uniform_4_f32(gl.get_uniform_location(self.mesh.program, "clip").as_ref(), r.x, r.y, r.right(), r.bottom());
            gl.uniform_1_f32(gl.get_uniform_location(self.mesh.program, "clip_radius").as_ref(), clip.radius);
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(v), glow::STREAM_DRAW);
            gl.draw_arrays(glow::TRIANGLES, 0, v.len() as i32);
        }
    }
    fn draw_cut(&self, t: Texture, v: &[Corner], clip: &Clip, area: (f32, f32)) {
        let gl = &self.gl;
        unsafe {
            gl.active_texture(glow::TEXTURE2);
            gl.bind_texture(glow::TEXTURE_2D, Self::native(t));
            self.cut.start(gl, area);
            let r = &clip.rect;
            let at = |name| gl.get_uniform_location(self.cut.program, name);
            gl.uniform_1_i32(at("image").as_ref(), 2);
            gl.uniform_4_f32(at("clip").as_ref(), r.x, r.y, r.right(), r.bottom());
            gl.uniform_1_f32(at("clip_radius").as_ref(), clip.radius);
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(v), glow::STREAM_DRAW);
            gl.draw_arrays(glow::TRIANGLES, 0, v.len() as i32);
        }
    }
    fn draw_effect(&self, e: &Drawn, at: &Rect, size: (i32, i32), scale: f32) {
        let gl = &self.gl;
        let effects = self.effects.borrow();
        let Some(Some(p)) = effects.get(&e.shader) else { return };
        unsafe {
            gl.use_program(Some(p.program));
            gl.bind_vertex_array(Some(p.vao));
            let place = |name: &str| gl.get_uniform_location(p.program, name);
            // 0 and 1 are the letters', 2 is for pictures
            for (i, (name, t, _)) in e.textures.iter().enumerate() {
                let Some(place) = place(name) else { continue };
                gl.active_texture(glow::TEXTURE3 + i as u32);
                gl.bind_texture(glow::TEXTURE_2D, Self::native(*t));
                gl.uniform_1_i32(Some(&place), 3 + i as i32);
            }
            gl.uniform_1_f32(place("qt_Opacity").as_ref(), 1.0);
            for (name, v) in &e.values {
                let place = place(name);
                match v {
                    Value::Number(v) => gl.uniform_1_f32(place.as_ref(), *v),
                    Value::Whole(v) => gl.uniform_1_i32(place.as_ref(), *v),
                    Value::Two(v) => gl.uniform_2_f32_slice(place.as_ref(), v),
                    Value::Three(v) => gl.uniform_3_f32_slice(place.as_ref(), v),
                    Value::Four(v) => gl.uniform_4_f32_slice(place.as_ref(), v),
                }
            }
            let px = |v: f32| (v * scale).round() as i32;
            gl.viewport(px(at.x), size.1 - px(at.bottom()), px(at.w), px(at.h));
            gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            gl.viewport(0, 0, size.0, size.1);
        }
    }
    fn draw_liquid(&self, l: &Liquid) {
        let gl = &self.gl;
        unsafe {
            self.liquid.start(gl, l.size);
            gl.uniform_1_f32(gl.get_uniform_location(self.liquid.program, "shadow").as_ref(), if l.shadow { 1.0 } else { 0.0 });
            gl.bind_buffer_base(glow::UNIFORM_BUFFER, 0, Some(self.block));
            gl.buffer_data_u8_slice(glow::UNIFORM_BUFFER, bytes(&l.uniforms()), glow::STREAM_DRAW);
            gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
        }
    }
}

const _: () = assert!(size_of::<Quad>() == 34 * size_of::<f32>() && size_of::<Vertex>() == 6 * size_of::<f32>());
