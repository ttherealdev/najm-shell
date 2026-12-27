//! The life of a panel that opens when the pointer waits at its place: hidden, peeking, or open until it is closed.
//! `components/PanelMachine.qml`.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Life {
    #[default]
    Hidden,
    /// Goes away when the pointer does
    Peek,
    Open,
}

/// A wait. By the time it is over something else may have happened, and then it means nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wait(u32);

/// What to wait for before asking again
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    ToOpen(Wait),
    ToClose(Wait),
}

#[derive(Debug, Default)]
pub struct Machine {
    pub life: Life,
    inside: bool,
    turn: u32,
}
impl Machine {
    pub fn shown(&self) -> bool {
        self.life != Life::Hidden
    }
    pub fn pinned(&self) -> bool {
        self.life == Life::Open
    }
    /// The pointer is where it matters, or not
    pub fn pointer(&mut self, inside: bool) -> Option<Next> {
        self.inside = inside;
        self.turn += 1;
        match (self.life, inside) {
            (Life::Hidden, true) => Some(Next::ToOpen(Wait(self.turn))),
            (Life::Peek, false) => Some(Next::ToClose(Wait(self.turn))),
            _ => None,
        }
    }
    /// The wait is over. `hold` keeps a peeking panel there, and says to wait once more.
    pub fn waited(&mut self, w: Wait, hold: bool) -> Option<Next> {
        if w.0 != self.turn {
            return None;
        }
        match (self.life, self.inside) {
            (Life::Hidden, true) => self.life = Life::Peek,
            (Life::Peek, false) if hold => return Some(Next::ToClose(w)),
            (Life::Peek, false) => self.life = Life::Hidden,
            _ => {}
        }
        None
    }
    /// Opened or closed on purpose: nothing that was waited for counts any more
    pub fn go(&mut self, to: Life) {
        self.life = to;
        self.turn += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait(n: Option<Next>) -> Wait {
        match n {
            Some(Next::ToOpen(w) | Next::ToClose(w)) => w,
            None => panic!("nothing to wait for"),
        }
    }

    #[test]
    fn peeks_and_goes() {
        let mut m = Machine::default();
        let first = wait(m.pointer(true));
        assert_eq!(m.pointer(false), None);
        m.waited(first, false);
        assert!(!m.shown(), "it was only passed over");
        let w = wait(m.pointer(true));
        m.waited(w, false);
        assert_eq!(m.life, Life::Peek);
        let w = wait(m.pointer(false));
        assert_eq!(m.waited(w, true), Some(Next::ToClose(w)), "held open");
        m.waited(w, false);
        assert!(!m.shown());
    }

    #[test]
    fn what_was_opened_on_purpose_stays() {
        let mut m = Machine::default();
        let w = wait(m.pointer(true));
        m.go(Life::Open);
        assert_eq!(m.pointer(false), None);
        m.waited(w, false);
        assert!(m.pinned());
    }
}
