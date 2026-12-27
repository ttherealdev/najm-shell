//! Keys, and what they do to a line of text

/// A key that was pressed
#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub sym: Sym,
    /// What it types, if it types something
    pub text: Option<String>,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    /// Super
    pub logo: bool,
}
pub use smithay_client_toolkit::seat::keyboard::Keysym as Sym;

/// A text field: the text, the caret, and the other end of what is selected
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line {
    pub text: String,
    pub caret: usize,
    pub anchor: usize,
}

/// What a key did to a field
#[derive(Clone, Debug, PartialEq)]
pub enum Done {
    /// Nothing: somebody else may want it
    Nothing,
    Moved,
    Changed,
    Copy(String),
    /// Copied, and the text is gone
    Cut(String),
    Paste,
}

impl Line {
    pub fn new(text: &str) -> Self {
        Self { text: text.into(), caret: text.len(), anchor: text.len() }
    }
    pub fn selected(&self) -> std::ops::Range<usize> {
        self.caret.min(self.anchor)..self.caret.max(self.anchor)
    }
    pub fn type_in(&mut self, s: &str) {
        let r = self.selected();
        self.text.replace_range(r.clone(), s);
        self.caret = r.start + s.len();
        self.anchor = self.caret;
    }
    fn before(&self, word: bool) -> usize {
        let t = &self.text[..self.caret];
        if !word {
            return t.char_indices().next_back().map_or(0, |(i, _)| i);
        }
        let end = t.trim_end().len();
        t[..end].char_indices().rev().find(|(_, c)| c.is_whitespace()).map_or(0, |(i, c)| i + c.len_utf8())
    }
    fn after(&self, word: bool) -> usize {
        let t = &self.text[self.caret..];
        if !word {
            return self.caret + t.chars().next().map_or(0, char::len_utf8);
        }
        let start = t.len() - t.trim_start().len();
        self.caret + t[start..].find(char::is_whitespace).map_or(t.len(), |i| i + start)
    }
    fn go(&mut self, to: usize, select: bool) -> Done {
        self.caret = to;
        if !select {
            self.anchor = to;
        }
        Done::Moved
    }
    fn delete(&mut self, to: usize) -> Done {
        if self.selected().is_empty() {
            self.anchor = to;
        }
        if self.selected().is_empty() {
            return Done::Moved;
        }
        self.type_in("");
        Done::Changed
    }

    pub fn press(&mut self, k: &Key) -> Done {
        let picked = self.selected();
        match k.sym {
            Sym::BackSpace => self.delete(self.before(k.ctrl)),
            Sym::Delete | Sym::KP_Delete => self.delete(self.after(k.ctrl)),
            Sym::Left if !k.shift && !picked.is_empty() => self.go(picked.start, false),
            Sym::Right if !k.shift && !picked.is_empty() => self.go(picked.end, false),
            // At the end there is nowhere to go, but maybe somewhere else to
            Sym::Left if self.caret == 0 && !k.shift => Done::Nothing,
            Sym::Right if self.caret == self.text.len() && !k.shift => Done::Nothing,
            Sym::Left => self.go(self.before(k.ctrl), k.shift),
            Sym::Right => self.go(self.after(k.ctrl), k.shift),
            Sym::Home => self.go(0, k.shift),
            Sym::End => self.go(self.text.len(), k.shift),
            Sym::a | Sym::A if k.ctrl => {
                self.anchor = 0;
                self.go(self.text.len(), true)
            }
            Sym::c | Sym::C if k.ctrl && !picked.is_empty() => Done::Copy(self.text[picked].into()),
            Sym::x | Sym::X if k.ctrl && !picked.is_empty() => {
                let cut = self.text[picked].to_string();
                self.type_in("");
                Done::Cut(cut)
            }
            Sym::v | Sym::V if k.ctrl => Done::Paste,
            Sym::u | Sym::U if k.ctrl => {
                self.anchor = self.caret;
                self.delete(0)
            }
            _ => match &k.text {
                Some(t) if !k.ctrl && !k.alt && !t.is_empty() && !t.chars().any(char::is_control) => {
                    self.type_in(t);
                    Done::Changed
                }
                _ => Done::Nothing,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(sym: Sym, ctrl: bool, shift: bool) -> Key {
        Key { sym, text: None, ctrl, shift, alt: false, logo: false }
    }
    fn typed(s: &str) -> Key {
        Key { sym: Sym::NoSymbol, text: Some(s.into()), ctrl: false, shift: false, alt: false, logo: false }
    }

    #[test]
    fn edits_like_a_text_field() {
        let mut l = Line::new("hello نجم");
        l.press(&key(Sym::BackSpace, false, false));
        assert_eq!(l.text, "hello نج");
        l.press(&key(Sym::BackSpace, true, false));
        assert_eq!((l.text.as_str(), l.caret), ("hello ", 6));
        l.press(&typed("x"));
        l.press(&key(Sym::Home, false, true));
        assert_eq!(l.selected(), 0..7);
        assert_eq!(l.press(&key(Sym::x, true, false)), Done::Cut("hello x".into()));
        assert_eq!(l.press(&key(Sym::BackSpace, false, false)), Done::Moved);
        assert_eq!(l.text, "");
        assert_eq!(l.press(&key(Sym::Escape, false, false)), Done::Nothing);
    }

    #[test]
    fn words() {
        let mut l = Line::new("one two  three");
        l.press(&key(Sym::Left, true, false));
        assert_eq!(l.caret, 9);
        l.press(&key(Sym::Left, true, false));
        assert_eq!(l.caret, 4);
        l.press(&key(Sym::Right, true, true));
        assert_eq!(&l.text[l.selected()], "two");
        l.press(&typed("2"));
        assert_eq!(l.text, "one 2  three");
    }
}
