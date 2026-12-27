//! The connection to the compositor and the loop everything happens in. The app says which windows there should be and
//! what is in them; this keeps them that way. It sleeps until there is an event, and draws a window only when its
//! frame is due.

use crate::el::{Button, El, Stage, Ui};
use crate::anim::Id;
use crate::gl::{Canvas, Display, Renderer};
use crate::images::{Images, Loaded};
use crate::input::{Done, Key};
use crate::paint::{Rect, Scene};
use crate::shapes::Shapes;
use crate::text::Fonts;
use crate::video::Videos;
use anyhow::{Context as _, Result};
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState, FrameCallbackData, Region},
    delegate_dispatch2, delegate_registry,
    output::{OutputHandler, OutputState},
    reexports::{
        calloop::{self, EventLoop, LoopHandle, timer::TimeoutAction, timer::Timer},
        calloop_wayland_source::WaylandSource,
        protocols::ext::idle_notify::v1::client::{
            ext_idle_notification_v1::{self, ExtIdleNotificationV1},
            ext_idle_notifier_v1::ExtIdleNotifierV1,
        },
        protocols::wp::{
            fractional_scale::v1::client::{wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1, wp_fractional_scale_v1},
            viewporter::client::{wp_viewport::WpViewport, wp_viewporter::WpViewporter},
        },
    },
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    session_lock::{SessionLock, SessionLockHandler, SessionLockState, SessionLockSurface, SessionLockSurfaceConfigure},
    seat::{
        Capability, SeatHandler, SeatState,
        keyboard::{KeyEvent, KeyboardHandler, Keysym, Modifiers, RawModifiers},
        pointer::{CursorIcon, PointerEvent, PointerEventKind, PointerHandler, ThemeSpec, ThemedPointer},
    },
    shell::{
        WaylandSurface,
        wlr_layer::{LayerShell, LayerShellHandler, LayerSurface, LayerSurfaceConfigure},
        xdg::{
            XdgShell,
            window::{Window as Toplevel, WindowConfigure, WindowDecorations, WindowHandler},
        },
    },
    shm::{Shm, ShmHandler},
};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle,
    globals::registry_queue_init,
    protocol::{wl_keyboard, wl_output, wl_pointer, wl_seat, wl_surface},
};

pub use smithay_client_toolkit::shell::wlr_layer::{Anchor, KeyboardInteractivity as Keyboard, Layer};

#[derive(Clone, Debug, PartialEq)]
pub struct Output {
    pub name: String,
    pub size: (i32, i32),
}

/// Where the pointer goes to a window
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Touch {
    /// Never: clicks go through
    Nowhere,
    /// Where there is something with a name or an action
    Elements,
    /// Everywhere, like any app
    All,
}

/// What kind of window it is
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Part of the desktop, stuck to its edges
    Layer,
    /// In front of everything, and nothing behind it can be reached: while there is one, the session is locked
    Lock,
    /// One like any app's, with this title and never smaller than this. `size` is how big it opens; it can be closed from outside.
    Normal(&'static str, (u32, u32)),
}

/// A window there should be. Two with the same `key` on the same output are the same window.
#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    pub key: &'static str,
    pub output: String,
    pub kind: Kind,
    pub namespace: &'static str,
    pub layer: Layer,
    pub anchor: Anchor,
    /// 0 is as wide or high as the output
    pub size: (u32, u32),
    /// Room other windows leave: -1 to ignore everybody else's
    pub reserve: i32,
    /// Nothing behind it can be seen, so nobody has to draw that
    pub opaque: bool,
    pub touch: Touch,
    pub keyboard: Keyboard,
}

pub trait App: Sized + 'static {
    type Act: Clone + 'static;
    /// Which windows there should be
    fn windows(&self, outputs: &[Output]) -> Vec<Window>;
    /// What is in one
    fn view(&mut self, window: &Window, ui: &mut Ui<Self::Act>) -> El<Self::Act>;
    /// A key, before the text field that is typed in gets it
    fn first(&mut self, _window: &Window, _key: &Key) -> Option<Self::Act> {
        None
    }
    /// A key no text field wanted
    fn key(&mut self, _window: &Window, _key: &Key) -> Option<Self::Act> {
        None
    }
    /// The user (or the compositor) wants a normal window gone
    fn closed(&mut self, _window: &Window) -> Option<Self::Act> {
        None
    }
    /// The session is locked now, or it no longer is: the compositor said so
    fn locked(&mut self, _yes: bool) -> Option<Self::Act> {
        None
    }
    /// After how long without a hand on anything the app wants to know
    fn idle(&self) -> Vec<(&'static str, Duration)> {
        vec![]
    }
    /// That long has passed, or somebody is back
    fn idled(&mut self, _name: &'static str, _yes: bool) -> Option<Self::Act> {
        None
    }
    /// Do something. Afterwards every window is looked at again.
    fn act(&mut self, act: Self::Act, cx: &mut Cx<Self>);
}

/// What an action can do to the world outside the app
pub struct Cx<'a, A: App> {
    timers: &'a LoopHandle<'static, State<A>>,
    quit: &'a mut bool,
}
impl<A: App> Cx<'_, A> {
    /// Do `act` later
    pub fn after(&self, wait: Duration, act: A::Act) {
        let mut act = Some(act);
        let _ = self.timers.insert_source(Timer::from_duration(wait), move |_, _, s| {
            s.todo.extend(act.take());
            TimeoutAction::Drop
        });
    }
    pub fn quit(&mut self) {
        *self.quit = true;
    }
}

/// What comes back from our own threads
enum Inner {
    Picture(Loaded),
    /// A video has a new frame
    Frame,
    Paste(Id, String),
}

/// How the rest of the program, on any thread, reaches the app
pub type Sender<T> = calloop::channel::Sender<T>;

enum Role {
    Layer(LayerSurface),
    Lock(SessionLockSurface),
    Normal(Toplevel),
}
impl Role {
    fn wl_surface(&self) -> &wl_surface::WlSurface {
        match self {
            Self::Layer(s) => s.wl_surface(),
            Self::Lock(s) => s.wl_surface(),
            Self::Normal(s) => s.wl_surface(),
        }
    }
}

struct Live<A: App> {
    window: Window,
    surface: Role,
    viewport: Option<WpViewport>,
    scaling: Option<wp_fractional_scale_v1::WpFractionalScaleV1>,
    canvas: Option<Canvas>,
    stage: Stage<A::Act>,
    size: (u32, u32),
    scale: f32,
    /// Has to be looked at
    stale: bool,
    /// The compositor will say when the next frame is due
    waiting: bool,
    touch: Vec<[i32; 4]>,
}

struct State<A: App> {
    app: A,
    /// We were told about new frames and haven't looked yet
    told: Arc<AtomicBool>,
    windows: Vec<Live<A>>,
    todo: Vec<A::Act>,
    fonts: Option<Fonts>,
    shapes: Shapes,
    images: Images,
    inner: calloop::channel::Sender<Inner>,
    scene: Scene,
    gl: Renderer,
    display: Display,
    start: Instant,
    quit: bool,
    timers: LoopHandle<'static, State<A>>,

    connection: Connection,
    registry: RegistryState,
    seats: SeatState,
    outputs: OutputState,
    compositor: CompositorState,
    layers: LayerShell,
    normal: Option<XdgShell>,
    locker: SessionLockState,
    lock: Option<SessionLock>,
    idle: Option<ExtIdleNotifierV1>,
    waits: Vec<((&'static str, Duration), ExtIdleNotificationV1)>,
    shm: Shm,
    viewporter: Option<WpViewporter>,
    fractional: Option<WpFractionalScaleManagerV1>,
    pointer: Option<ThemedPointer>,
    keyboard: Option<wl_keyboard::WlKeyboard>,
    modifiers: Modifiers,
    /// The window that is typed in
    typing: Option<wl_surface::WlSurface>,
}

/// Run the app until it quits. `start` gets the way to send it things, before the first frame.
pub fn run<A: App>(app: A, start: impl FnOnce(Sender<A::Act>)) -> Result<()> {
    let connection = Connection::connect_to_env().context("no Wayland compositor")?;
    let (globals, queue) = registry_queue_init::<State<A>>(&connection)?;
    let qh = queue.handle();
    let mut events: EventLoop<State<A>> = EventLoop::try_new()?;
    WaylandSource::new(connection.clone(), queue).insert(events.handle()).map_err(|e| anyhow::anyhow!("{e}"))?;
    let (sender, inbox) = calloop::channel::channel();
    events
        .handle()
        .insert_source(inbox, |e, _, s: &mut State<A>| {
            if let calloop::channel::Event::Msg(act) = e {
                s.todo.push(act);
            }
        })
        .map_err(|e| anyhow::anyhow!("{e}"))?;

    let (inner, back) = calloop::channel::channel();
    events
        .handle()
        .insert_source(back, |e, _, s: &mut State<A>| {
            if let calloop::channel::Event::Msg(m) = e {
                s.came_back(m);
            }
        })
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    let (pictures, frames) = (inner.clone(), inner.clone());

    let wl_display = connection.backend().display_ptr().cast();
    let display = unsafe { Display::new(wl_display) }?;
    let gl = Renderer::new(display.load())?;
    // Several frames may be due before we get to look; one word is enough for all of them
    let told = Arc::new(AtomicBool::new(false));
    let word = told.clone();
    let videos = Videos::new(wl_display, move || {
        if !word.swap(true, Ordering::AcqRel) {
            let _ = frames.send(Inner::Frame);
        }
    });
    let done = move |l| drop(pictures.send(Inner::Picture(l)));
    let mut state = State {
        app,
        told,
        windows: vec![],
        todo: vec![],
        fonts: None,
        shapes: Shapes::default(),
        images: Images::new(done, videos),
        inner,
        scene: Scene::default(),
        gl,
        display,
        start: Instant::now(),
        quit: false,
        timers: events.handle(),
        connection: connection.clone(),
        registry: RegistryState::new(&globals),
        seats: SeatState::new(&globals, &qh),
        outputs: OutputState::new(&globals, &qh),
        compositor: CompositorState::bind(&globals, &qh).context("wl_compositor")?,
        layers: LayerShell::bind(&globals, &qh).context("this compositor has no layer shell")?,
        normal: XdgShell::bind(&globals, &qh).ok(),
        locker: SessionLockState::new(&globals, &qh),
        lock: None,
        idle: globals.bind(&qh, 1..=1, ()).ok(),
        waits: vec![],
        shm: Shm::bind(&globals, &qh).context("wl_shm")?,
        viewporter: globals.bind(&qh, 1..=1, ()).ok(),
        fractional: globals.bind(&qh, 1..=1, ()).ok(),
        pointer: None,
        keyboard: None,
        modifiers: Modifiers::default(),
        typing: None,
    };
    start(sender);
    while !state.quit {
        events.dispatch(None, &mut state)?;
        state.settle(&qh);
    }
    Ok(())
}

impl<A: App> State<A> {
    /// Everything that came in is in: act on it, then bring the windows up to date
    fn settle(&mut self, qh: &QueueHandle<Self>) {
        // Drawing can ask for things too, so look again until there is nothing left to do
        for _ in 0..8 {
            let acted = !self.todo.is_empty();
            for act in std::mem::take(&mut self.todo) {
                self.app.act(act, &mut Cx { timers: &self.timers, quit: &mut self.quit });
            }
            if acted {
                self.arrange(qh);
                self.wait_for_idle(qh);
                self.windows.iter_mut().for_each(|w| w.stale = true);
            }
            for i in 0..self.windows.len() {
                if self.windows[i].stale && !self.windows[i].waiting && self.windows[i].canvas.is_some() {
                    self.draw(i, qh);
                }
            }
            if self.todo.is_empty() {
                break;
            }
        }
    }

    fn came_back(&mut self, m: Inner) {
        match m {
            Inner::Picture(l) => {
                let to = self.images.arrived(&self.gl, l);
                self.windows.iter_mut().filter(|w| to.as_ref().is_none_or(|t| t.contains(&w.stage.number))).for_each(|w| w.stale = true);
            }
            Inner::Frame => {
                self.told.store(false, Ordering::Release);
                if self.images.follow(&self.gl) {
                    for w in self.windows.iter_mut().filter(|w| self.images.moves(w.stage.number)) {
                        w.stale = true;
                    }
                }
            }
            Inner::Paste(id, text) => {
                for w in &mut self.windows {
                    self.todo.extend(w.stage.paste(id, &text));
                }
            }
        }
    }

    fn typed(&mut self, e: KeyEvent) {
        let m = self.modifiers;
        let key = Key { sym: e.keysym, text: e.utf8, ctrl: m.ctrl, shift: m.shift, alt: m.alt, logo: m.logo };
        let Some(w) = self.windows.iter_mut().find(|w| Some(w.surface.wl_surface()) == self.typing.as_ref()) else { return };
        w.stale = true;
        if let Some(act) = self.app.first(&w.window, &key) {
            self.todo.push(act);
            return;
        }
        let (used, done, act) = w.stage.key(&key);
        self.todo.extend(act);
        match (done, w.stage.typing_in()) {
            (Some(Done::Copy(s) | Done::Cut(s)), _) => copy(s),
            (Some(Done::Paste), Some(id)) => {
                let back = self.inner.clone();
                std::thread::spawn(move || {
                    let out = std::process::Command::new("wl-paste").args(["--no-newline", "--type", "text"]).output();
                    if let Ok(o) = out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()) {
                        let _ = back.send(Inner::Paste(id, o));
                    }
                });
            }
            _ => {}
        }
        if !used {
            self.todo.extend(self.app.key(&w.window, &key));
        }
    }

    /// Keep the compositor telling us about exactly the pauses the app cares for
    fn wait_for_idle(&mut self, qh: &QueueHandle<Self>) {
        let (Some(notifier), Some(seat)) = (&self.idle, self.seats.seats().next()) else { return };
        let want = self.app.idle();
        self.waits.retain(|(w, n)| {
            let keep = want.contains(w);
            if !keep {
                n.destroy();
            }
            keep
        });
        for w in want {
            if !self.waits.iter().any(|x| x.0 == w) {
                self.waits.push((w, notifier.get_idle_notification(w.1.as_millis() as u32, &seat, qh, w.0)));
            }
        }
    }

    /// Open, change and close windows until they are what the app wants
    fn arrange(&mut self, qh: &QueueHandle<Self>) {
        let known: Vec<(wl_output::WlOutput, Output)> = self
            .outputs
            .outputs()
            .filter_map(|o| {
                let i = self.outputs.info(&o)?;
                Some((o, Output { name: i.name?, size: i.logical_size? }))
            })
            .collect();
        let want = self.app.windows(&known.iter().map(|k| k.1.clone()).collect::<Vec<_>>());
        let same = |a: &Window, b: &Window| (a.key, &a.output) == (b.key, &b.output);
        // The lock comes first and goes last: the desktop must not be seen in between
        let locking = want.iter().any(|w| w.kind == Kind::Lock);
        if locking && self.lock.is_none() {
            match self.locker.lock(qh) {
                Ok(l) => self.lock = Some(l),
                Err(e) => {
                    eprintln!("najm: this compositor can't lock the session: {e}");
                    self.todo.extend(self.app.locked(false));
                }
            }
        }
        if !locking && self.lock.as_ref().is_some_and(|l| l.is_locked()) {
            self.lock.take().inspect(SessionLock::unlock);
            let _ = self.connection.flush();
        }
        let mut i = 0;
        while i < self.windows.len() {
            if want.iter().any(|w| same(w, &self.windows[i].window)) {
                i += 1;
            } else {
                self.drop_window(i);
            }
        }
        for w in want {
            if let Some(live) = self.windows.iter_mut().find(|l| same(&l.window, &w)) {
                if live.window != w {
                    live.window = w;
                    live.tell();
                    if !matches!(live.surface, Role::Lock(_)) {
                        live.surface.wl_surface().commit();
                    }
                    live.stale = true;
                }
                continue;
            }
            // a normal one belongs to no output: the compositor decides where it goes
            let output = known.iter().find(|k| k.1.name == w.output).map(|k| &k.0);
            if output.is_none() && !matches!(w.kind, Kind::Normal(..)) {
                continue;
            }
            let surface = self.compositor.create_surface(qh);
            let viewport = self.viewporter.as_ref().map(|v| v.get_viewport(&surface, qh, ()));
            let scaling = self.fractional.as_ref().map(|f| f.get_fractional_scale(&surface, qh, surface.id()));
            let surface = match w.kind {
                Kind::Layer => Role::Layer(self.layers.create_layer_surface(qh, surface, w.layer, Some(w.namespace), output)),
                Kind::Lock => match self.lock.as_ref().zip(output) {
                    Some((l, output)) => Role::Lock(l.create_lock_surface(surface, output, qh)),
                    None => continue,
                },
                Kind::Normal(title, least) => match &self.normal {
                    Some(x) => {
                        let t = x.create_window(surface, WindowDecorations::RequestServer, qh);
                        t.set_title(title);
                        t.set_min_size(Some(least));
                        t.set_app_id(w.namespace);
                        Role::Normal(t)
                    }
                    None => continue,
                },
            };
            let live = Live { window: w, surface, viewport, scaling, canvas: None, stage: Stage::default(), size: (0, 0), scale: 1.0, stale: true, waiting: false, touch: vec![[-1; 4]] };
            live.tell();
            // a lock surface may not be committed before it knows its size
            if !matches!(live.surface, Role::Lock(_)) {
                live.surface.wl_surface().commit();
            }
            self.windows.push(live);
        }
    }

    fn draw(&mut self, i: usize, qh: &QueueHandle<Self>) {
        let time = self.start.elapsed().as_secs_f64();
        let w = &mut self.windows[i];
        let Some(canvas) = &mut w.canvas else { return };
        let fonts = self.fonts.get_or_insert_with(|| Fonts::new(&self.gl));
        fonts.scale = w.scale;
        let size = (w.size.0 as f32, w.size.1 as f32);
        for _ in 0..2 {
            fonts.restarted = false;
            w.stage.render(time, size, (fonts, &mut self.shapes, &mut self.images, &self.gl), &mut self.scene, |ui| self.app.view(&w.window, ui));
            if !fonts.restarted {
                break;
            }
            canvas.forget();
        }
        w.stale = w.stage.motion.moving();
        self.todo.extend(w.stage.take_outbox());
        let touch = match w.window.touch {
            Touch::Nowhere => vec![],
            Touch::All => vec![[0, 0, w.size.0 as i32, w.size.1 as i32]],
            Touch::Elements => w.stage.touchable().iter().map(|r: &Rect| [r.x.floor(), r.y.floor(), r.w.ceil(), r.h.ceil()].map(|v| v as i32)).collect(),
        };
        let wl = w.surface.wl_surface();
        let retouch = touch != w.touch;
        if retouch && let Ok(region) = Region::new(&self.compositor) {
            touch.iter().for_each(|[x, y, w, h]| region.add(*x, *y, *w, *h));
            wl.set_input_region(Some(region.wl_region()));
            w.touch = touch;
        }
        if w.stale {
            wl.frame(qh, FrameCallbackData(wl.clone()));
            w.waiting = true;
        }
        match canvas.show(&self.display, &mut self.gl, &mut self.scene, w.scale) {
            // swapping the buffers committed the surface
            Ok(true) => {}
            Ok(false) if w.stale || retouch => w.surface.wl_surface().commit(),
            Ok(false) => {}
            Err(e) => eprintln!("najm: {}: {e:#}", w.window.key),
        }
    }

    fn at(&mut self, s: &wl_surface::WlSurface) -> Option<&mut Live<A>> {
        self.windows.iter_mut().find(|w| w.surface.wl_surface() == s)
    }
}

impl<A: App> Live<A> {
    fn tell(&self) {
        let w = &self.window;
        let Role::Layer(s) = &self.surface else { return };
        s.set_layer(w.layer);
        s.set_anchor(w.anchor);
        s.set_size(w.size.0, w.size.1);
        s.set_exclusive_zone(w.reserve);
        s.set_keyboard_interactivity(w.keyboard);
    }
    /// Size or scale is new: the picture has to follow
    fn fit(&mut self, d: &Display, compositor: &CompositorState) {
        let (w, h) = (((self.size.0 as f32 * self.scale).round() as i32).max(1), ((self.size.1 as f32 * self.scale).round() as i32).max(1));
        match &mut self.canvas {
            Some(c) => c.resize(w, h),
            None => match Canvas::new(d, self.surface.wl_surface().id(), w, h) {
                Ok(c) => {
                    c.no_vsync(d);
                    self.canvas = Some(c);
                }
                Err(e) => eprintln!("najm: {}: {e:#}", self.window.key),
            },
        }
        if self.window.opaque
            && let Ok(region) = Region::new(compositor)
        {
            region.add(0, 0, self.size.0 as i32, self.size.1 as i32);
            self.surface.wl_surface().set_opaque_region(Some(region.wl_region()));
        }
        if let Some(v) = &self.viewport {
            v.set_destination(self.size.0.max(1) as i32, self.size.1.max(1) as i32);
        }
        self.stale = true;
    }
    fn close(self, d: &Display) {
        if let Some(c) = self.canvas {
            c.destroy(d);
        }
        if let Some(s) = &self.scaling {
            s.destroy();
        }
        if let Some(v) = &self.viewport {
            v.destroy();
        }
    }
}

impl<A: App> CompositorHandler for State<A> {
    fn scale_factor_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: i32) {}
    fn transform_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: wl_output::Transform) {}
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, s: &wl_surface::WlSurface, _: u32) {
        if let Some(w) = self.at(s) {
            w.waiting = false;
        }
    }
    fn surface_enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
    fn surface_leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
}

impl<A: App> State<A> {
    fn drop_window(&mut self, i: usize) {
        let w = self.windows.remove(i);
        self.images.closed(&self.gl, w.stage.number);
        w.close(&self.display);
    }
    /// The compositor said how big a window is
    fn sized(&mut self, s: &wl_surface::WlSurface, size: (u32, u32)) {
        if let Some(i) = self.windows.iter().position(|w| w.surface.wl_surface() == s) {
            let w = &mut self.windows[i];
            if w.size != size || w.canvas.is_none() {
                w.size = size;
                w.fit(&self.display, &self.compositor);
            }
        }
    }
}

impl<A: App> LayerShellHandler for State<A> {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, layer: &LayerSurface) {
        if let Some(i) = self.windows.iter().position(|w| w.surface.wl_surface() == layer.wl_surface()) {
            self.drop_window(i);
        }
    }
    fn configure(&mut self, _: &Connection, _: &QueueHandle<Self>, layer: &LayerSurface, c: LayerSurfaceConfigure, _: u32) {
        self.sized(layer.wl_surface(), c.new_size);
    }
}

impl<A: App> WindowHandler for State<A> {
    fn request_close(&mut self, _: &Connection, _: &QueueHandle<Self>, t: &Toplevel) {
        if let Some(w) = self.at(t.wl_surface()).map(|w| w.window.clone()) {
            self.todo.extend(self.app.closed(&w));
        }
    }
    fn configure(&mut self, _: &Connection, _: &QueueHandle<Self>, t: &Toplevel, c: WindowConfigure, _: u32) {
        // Without a wish from the compositor it is as big as the app likes it
        let own = self.at(t.wl_surface()).map_or((800, 600), |w| if w.size == (0, 0) { w.window.size } else { w.size });
        let size = (c.new_size.0.map_or(own.0, |v| v.get()), c.new_size.1.map_or(own.1, |v| v.get()));
        self.sized(t.wl_surface(), size);
    }
}

impl<A: App> SessionLockHandler for State<A> {
    fn locked(&mut self, _: &Connection, qh: &QueueHandle<Self>, _: SessionLock) {
        self.todo.extend(self.app.locked(true));
        // It may have been unlocked again before the compositor got to it
        self.arrange(qh);
    }
    fn finished(&mut self, _: &Connection, _: &QueueHandle<Self>, _: SessionLock) {
        self.lock = None;
        while let Some(i) = self.windows.iter().position(|w| matches!(w.surface, Role::Lock(_))) {
            self.drop_window(i);
        }
        self.todo.extend(self.app.locked(false));
    }
    fn configure(&mut self, _: &Connection, _: &QueueHandle<Self>, s: SessionLockSurface, c: SessionLockSurfaceConfigure, _: u32) {
        self.sized(s.wl_surface(), c.new_size);
    }
}

impl<A: App> Dispatch<ExtIdleNotificationV1, &'static str> for State<A> {
    fn event(s: &mut Self, n: &ExtIdleNotificationV1, e: ext_idle_notification_v1::Event, name: &&'static str, _: &Connection, _: &QueueHandle<Self>) {
        // One that was given up may still have something to say
        if s.waits.iter().any(|w| w.1 == *n) {
            match e {
                ext_idle_notification_v1::Event::Idled => s.todo.extend(s.app.idled(name, true)),
                ext_idle_notification_v1::Event::Resumed => s.todo.extend(s.app.idled(name, false)),
                _ => {}
            }
        }
    }
}

impl<A: App> Dispatch<wp_fractional_scale_v1::WpFractionalScaleV1, wayland_client::backend::ObjectId> for State<A> {
    fn event(
        s: &mut Self,
        _: &wp_fractional_scale_v1::WpFractionalScaleV1,
        e: wp_fractional_scale_v1::Event,
        id: &wayland_client::backend::ObjectId,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wp_fractional_scale_v1::Event::PreferredScale { scale } = e
            && let Some(w) = s.windows.iter_mut().find(|w| w.surface.wl_surface().id() == *id)
        {
            let scale = scale as f32 / 120.0;
            if w.scale != scale {
                w.scale = scale;
                if w.canvas.is_some() {
                    w.fit(&s.display, &s.compositor);
                }
            }
        }
    }
}

macro_rules! silent {
    ($($t:ty),*) => {$(
        impl<A: App> Dispatch<$t, ()> for State<A> {
            fn event(_: &mut Self, _: &$t, _: <$t as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
        }
    )*};
}
silent!(WpViewporter, WpViewport, WpFractionalScaleManagerV1, ExtIdleNotifierV1);

impl<A: App> OutputHandler for State<A> {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.outputs
    }
    fn new_output(&mut self, _: &Connection, qh: &QueueHandle<Self>, _: wl_output::WlOutput) {
        self.arrange(qh);
    }
    fn update_output(&mut self, _: &Connection, qh: &QueueHandle<Self>, _: wl_output::WlOutput) {
        self.arrange(qh);
    }
    fn output_destroyed(&mut self, _: &Connection, qh: &QueueHandle<Self>, _: wl_output::WlOutput) {
        self.arrange(qh);
    }
}

impl<A: App> SeatHandler for State<A> {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seats
    }
    fn new_seat(&mut self, _: &Connection, qh: &QueueHandle<Self>, _: wl_seat::WlSeat) {
        self.wait_for_idle(qh);
    }
    fn new_capability(&mut self, _: &Connection, qh: &QueueHandle<Self>, seat: wl_seat::WlSeat, c: Capability) {
        if c == Capability::Pointer && self.pointer.is_none() {
            let cursor = self.compositor.create_surface(qh);
            self.pointer = self.seats.get_pointer_with_theme::<_, ()>(qh, &seat, self.shm.wl_shm(), cursor, ThemeSpec::default()).ok();
        }
        if c == Capability::Keyboard && self.keyboard.is_none() {
            let again: Box<dyn FnMut(&mut Self, &wl_keyboard::WlKeyboard, KeyEvent)> = Box::new(|s, _, e| s.typed(e));
            self.keyboard = self.seats.get_keyboard_with_repeat(qh, &seat, None, self.timers.clone(), again).ok();
        }
    }
    fn remove_capability(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat, c: Capability) {
        if c == Capability::Keyboard
            && let Some(k) = self.keyboard.take()
        {
            k.release();
        }
        if c == Capability::Pointer
            && let Some(p) = self.pointer.take()
        {
            p.pointer().release();
        }
    }
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
}

impl<A: App> PointerHandler for State<A> {
    fn pointer_frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_pointer::WlPointer, events: &[PointerEvent]) {
        let mut todo = vec![];
        for e in events {
            let Some(w) = self.windows.iter_mut().find(|w| *w.surface.wl_surface() == e.surface) else { continue };
            let at = (e.position.0 as f32, e.position.1 as f32);
            let button = |b: u32| match b {
                0x110 => Some(Button::Left),
                0x111 => Some(Button::Right),
                0x112 => Some(Button::Middle),
                _ => None,
            };
            let mut moved = |at| {
                let (changed, acts) = w.stage.pointer(at);
                w.stale |= changed;
                todo.extend(acts);
            };
            match &e.kind {
                PointerEventKind::Enter { .. } | PointerEventKind::Motion { .. } => moved(Some(at)),
                PointerEventKind::Leave { .. } => moved(None),
                PointerEventKind::Press { button: b, .. } => {
                    todo.extend(button(*b).and_then(|b| w.stage.press(b)));
                    w.stale = true;
                }
                PointerEventKind::Release { button: b, .. } => {
                    todo.extend(button(*b).and_then(|b| w.stage.release(b)));
                    w.stale = true;
                }
                PointerEventKind::Axis { vertical, .. } => {
                    // A wheel has clicks; a finger on a touchpad only has pixels
                    let clicks = vertical.value120 as f64 / 120.0;
                    let steps = if clicks != 0.0 { clicks } else { vertical.absolute / 15.0 };
                    if steps != 0.0 {
                        todo.extend(w.stage.wheel(-steps as f32, (clicks == 0.0).then_some(-vertical.absolute as f32)));
                        w.stale = true;
                    }
                }
            }
            if let Some(p) = &self.pointer
                && !matches!(e.kind, PointerEventKind::Leave { .. })
            {
                let over_text = w.stage.over_text();
                let icon = if over_text { CursorIcon::Text } else if w.stage.clickable() { CursorIcon::Pointer } else { CursorIcon::Default };
                let _ = p.set_cursor(&self.connection, icon);
            }
        }
        self.todo.extend(todo);
    }
}

impl<A: App> KeyboardHandler for State<A> {
    fn enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, s: &wl_surface::WlSurface, _: u32, _: &[u32], _: &[Keysym]) {
        self.typing = Some(s.clone());
    }
    fn leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: &wl_surface::WlSurface, _: u32) {
        self.typing = None;
    }
    fn press_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, e: KeyEvent) {
        self.typed(e);
    }
    fn repeat_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, e: KeyEvent) {
        self.typed(e);
    }
    fn release_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, _: KeyEvent) {}
    fn update_modifiers(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, m: Modifiers, _: RawModifiers, _: u32) {
        self.modifiers = m;
    }
}

/// Put text on the clipboard
pub fn copy(s: String) {
    use std::io::Write;
    std::thread::spawn(move || {
        let child = std::process::Command::new("wl-copy").stdin(std::process::Stdio::piped()).spawn();
        if let Ok(mut c) = child {
            if let Some(mut i) = c.stdin.take() {
                let _ = i.write_all(s.as_bytes());
            }
            let _ = c.wait();
        }
    });
}

impl<A: App> ShmHandler for State<A> {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}
impl<A: App> ProvidesRegistryState for State<A> {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }
    registry_handlers![OutputState, SeatState];
}
delegate_registry!(@<A: App> State<A>);
delegate_dispatch2!(@<A: App> State<A>);
