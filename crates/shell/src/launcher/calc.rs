//! The calculator in the launcher: `2^10/3`, `sqrt(2)`, `5!`, `(1+2)3`

/// What it comes to, if it is maths
pub fn evaluate(src: &str) -> Option<f64> {
    if src.len() > 300 {
        return None;
    }
    let mut p = Parser { all: tokens(src)?, at: 0, depth: 0 };
    let v = p.sum()?;
    (p.at == p.all.len() && v.is_finite()).then_some(v)
}

/// Is somebody calculating? "7" and "vim 9" aren't sums. A "=" in front says so in any case.
pub fn asked(query: &str) -> Option<f64> {
    let q = query.trim();
    let (forced, src) = q.strip_prefix('=').map_or((false, q), |s| (true, s));
    if !(src.contains(|c: char| c.is_ascii_digit()) || src.contains("pi") || src.contains("tau")) {
        return None;
    }
    let body = src.trim_start();
    let body = body.strip_prefix('-').unwrap_or(body);
    (forced || body.contains(['-', '+', '*', '/', '^', '%', '×', '÷', '!', '('])).then(|| evaluate(src)).flatten()
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(f64),
    Name(String),
    Sign(char),
}

fn tokens(src: &str) -> Option<Vec<Token>> {
    let s: Vec<char> = src.replace('×', "*").replace('÷', "/").replace("**", "^").chars().collect();
    let digit = |i: usize| s.get(i).is_some_and(char::is_ascii_digit);
    let mut out = vec![];
    let mut i = 0;
    while let Some(&c) = s.get(i) {
        if c.is_whitespace() {
            i += 1;
        } else if digit(i) || c == '.' && digit(i + 1) {
            let mut n = String::new();
            while digit(i) || s.get(i) == Some(&'.') && !n.contains('.') || s.get(i) == Some(&',') && thousands(&s, i) {
                if s[i] != ',' {
                    n.push(s[i]);
                }
                i += 1;
            }
            // 2e3 is a number, 2e is two times e
            if matches!(s.get(i), Some('e' | 'E')) {
                let sign = matches!(s.get(i + 1), Some('+' | '-')) as usize;
                if digit(i + 1 + sign) {
                    n.extend(&s[i..=i + sign]);
                    i += 1 + sign;
                    while digit(i) {
                        n.push(s[i]);
                        i += 1;
                    }
                }
            }
            out.push(Token::Number(n.parse().ok()?));
        } else if c.is_ascii_alphabetic() || c == 'π' {
            let start = i;
            while s.get(i).is_some_and(|c| c.is_ascii_alphanumeric() || *c == 'π') {
                i += 1;
            }
            out.push(Token::Name(s[start..i].iter().collect::<String>().to_lowercase()));
        } else if "+-*/%^!(),".contains(c) {
            out.push(Token::Sign(c));
            i += 1;
        } else {
            return None;
        }
    }
    Some(out)
}
/// The comma at `i` has exactly three digits behind it: 1,000
fn thousands(s: &[char], i: usize) -> bool {
    (1..4).all(|k| s.get(i + k).is_some_and(char::is_ascii_digit)) && !s.get(i + 4).is_some_and(|c| c.is_ascii_alphanumeric())
}

fn constant(name: &str) -> Option<f64> {
    use std::f64::consts::{E, PI, TAU};
    Some(match name {
        "pi" | "π" => PI,
        "tau" => TAU,
        "e" => E,
        "phi" => (1.0 + 5f64.sqrt()) / 2.0,
        _ => return None,
    })
}
fn call(name: &str, a: &[f64]) -> Option<f64> {
    let x = *a.first()?;
    Some(match name {
        "sqrt" => x.sqrt(),
        "cbrt" => x.cbrt(),
        "abs" => x.abs(),
        "exp" => x.exp(),
        "ln" => x.ln(),
        "log" | "log10" => x.log10(),
        "log2" => x.log2(),
        "sin" => x.sin(),
        "cos" => x.cos(),
        "tan" => x.tan(),
        "asin" => x.asin(),
        "acos" => x.acos(),
        "atan" => x.atan(),
        "sinh" => x.sinh(),
        "cosh" => x.cosh(),
        "tanh" => x.tanh(),
        "round" => (x + 0.5).floor(),
        "floor" => x.floor(),
        "ceil" => x.ceil(),
        "min" => a.iter().copied().fold(f64::INFINITY, f64::min),
        "max" => a.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        "pow" => x.powf(*a.get(1)?),
        "hypot" => a.iter().map(|v| v * v).sum::<f64>().sqrt(),
        _ => return None,
    })
}
fn factorial(n: f64) -> Option<f64> {
    (n >= 0.0 && n.fract() == 0.0 && n <= 170.0).then(|| (2..=n as u32).map(f64::from).product())
}

struct Parser {
    all: Vec<Token>,
    at: usize,
    depth: u32,
}
impl Parser {
    fn next_is(&self, c: char) -> bool {
        self.all.get(self.at) == Some(&Token::Sign(c))
    }
    fn take(&mut self, c: char) -> bool {
        let yes = self.next_is(c);
        self.at += yes as usize;
        yes
    }
    fn sum(&mut self) -> Option<f64> {
        let mut v = self.product()?;
        loop {
            if self.take('+') {
                v += self.product()?;
            } else if self.take('-') {
                v -= self.product()?;
            } else {
                return Some(v);
            }
        }
    }
    fn product(&mut self) -> Option<f64> {
        let mut v = self.signed()?;
        loop {
            if self.take('*') {
                v *= self.signed()?;
            } else if self.take('/') {
                v /= self.signed()?;
            } else if self.take('%') {
                v %= self.signed()?;
            } else if self.goes_on() {
                v *= self.signed()?;
            } else {
                return Some(v);
            }
        }
    }
    /// 2(3), 2pi and (1)(2) mean "times"
    fn goes_on(&self) -> bool {
        match self.all.get(self.at) {
            Some(Token::Sign('(') | Token::Name(_)) => true,
            Some(Token::Number(_)) => self.all.get(self.at.wrapping_sub(1)) == Some(&Token::Sign(')')),
            _ => false,
        }
    }
    fn signed(&mut self) -> Option<f64> {
        self.depth += 1;
        if self.depth > 100 {
            return None;
        }
        let v = if self.take('-') {
            self.signed().map(|v| -v)
        } else if self.take('+') {
            self.signed()
        } else {
            self.power()
        };
        self.depth -= 1;
        v
    }
    fn power(&mut self) -> Option<f64> {
        let mut base = self.primary()?;
        while self.take('!') {
            base = factorial(base)?;
        }
        if self.take('^') { Some(base.powf(self.signed()?)) } else { Some(base) }
    }
    fn primary(&mut self) -> Option<f64> {
        let t = self.all.get(self.at)?.clone();
        self.at += 1;
        match t {
            Token::Number(v) => Some(v),
            Token::Sign('(') => {
                let v = self.sum()?;
                self.take(')').then_some(v)
            }
            Token::Name(n) => {
                if constant(&n).is_none() && self.take('(') {
                    let mut args = vec![self.sum()?];
                    while self.take(',') {
                        args.push(self.sum()?);
                    }
                    return if self.take(')') { call(&n, &args) } else { None };
                }
                constant(&n)
            }
            Token::Sign(_) => None,
        }
    }
}

/// Twelve digits at most. `plain` is for pasting: no spaces between thousands.
pub fn format(v: f64, plain: bool) -> String {
    let r: f64 = format!("{v:.11e}").parse().unwrap_or(v);
    if r.abs() >= 1e15 || r != 0.0 && r.abs() < 1e-6 {
        let s = format!("{r:.6e}");
        let (digits, power) = s.split_once('e').unwrap_or((&s, "0"));
        let digits = if digits.contains('.') { digits.trim_end_matches('0').trim_end_matches('.') } else { digits };
        return format!("{digits}e{}{power}", if power.starts_with('-') { "" } else { "+" });
    }
    let s = if r == 0.0 { "0".into() } else { r.to_string() };
    if plain {
        return s;
    }
    let (whole, rest) = s.split_once('.').map_or((s.as_str(), None), |(w, r)| (w, Some(r)));
    let (sign, digits) = whole.strip_prefix('-').map_or(("", whole), |d| ("-", d));
    let mut out = String::from(sign);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(c);
    }
    out + &rest.map_or(String::new(), |r| format!(".{r}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates() {
        for (src, want) in [
            ("2^10/4", "256"),
            ("-2^2", "-4"),
            ("2^-1", "0.5"),
            ("2^3^2", "512"),
            ("5!", "120"),
            ("2(3+4)", "14"),
            ("(1+2)3", "9"),
            ("2pi", "6.28318530718"),
            ("0.1+0.2", "0.3"),
            ("1,000 × 3 ÷ 2", "1 500"),
            ("max(3, sqrt(16), 2)", "4"),
            ("hypot(3,4)", "5"),
            ("1234567.891*1", "1 234 567.891"),
            ("2e3+1", "2 001"),
            ("7 % 4", "3"),
            ("2**0.5", "1.41421356237"),
            ("20!", "2.432902e+18"),
            ("1/3000000000", "3.333333e-10"),
        ] {
            assert_eq!(evaluate(src).map(|v| format(v, false)).as_deref(), Some(want), "{src}");
        }
        assert_eq!(format(-1234567.5, false), "-1 234 567.5");
        assert_eq!(format(1500.0, true), "1500");
    }

    #[test]
    fn says_nothing_about_nonsense() {
        for src in ["", "2+", "(2", "2)", "foo(2)", "1/0", "sqrt(-1)", "200!", "2 $ 3", "1.2.3", "2 3"] {
            assert_eq!(evaluate(src), None, "{src}");
        }
        assert_eq!(evaluate(&"(".repeat(290)), None);
        assert_eq!(evaluate(&"-".repeat(290)), None);
    }

    #[test]
    fn knows_a_sum_from_a_name() {
        assert_eq!(asked("7"), None);
        assert_eq!(asked("-7"), None);
        assert_eq!(asked("=7"), Some(7.0));
        assert_eq!(asked("gimp-2"), None);
        assert_eq!(asked("3*4"), Some(12.0));
        assert_eq!(asked("firefox"), None);
    }
}
