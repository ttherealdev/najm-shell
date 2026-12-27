//! The lock screen, and what happens when nobody is there: lock, screens off, sleep

mod view;

pub use view::{toast, view};

use crate::act::Act;
use najm_core::config::Idle;
use std::path::PathBuf;
use std::time::Duration;
use zeroize::Zeroizing;

#[derive(Clone)]
pub enum Do {
    Lock,
    /// The compositor locked the session, or ended the lock
    Held(bool),
    /// The same screen, without locking anything
    Preview(bool),
    /// Go to sleep, locked if that is wanted
    Sleep,
    /// The system is about to sleep, or is awake again
    Sleeping(bool),
    SleepNow,

    Type(String),
    /// The last letter, or all of them
    Erase(bool),
    Escape,
    Submit,
    /// Was it right? An error is what PAM had to say.
    Checked(Result<bool, String>),
    /// It has faded out
    Open,
    Calm(u32),
    Power(&'static str),
    Disarm(u32),

    /// Nobody was there for this long, or somebody is again
    Idle(&'static str, bool),
    Second(u32),
}
pub enum Effect {
    In(u64, Do),
    Check(Zeroizing<String>),
    /// The lock screen is on, so the computer can go to sleep
    ReadyToSleep,
    Screens(bool),
    Act(Act),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Checking,
    Wrong,
    Right,
}

#[derive(Default)]
pub struct Lock {
    /// It should be locked. Only the right password ends that.
    pub locked: bool,
    held: bool,
    pub preview: bool,
    password: Zeroizing<String>,
    phase: Phase,
    message: String,
    fails: u32,
    /// Counts the times it was opened and the wrong tries, to start their animations again
    turn: u32,
    shakes: u32,
    armed: Option<&'static str>,
    arms: u32,
    /// The system waits for the lock screen
    waiting: bool,

    /// Sleep comes in this many seconds
    pub warning: Option<u32>,
    warnings: u32,
}

/// Seconds between the warning and sleep
const WARN: u32 = 30;
/// Nobody has a longer one
const LONGEST: usize = 512;

/// There while the session is locked. If the shell dies then, the next one takes over the lock instead of leaving the
/// user in front of a black screen.
fn mark() -> Option<PathBuf> {
    let session = std::env::var("WAYLAND_DISPLAY").unwrap_or_default().replace('/', "_");
    Some(PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?).join(format!("najm-locked-{session}")))
}
pub fn was_locked() -> bool {
    mark().is_some_and(|m| m.exists())
}
fn remember(locked: bool) {
    if let Some(m) = mark() {
        let _ = if locked { std::fs::write(m, "") } else { std::fs::remove_file(m) };
    }
}

/// How long nobody has to be there for what
pub fn waits(s: &Idle, locked: bool) -> Vec<(&'static str, Duration)> {
    if s.caffeine {
        return vec![];
    }
    let minutes = |m: u32| (m > 0).then_some(m * 60);
    let mut out = vec![("lock", minutes(s.lock_after)), ("off", minutes(s.screen_off_after)), ("sleep", minutes(s.sleep_after))];
    if s.warn && !locked {
        out.push(("warn", minutes(s.sleep_after).map(|m| m - WARN)));
    }
    out.into_iter().filter_map(|(k, s)| Some((k, Duration::from_secs(s? as u64)))).collect()
}

impl Lock {
    pub fn shown(&self) -> bool {
        self.locked || self.preview
    }
    fn reset(&mut self) {
        self.password = Zeroizing::default();
        (self.phase, self.armed) = (Phase::Idle, None);
        self.message.clear();
    }
    fn lock(&mut self) {
        if !self.locked {
            self.reset();
            self.turn += 1;
            (self.locked, self.preview, self.held, self.fails) = (true, false, false, 0);
            remember(true);
        }
    }
    fn typed(&self) -> bool {
        !self.password.is_empty()
    }
    /// Letters are taken while nothing else is going on
    fn open_for_letters(&self) -> bool {
        self.shown() && !matches!(self.phase, Phase::Checking | Phase::Right)
    }
    fn wrong(&mut self, why: String) -> Vec<Effect> {
        self.phase = Phase::Wrong;
        self.password = Zeroizing::default();
        self.message = why;
        self.shakes += 1;
        vec![Effect::In(2600, Do::Calm(self.shakes))]
    }

    pub fn act(&mut self, d: Do, s: &Idle) -> Vec<Effect> {
        match d {
            Do::Lock => self.lock(),
            Do::Held(true) => {
                self.held = true;
                if std::mem::take(&mut self.waiting) {
                    // one more frame, so it is really on the screen
                    return vec![Effect::In(120, Do::SleepNow)];
                }
            }
            Do::Held(false) => {
                // Refused, or somebody else's lock took its place
                if self.locked {
                    self.locked = false;
                    remember(false);
                    self.reset();
                }
            }
            Do::Preview(on) => {
                if !self.locked && on != self.preview {
                    self.preview = on;
                    self.turn += 1;
                    self.reset();
                }
            }
            Do::Sleep => {
                if s.lock_before_sleep {
                    self.lock();
                }
                return vec![Effect::In(700, Do::Power("sleep now"))];
            }
            Do::Sleeping(true) if s.lock_before_sleep => {
                let there = self.held;
                self.lock();
                self.waiting = !there;
                if there {
                    return vec![Effect::ReadyToSleep];
                }
            }
            Do::Sleeping(true) => return vec![Effect::ReadyToSleep],
            Do::Sleeping(false) => {
                self.waiting = false;
                return vec![Effect::Screens(true)];
            }
            Do::SleepNow => return vec![Effect::ReadyToSleep],

            Do::Type(t) => {
                if self.open_for_letters() && self.password.len() + t.len() <= LONGEST {
                    if self.phase == Phase::Wrong {
                        self.phase = Phase::Idle;
                        self.message.clear();
                    }
                    // Growing would leave a copy of the old letters behind in memory
                    let mut longer = Zeroizing::new(String::with_capacity(LONGEST));
                    longer.push_str(&self.password);
                    longer.push_str(&t);
                    self.password = longer;
                }
            }
            Do::Erase(all) => {
                if self.open_for_letters() {
                    if all {
                        self.password = Zeroizing::default();
                    } else {
                        self.password.pop();
                    }
                }
            }
            Do::Escape if self.typed() => return self.act(Do::Erase(true), s),
            Do::Escape => return self.act(Do::Preview(false), s),
            Do::Submit => {
                if self.open_for_letters() && self.typed() {
                    self.phase = Phase::Checking;
                    self.message.clear();
                    return vec![Effect::Check(self.password.clone())];
                }
            }
            // An answer nobody waits for opens nothing
            Do::Checked(_) if self.phase != Phase::Checking => {}
            Do::Checked(Ok(true)) => {
                (self.phase, self.fails) = (Phase::Right, 0);
                return vec![Effect::In(520, Do::Open)];
            }
            Do::Checked(answer) => {
                self.fails += 1;
                let why = match answer {
                    Err(why) => why,
                    _ if self.fails >= 3 => "Too many tries: your account may be paused for a few minutes".into(),
                    _ => "Wrong password".into(),
                };
                return self.wrong(why);
            }
            Do::Open => {
                if self.phase == Phase::Right {
                    (self.locked, self.preview, self.held) = (false, false, false);
                    remember(false);
                    self.reset();
                }
            }
            Do::Calm(n) => {
                if n == self.shakes && self.phase == Phase::Wrong {
                    self.phase = Phase::Idle;
                    self.message.clear();
                }
            }
            Do::Power(what) => {
                if what != "sleep" && what != "sleep now" && self.armed != Some(what) {
                    self.armed = Some(what);
                    self.arms += 1;
                    return vec![Effect::In(3000, Do::Disarm(self.arms))];
                }
                self.armed = None;
                if what == "sleep now" {
                    return vec![Effect::Act(Act::Power("suspend"))];
                }
                if !self.preview {
                    // it is locked already
                    return vec![Effect::Act(Act::Power(if what == "sleep" { "suspend" } else { what }))];
                }
            }
            Do::Disarm(n) => {
                if n == self.arms {
                    self.armed = None;
                }
            }

            Do::Idle("lock", true) => self.lock(),
            Do::Idle("off", yes) => return vec![Effect::Screens(!yes)],
            Do::Idle("sleep", true) => {
                self.warning = None;
                return self.act(Do::Sleep, s);
            }
            Do::Idle("warn", yes) => {
                self.warnings += 1;
                self.warning = yes.then_some(WARN);
                if yes {
                    return vec![Effect::In(1000, Do::Second(self.warnings))];
                }
            }
            Do::Idle(..) => {}
            Do::Second(n) => {
                if let Some(left) = self.warning.as_mut().filter(|_| n == self.warnings) {
                    *left = left.saturating_sub(1);
                    return vec![Effect::In(1000, Do::Second(n))];
                }
            }
        }
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(l: &mut Lock, s: &Idle, text: &str) {
        for c in text.chars() {
            l.act(Do::Type(c.to_string()), s);
        }
    }

    #[test]
    fn only_the_right_password_opens_it() {
        let (mut l, s) = (Lock::default(), Idle::default());
        l.act(Do::Lock, &s);
        assert!(l.act(Do::Submit, &s).is_empty(), "nothing typed, nothing asked");
        // answers and timers that nobody waits for
        l.act(Do::Checked(Ok(true)), &s);
        l.act(Do::Open, &s);
        l.act(Do::Escape, &s);
        l.act(Do::Preview(false), &s);
        assert!(l.locked);
        typed(&mut l, &s, "wrong");
        assert!(matches!(&l.act(Do::Submit, &s)[..], [Effect::Check(p)] if p.as_str() == "wrong"));
        assert!(l.act(Do::Submit, &s).is_empty(), "one at a time");
        l.act(Do::Checked(Ok(false)), &s);
        l.act(Do::Open, &s);
        assert!(l.locked && !l.typed() && l.message == "Wrong password");
        typed(&mut l, &s, "right");
        l.act(Do::Submit, &s);
        l.act(Do::Checked(Ok(true)), &s);
        assert!(l.locked, "until it has faded");
        l.act(Do::Open, &s);
        assert!(!l.locked);
        l.act(Do::Lock, &s);
        l.act(Do::Checked(Ok(true)), &s);
        l.act(Do::Open, &s);
        assert!(l.locked, "the old answer doesn't count again");
        remember(false);
    }

    #[test]
    fn sleep_waits_for_the_lock() {
        let (mut l, s) = (Lock::default(), Idle::default());
        assert!(l.act(Do::Sleeping(true), &s).is_empty() && l.locked);
        assert!(matches!(l.act(Do::Held(true), &s)[..], [Effect::In(_, Do::SleepNow)]));
        assert!(matches!(l.act(Do::Sleeping(true), &s)[..], [Effect::ReadyToSleep]), "it is there already");
        let no = Idle { lock_before_sleep: false, ..s };
        let mut l = Lock::default();
        assert!(matches!(l.act(Do::Sleeping(true), &no)[..], [Effect::ReadyToSleep]) && !l.locked);
        remember(false);
    }

    #[test]
    fn letters_can_be_taken_back() {
        let (mut l, s) = (Lock::default(), Idle::default());
        l.act(Do::Preview(true), &s);
        typed(&mut l, &s, "abé");
        l.act(Do::Erase(false), &s);
        assert_eq!(l.password.as_str(), "ab");
        l.act(Do::Escape, &s);
        assert!(!l.typed() && l.preview);
        l.act(Do::Escape, &s);
        assert!(!l.preview);
    }

    #[test]
    fn asks_for_the_right_pauses() {
        let s = Idle { lock_after: 10, screen_off_after: 0, sleep_after: 20, warn: true, caffeine: false, ..Idle::default() };
        let secs = |s: &Idle| waits(s, false).into_iter().map(|(k, d)| (k, d.as_secs())).collect::<Vec<_>>();
        assert_eq!(secs(&s), [("lock", 600), ("sleep", 1200), ("warn", 1170)]);
        assert!(secs(&Idle { caffeine: true, ..s }).is_empty());
    }
}
