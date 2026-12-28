use crate::images::Pixels;
use anyhow::{Context, Result};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use smithay_client_toolkit::dispatch2::Dispatch2;
use smithay_client_toolkit::globals::GlobalData;
use smithay_client_toolkit::shm::{Shm, ShmHandler, raw::RawPool};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_buffer::WlBuffer, wl_registry, wl_shm::{self, Format, WlShm}};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, WEnum, delegate_noop};

mod proto {
    use wayland_client;
    use wayland_client::protocol::*;
    pub mod __interfaces {
        use wayland_client::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/hyprland-toplevel-export-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protocols/hyprland-toplevel-export-v1.xml");
}
use proto::hyprland_toplevel_export_frame_v1::{Event, Flags, HyprlandToplevelExportFrameV1 as Frame};
use proto::hyprland_toplevel_export_manager_v1::HyprlandToplevelExportManagerV1 as Manager;

#[derive(Clone, Debug, PartialEq)]
pub struct Want {
    pub window: u64,
    // NOTE: About how wide it will be seen. Never smaller than this, and at most twice as wide.
    pub width: u32,
}

// NOTE: Pictures of windows while they change, also of those on another workspace. It listens on a
// connection of its own, so a slow window never holds up the shell. Dropping it ends it.
pub struct Peek(Arc<Mutex<Option<Vec<Want>>>>, Arc<AtomicBool>);
impl Peek {
    pub fn start(told: impl Fn(u64, Pixels) -> bool + Send + 'static) -> Self {
        let wants = Arc::new(Mutex::new(Some(vec![])));
        let rests = Arc::new(AtomicBool::new(false));
        let (mine, rest) = (wants.clone(), rests.clone());
        std::thread::spawn(move || {
            if let Err(e) = watch(&mine, &rest, Box::new(told)) {
                eprintln!("najm: no live windows: {e:#}");
            }
        });
        Self(wants, rests)
    }
    // NOTE: Taking pictures costs the compositor time. While something moves under the hand, it has none to spare.
    pub fn rest(&self, yes: bool) {
        self.1.store(yes, Ordering::Relaxed);
    }
    pub fn want(&self, all: Vec<Want>) {
        if let Ok(mut w) = self.0.lock() {
            *w = Some(all);
        }
    }
}
impl Drop for Peek {
    fn drop(&mut self) {
        if let Ok(mut w) = self.0.lock() {
            *w = None;
        }
    }
}

const PAUSE: Duration = Duration::from_millis(66);
const AFTER_TROUBLE: Duration = Duration::from_millis(700);

struct One {
    width: u32,
    frame: Option<Frame>,
    shape: Option<(Format, u32, u32, u32)>,
    pool: Option<RawPool>,
    buffer: Option<WlBuffer>,
    upside_down: bool,
    seen: bool,
    last: Option<Pixels>,
    due: Instant,
}
struct State {
    shm: Shm,
    all: HashMap<u64, One>,
    told: Box<dyn Fn(u64, Pixels) -> bool>,
    gone: bool,
}

fn watch(wants: &Mutex<Option<Vec<Want>>>, rest: &AtomicBool, told: Box<dyn Fn(u64, Pixels) -> bool>) -> Result<()> {
    let connection = Connection::connect_to_env()?;
    let (globals, mut queue): (_, EventQueue<State>) = registry_queue_init(&connection)?;
    let qh = queue.handle();
    let manager: Manager = globals.bind(&qh, 1..=1, ()).context("the compositor doesn't show its windows")?;
    let mut s = State { shm: Shm::bind(&globals, &qh)?, all: HashMap::new(), told, gone: false };
    let tick = Timespec::try_from(Duration::from_millis(12))?;
    while !s.gone {
        let Some(now) = wants.lock().ok().and_then(|w| w.clone()) else { return Ok(()) };
        s.all.retain(|w, one| now.iter().any(|n| n.window == *w) || one.end());
        for w in now {
            let one = s.all.entry(w.window).or_insert_with(|| One { width: 0, frame: None, shape: None, pool: None, buffer: None, upside_down: false, seen: false, last: None, due: Instant::now() });
            // NOTE: The picture has another size now: don't wait for the window to change by itself.
            one.seen &= one.width == w.width;
            one.width = w.width;
            if one.frame.is_none() && one.due <= Instant::now() && !rest.load(Ordering::Relaxed) {
                one.frame = Some(manager.capture_toplevel(0, w.window as u32, &qh, w.window));
            }
        }
        queue.flush()?;
        if let Some(guard) = queue.prepare_read() {
            let fd = guard.connection_fd();
            match poll(&mut [PollFd::new(&fd, PollFlags::IN)], Some(&tick)) {
                Ok(n) if n > 0 => drop(guard.read()?),
                _ => drop(guard),
            }
        }
        queue.dispatch_pending(&mut s)?;
    }
    Ok(())
}

impl One {
    // NOTE: Says false, for `retain`.
    fn end(&mut self) -> bool {
        self.frame.take().inspect(Frame::destroy);
        self.buffer.take().inspect(WlBuffer::destroy);
        false
    }
    fn again(&mut self, wait: Duration) {
        self.end();
        self.due = Instant::now() + wait;
    }
}

impl Dispatch<Frame, u64> for State {
    fn event(s: &mut Self, frame: &Frame, e: Event, window: &u64, _: &Connection, qh: &QueueHandle<Self>) {
        let Some(one) = s.all.get_mut(window).filter(|o| o.frame.as_ref() == Some(frame)) else { return };
        match e {
            Event::Buffer { format: WEnum::Value(f), width, height, stride } if order(f).is_some() => one.shape = Some((f, width, height, stride)),
            Event::BufferDone => {
                let Some((format, w, h, stride)) = one.shape.filter(|s| s.1 > 0 && s.2 > 0) else { return one.again(AFTER_TROUBLE) };
                let long = stride as usize * h as usize;
                if one.pool.as_ref().is_none_or(|p| p.len() < long) {
                    one.pool = RawPool::new(long, &s.shm).ok();
                }
                let Some(pool) = &mut one.pool else { return one.again(AFTER_TROUBLE) };
                let buffer = pool.create_buffer(0, w as i32, h as i32, stride as i32, format, (), qh);
                frame.copy(&buffer, i32::from(!one.seen));
                one.buffer = Some(buffer);
            }
            Event::Flags { flags } => one.upside_down = matches!(flags, WEnum::Value(f) if f.contains(Flags::YInvert)),
            Event::Ready { .. } => {
                if let (Some((format, w, h, stride)), Some(pool)) = (one.shape, &mut one.pool) {
                    let small = shrink(&pool.mmap()[..], format, (w, h, stride), one.width, one.upside_down);
                    one.seen = true;
                    // NOTE: Showing a picture is itself a change on the screen, and brings the next one. Only
                    // what is new may be told, or it never comes to rest.
                    if one.last.as_ref() != Some(&small) {
                        one.last = Some(small.clone());
                        s.gone |= !(s.told)(*window, small);
                    }
                }
                one.again(PAUSE);
            }
            Event::Failed => one.again(AFTER_TROUBLE),
            _ => {}
        }
    }
}

// NOTE: Where red, green, blue and alpha are in the four bytes; no alpha when it says nothing.
fn order(f: Format) -> Option<([usize; 3], bool)> {
    Some(match f {
        Format::Argb8888 => ([2, 1, 0], true),
        Format::Xrgb8888 => ([2, 1, 0], false),
        Format::Abgr8888 => ([0, 1, 2], true),
        Format::Xbgr8888 => ([0, 1, 2], false),
        _ => return None,
    })
}

fn shrink(from: &[u8], format: Format, (w, h, stride): (u32, u32, u32), width: u32, upside_down: bool) -> Pixels {
    let ([r, g, b], alpha) = order(format).unwrap_or(([2, 1, 0], false));
    let n = (w / width.max(1)).clamp(1, 16).min(h) as usize;
    let (to_w, to_h) = (w as usize / n, h as usize / n);
    let mut data = vec![0u8; to_w * to_h * 4];
    let mut sums = vec![[0u32; 4]; to_w];
    for (y, out) in data.chunks_exact_mut(to_w * 4).enumerate() {
        sums.fill([0; 4]);
        for k in 0..n {
            let line = if upside_down { h as usize - 1 - (y * n + k) } else { y * n + k };
            let line = &from[line * stride as usize..][..to_w * n * 4];
            for (sum, block) in sums.iter_mut().zip(line.chunks_exact(n * 4)) {
                for p in block.as_chunks::<4>().0 {
                    (0..4).for_each(|c| sum[c] += p[c] as u32);
                }
            }
        }
        let all = (n * n) as u32;
        for (o, sum) in out.as_chunks_mut::<4>().0.iter_mut().zip(&sums) {
            let v = sum.map(|v| (v / all) as u8);
            *o = [v[r], v[g], v[b], if alpha { v[3] } else { 255 }];
        }
    }
    Pixels { w: to_w as u32, h: to_h as u32, data }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}
impl ShmHandler for State {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}
delegate_noop!(State: ignore Manager);
delegate_noop!(State: ignore WlBuffer);
impl Dispatch<WlShm, GlobalData> for State {
    fn event(s: &mut Self, shm: &WlShm, e: wl_shm::Event, d: &GlobalData, c: &Connection, qh: &QueueHandle<Self>) {
        d.event(s, shm, e, c, qh);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shrinks_and_turns() {
        // NOTE: Four by two with two bytes of padding: blue above, red below.
        let (blue, red) = ([200u8, 0, 0, 100], [0u8, 0, 200, 100]);
        let from: Vec<u8> = [blue, red].iter().flat_map(|c| c.repeat(4).into_iter().chain([9, 9])).collect();
        let same = shrink(&from, Format::Argb8888, (4, 2, 18), 3, false);
        assert_eq!((same.w, same.h, &same.data[..4], &same.data[16..20]), (4, 2, &[0, 0, 200, 100][..], &[200, 0, 0, 100][..]));
        assert_eq!(shrink(&from, Format::Xrgb8888, (4, 2, 18), 4, true).data[..4], [200, 0, 0, 255]);
        let half = shrink(&from, Format::Argb8888, (4, 2, 18), 2, false);
        assert_eq!((half.w, half.h, &half.data[..4]), (2, 1, &[100, 0, 100, 100][..]));
    }
}
