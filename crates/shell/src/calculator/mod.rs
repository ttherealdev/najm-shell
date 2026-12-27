mod view;

pub use view::view;

use najm_core::calc::{With, convert, evaluate_with, format, so_far};
use najm_ui::input::{Key, Sym};

#[derive(Clone, Debug)]
pub enum Do {
    Open,
    Close,
    Toggle,
    Type(String),
    Press(&'static str),
    Recall(usize),
    Forget,
    Degrees,
    More,
    Copy,
    Settled(u32),
}
pub enum Effect {
    Copy(String),
    In(u64, Do),
}

const KEEP: usize = 50;

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub sum: String,
    pub answer: String,
}

#[derive(Default)]
pub struct Calculator {
    pub open: bool,
    sum: String,
    history: Vec<Line>,
    answer: f64,
    degrees: bool,
    more: bool,
    done: bool,
    wrong: u32,
    failed: bool,
    copied: Option<u32>,
    copies: u32,
    back: Option<usize>,
}

impl Calculator {
    fn with(&self) -> With {
        With { degrees: self.degrees, answer: self.answer }
    }
    // NOTE: The number, how it is shown, and whether the sum is whole or still being typed.
    fn result(&self) -> Option<(f64, String, bool)> {
        if self.sum.trim().is_empty() {
            return None;
        }
        if let Some((v, unit)) = convert(&self.sum) {
            return Some((v, format!("{} {unit}", format(v, false)), true));
        }
        if let Some(v) = evaluate_with(&self.sum, self.with()) {
            return Some((v, format(v, false), true));
        }
        so_far(&self.sum, self.with()).map(|v| (v, format(v, false), false))
    }

    fn press(&mut self, key: &str) {
        let done = std::mem::take(&mut self.done);
        self.back = None;
        match key {
            "C" => self.sum.clear(),
            "⌫" if done => self.sum.clear(),
            "⌫" => {
                // NOTE: `sin(` goes in one press, as it came.
                let s = self.sum.trim_end_matches('(');
                let name = s.len() - s.trim_end_matches(|c: char| c.is_ascii_lowercase()).len();
                if self.sum.ends_with('(') && name > 1 {
                    self.sum.truncate(s.len() - name);
                } else {
                    self.sum.pop();
                }
            }
            "=" => self.equals(),
            "( )" => {
                let open = self.sum.matches('(').count() > self.sum.matches(')').count();
                let after = self.sum.chars().next_back().is_some_and(|c| c.is_ascii_digit() || ")%!πe".contains(c));
                self.sum.push(if open && after { ')' } else { '(' });
            }
            "±" => self.turn_sign(),
            "." => {
                let number = self.sum.rsplit(|c: char| !c.is_ascii_digit() && c != '.').next().unwrap_or("");
                if done {
                    self.sum = "0.".into();
                } else if !number.contains('.') {
                    self.sum += if number.is_empty() { "0." } else { "." };
                }
            }
            "÷" | "×" | "−" | "+" => {
                while self.sum.ends_with(['÷', '×', '−', '+', '-', '*', '/']) {
                    self.sum.pop();
                }
                if !self.sum.is_empty() || key == "−" {
                    self.sum += key;
                }
            }
            "^" | "²" | "!" | "%" if self.sum.is_empty() => {}
            _ => {
                if done && !matches!(key, "^" | "²" | "!" | "%") {
                    self.sum.clear();
                }
                self.sum += key;
            }
        }
    }
    fn turn_sign(&mut self) {
        let start = self.sum.rfind(|c: char| !c.is_ascii_digit() && c != '.').map_or(0, |i| i + self.sum[i..].chars().next().map_or(1, char::len_utf8));
        if start == self.sum.len() {
            return;
        }
        let before = &self.sum[..start];
        let alone = before.strip_suffix('−').or(before.strip_suffix('-')).filter(|b| b.is_empty() || b.ends_with(['(', '+', '−', '×', '÷', '^', '-', '*', '/']));
        self.sum = match alone {
            Some(b) => format!("{b}{}", &self.sum[start..]),
            None => format!("{before}−{}", &self.sum[start..]),
        };
    }
    fn equals(&mut self) {
        match self.result() {
            Some((v, answer, true)) => {
                let sum = self.sum.trim().to_string();
                let plain = format(v, true).replace('-', "−");
                if sum != plain && self.history.last().is_none_or(|l| l.sum != sum) {
                    self.history.push(Line { sum, answer });
                    let more = self.history.len().saturating_sub(KEEP);
                    self.history.drain(..more);
                }
                (self.answer, self.sum, self.done) = (v, plain, true);
            }
            _ if self.sum.trim().is_empty() => {}
            _ => (self.wrong, self.failed) = (self.wrong + 1, true),
        }
    }

    pub fn act(&mut self, d: Do) -> Vec<Effect> {
        if !matches!(d, Do::Settled(_) | Do::More | Do::Degrees | Do::Copy) {
            self.failed = false;
        }
        match d {
            Do::Open => self.open = true,
            Do::Toggle => self.open = !self.open,
            Do::Close => (self.open, self.back) = (false, None),
            Do::Type(t) => {
                // NOTE: After `=` a digit begins a new sum, and a sign goes on with the answer.
                let added = t.strip_prefix(self.sum.as_str()).filter(|_| self.done).map(String::from);
                self.sum = match added {
                    Some(a) if a.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '.' || c == '(') => a,
                    _ => t.replace('*', "×").replace('/', "÷").replace('-', "−").replace("sqrt", "√").replace("pi", "π"),
                };
                // NOTE: A slash is part of km/h.
                self.sum = self.sum.replace("km÷h", "km/h").replace("m÷s", "m/s");
                (self.done, self.back) = (false, None);
            }
            Do::Press(key) => self.press(key),
            Do::Recall(i) => {
                if let Some(l) = self.history.get(i) {
                    (self.sum, self.done, self.back) = (l.sum.clone(), false, Some(i));
                }
            }
            Do::Forget => (self.history, self.back) = (vec![], None),
            Do::Degrees => self.degrees = !self.degrees,
            Do::More => self.more = !self.more,
            Do::Copy => {
                if let Some((v, ..)) = self.result() {
                    self.copies += 1;
                    self.copied = Some(self.copies);
                    return vec![Effect::Copy(format(v, true)), Effect::In(1400, Do::Settled(self.copies))];
                }
            }
            Do::Settled(n) => {
                self.copied.take_if(|c| *c == n);
            }
        }
        vec![]
    }

    pub fn first(&self, k: &Key) -> Option<Do> {
        let last = self.history.len().checked_sub(1);
        Some(match k.sym {
            Sym::Return | Sym::KP_Enter => Do::Press("="),
            Sym::equal | Sym::KP_Equal if !k.ctrl => Do::Press("="),
            Sym::Escape if self.sum.is_empty() => Do::Close,
            Sym::Escape => Do::Press("C"),
            Sym::Up => Do::Recall(self.back.map_or(last, |b| Some(b.saturating_sub(1)))?),
            Sym::Down => Do::Recall(self.back.map(|b| (b + 1).min(last.unwrap_or(0)))?),
            Sym::BackSpace if self.done && !k.ctrl => Do::Press("⌫"),
            Sym::c if k.ctrl && k.shift => Do::Copy,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(keys: &str) -> Calculator {
        let mut c = Calculator::default();
        for k in keys.split(' ') {
            let key = ["C", "⌫", "=", "±", ".", "÷", "×", "−", "+", "%", "^", "sin(", "0", "1", "2", "3", "5", "7", "9"].into_iter().find(|x| *x == k).unwrap_or("( )");
            c.act(Do::Press(key));
        }
        c
    }
    fn shown(keys: &str) -> String {
        after(keys).result().map(|r| r.1).unwrap_or_default()
    }

    #[test]
    fn the_keys_do_what_they_say() {
        assert_eq!(shown("1 2 + 3 ="), "15");
        assert_eq!(shown("1 2 + × 3 ="), "36", "the last sign counts");
        assert_eq!(shown("5 = + 2 ="), "7", "it goes on with the answer");
        assert_eq!(shown("5 + 1 = 9"), "9", "a digit begins anew");
        assert_eq!(shown("1 . . 5 + . 5"), "2");
        assert_eq!(shown("9 ± + 5"), "-4");
        assert_eq!(after("7 ± ±").sum, "7");
        assert_eq!(after("9 − 5 ±").sum, "9−−5");
        assert_eq!(after("9 − 5 ± ±").sum, "9−5");
        assert_eq!(after("2 × ( 3 + 1 (").sum, "2×(3+1)");
        assert_eq!(after("2 + sin( ⌫").sum, "2+");
        assert_eq!(after("+ × % 7").sum, "7");
        assert_eq!(shown("2 0 0 + 1 0 % ="), "220");
    }

    #[test]
    fn remembers_what_was_asked() {
        let mut c = after("1 + 2 = × 5 =");
        assert_eq!(c.history, [Line { sum: "1+2".into(), answer: "3".into() }, Line { sum: "3×5".into(), answer: "15".into() }]);
        c.act(Do::Press("="));
        assert_eq!(c.history.len(), 2, "a number is no sum");
        c.act(Do::Recall(0));
        assert_eq!((c.sum.as_str(), c.back), ("1+2", Some(0)));
        c.act(Do::Close);
        assert_eq!(c.history.len(), 2);
    }

    #[test]
    fn typing_works_too() {
        let mut c = Calculator::default();
        c.act(Do::Type("12*3".into()));
        assert_eq!((c.sum.as_str(), c.result().unwrap().0), ("12×3", 36.0));
        c.act(Do::Press("="));
        c.act(Do::Type("364".into()));
        assert_eq!(c.sum, "4", "after = a digit begins anew");
        c.act(Do::Type("90 km/h to mph".into()));
        assert!(c.result().unwrap().1.starts_with("55.923"));
        c.act(Do::Type("1÷0".into()));
        c.act(Do::Press("="));
        assert_eq!((c.wrong, c.failed, c.sum.as_str()), (1, true, "1÷0"));
        c.act(Do::Press("⌫"));
        assert!(!c.failed);
    }
}
