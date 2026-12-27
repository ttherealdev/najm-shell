#[derive(Clone, Copy, Debug, Default)]
pub struct With {
    pub degrees: bool,
    pub answer: f64,
}

pub fn evaluate(src: &str) -> Option<f64> {
    evaluate_with(src, With::default())
}
pub fn evaluate_with(src: &str, with: With) -> Option<f64> {
    if src.len() > 300 {
        return None;
    }
    let mut p = Parser { all: tokens(src)?, at: 0, depth: 0, with };
    let v = p.sum()?;
    (p.at == p.all.len() && v.is_finite()).then_some(v)
}

// NOTE: What a sum that is still being typed comes to: `12+(3*` is 15 so far.
pub fn so_far(src: &str, with: With) -> Option<f64> {
    let mut s = src.trim_end().to_string();
    loop {
        let open = s.matches('(').count().saturating_sub(s.matches(')').count());
        if let Some(v) = evaluate_with(&(s.clone() + &")".repeat(open)), with) {
            return Some(v);
        }
        let last = s.pop()?;
        if last.is_ascii_digit() || last == ')' {
            return None;
        }
    }
}

const UNITS: &[(&str, &[(&str, f64)])] = &[
    ("length", &[("mm", 0.001), ("cm", 0.01), ("m", 1.0), ("km", 1000.0), ("in inch inches", 0.0254), ("ft foot feet", 0.3048), ("yd yard yards", 0.9144), ("mi mile miles", 1609.344)]),
    ("weight", &[("mg", 1e-6), ("g gram grams", 0.001), ("kg kilo kilos", 1.0), ("t ton tons", 1000.0), ("oz", 0.028349523125), ("lb lbs pound pounds", 0.45359237)]),
    ("time", &[("ms", 0.001), ("s sec second seconds", 1.0), ("min minute minutes", 60.0), ("h hour hours", 3600.0), ("d day days", 86_400.0), ("week weeks", 604_800.0), ("year years", 31_557_600.0)]),
    ("speed", &[("m/s mps", 1.0), ("km/h kmh kph", 1.0 / 3.6), ("mph", 0.44704), ("knot knots kn", 1852.0 / 3600.0)]),
    ("volume", &[("ml", 0.001), ("cl", 0.01), ("l liter liters litre litres", 1.0), ("gal gallon gallons", 3.785411784), ("cup cups", 0.2365882365), ("tbsp", 0.01478676478), ("tsp", 0.00492892159)]),
    ("data", &[("b byte bytes", 1.0), ("kb", 1e3), ("mb", 1e6), ("gb", 1e9), ("tb", 1e12), ("kib", 1024.0), ("mib", 1_048_576.0), ("gib", 1_073_741_824.0), ("tib", 1_099_511_627_776.0)]),
    ("area", &[("m2", 1.0), ("km2", 1e6), ("ha hectare hectares", 1e4), ("acre acres", 4046.8564224), ("ft2", 0.09290304)]),
];
fn unit(name: &str) -> Option<(&'static str, f64)> {
    UNITS.iter().find_map(|(kind, all)| all.iter().find(|u| u.0.split(' ').any(|n| n == name)).map(|u| (*kind, u.1)))
}
// NOTE: `5 miles to km`, `100 f in c`: the number, and the unit it is in now.
pub fn convert(src: &str) -> Option<(f64, String)> {
    let low = src.trim().trim_start_matches('=').to_lowercase().replace('°', "").replace('→', " to ");
    let (left, to) = [" to ", " in ", " as "].iter().find_map(|w| low.rsplit_once(w))?;
    let (left, to) = (left.trim(), to.trim());
    let from = left.rsplit(|c: char| c.is_ascii_digit() && !left.ends_with(['2'])).next().map(str::trim).filter(|u| !u.is_empty() && !u.contains(['(', ')', '+', '*']))?;
    let from = from.split_whitespace().next_back()?;
    let v = evaluate(left.strip_suffix(from)?)?;
    let kelvin = |v: f64, u: &str| match u {
        "c" | "celsius" => Some(v + 273.15),
        "f" | "fahrenheit" => Some((v - 32.0) * 5.0 / 9.0 + 273.15),
        "k" | "kelvin" => Some(v),
        _ => None,
    };
    if let Some(k) = kelvin(v, from) {
        return match to {
            "c" | "celsius" => Some((k - 273.15, "°C".into())),
            "f" | "fahrenheit" => Some(((k - 273.15) * 9.0 / 5.0 + 32.0, "°F".into())),
            "k" | "kelvin" => Some((k, "K".into())),
            _ => None,
        };
    }
    let ((a, x), (b, y)) = (unit(from)?, unit(to)?);
    (a == b).then(|| (v * x / y, to.to_string()))
}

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
    let s: Vec<char> = src.replace('×', "*").replace('÷', "/").replace('−', "-").replace('²', "^2").replace("**", "^").chars().collect();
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
        } else if "+-*/%^!(),√".contains(c) {
            out.push(Token::Sign(c));
            i += 1;
        } else {
            return None;
        }
    }
    Some(out)
}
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
fn call(name: &str, a: &[f64], degrees: bool) -> Option<f64> {
    let x = *a.first()?;
    if degrees {
        // NOTE: Exact where it has to be: tan 90° has no value, and sin 180° is no 0.0000000001.
        let turn = x.rem_euclid(360.0);
        match (name, turn) {
            ("sin", t) if t == 0.0 || t == 180.0 => return Some(0.0),
            ("cos", t) if t == 90.0 || t == 270.0 => return Some(0.0),
            ("tan", t) if t == 90.0 || t == 270.0 => return None,
            ("tan", t) if t == 0.0 || t == 180.0 => return Some(0.0),
            ("sin" | "cos" | "tan", _) => return call(name, &[x.to_radians()], false),
            ("asin" | "acos" | "atan", _) => return call(name, a, false).map(f64::to_degrees),
            _ => {}
        }
    }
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
    with: With,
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
        let mut v = self.product()?.0;
        loop {
            // NOTE: 200 + 10% is 220, as on any calculator: the percent are of what stands before.
            let of = |(part, percent): (f64, bool)| if percent { v * part } else { part };
            if self.take('+') {
                v += of(self.product()?);
            } else if self.take('-') {
                v -= of(self.product()?);
            } else {
                return Some(v);
            }
        }
    }
    fn product(&mut self) -> Option<(f64, bool)> {
        let mut v = self.signed()?;
        let mut percent = false;
        for step in 0.. {
            if self.next_is('%') && !self.starts_a_number(self.at + 1) {
                self.at += 1;
                (v, percent) = (v / 100.0, step == 0);
                continue;
            }
            if self.take('*') {
                v *= self.signed()?;
            } else if self.take('/') {
                v /= self.signed()?;
            } else if self.take('%') {
                v %= self.signed()?;
            } else if self.goes_on() {
                v *= self.signed()?;
            } else {
                return Some((v, percent));
            }
            percent = false;
        }
        None
    }
    fn starts_a_number(&self, at: usize) -> bool {
        matches!(self.all.get(at), Some(Token::Number(_) | Token::Name(_) | Token::Sign('(' | '√')))
    }
    fn goes_on(&self) -> bool {
        match self.all.get(self.at) {
            Some(Token::Sign('(' | '√') | Token::Name(_)) => true,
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
            Token::Sign('√') => {
                self.depth += 1;
                let v = if self.depth > 100 { None } else { self.primary() };
                self.depth -= 1;
                v.map(f64::sqrt)
            }
            Token::Name(n) if n == "ans" => Some(self.with.answer),
            Token::Name(n) => {
                if constant(&n).is_none() && self.take('(') {
                    let mut args = vec![self.sum()?];
                    while self.take(',') {
                        args.push(self.sum()?);
                    }
                    return if self.take(')') { call(&n, &args, self.with.degrees) } else { None };
                }
                constant(&n)
            }
            Token::Sign(_) => None,
        }
    }
}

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
    fn percent_as_on_a_calculator() {
        for (src, want) in [("200+10%", "220"), ("200-10%", "180"), ("50%", "0.5"), ("200*10%", "20"), ("10%*200", "20"), ("100+50%+10", "160"), ("(5+5)%", "0.1"), ("7%4", "3"), ("100+2*10%", "100.2")] {
            assert_eq!(evaluate(src).map(|v| format(v, false)).as_deref(), Some(want), "{src}");
        }
    }

    #[test]
    fn degrees_roots_and_the_last_answer() {
        let with = With { degrees: true, answer: 7.0 };
        for (src, want) in [("sin(30)", "0.5"), ("sin(180)", "0"), ("cos(90)", "0"), ("atan(1)", "45"), ("√16+1", "5"), ("2√9", "6"), ("√(9+16)", "5"), ("3²", "9"), ("ans*2", "14"), ("5−3", "2")] {
            assert_eq!(evaluate_with(src, with).map(|v| format(v, false)).as_deref(), Some(want), "{src}");
        }
        assert_eq!(evaluate_with("tan(90)", with), None);
        assert_eq!(evaluate("√".repeat(200).as_str()), None);
    }

    #[test]
    fn knows_the_sum_so_far() {
        let far = |s: &str| so_far(s, With::default());
        assert_eq!([far("12+"), far("12+(3*"), far("2*(3+4"), far("sqrt(16"), far("5*-")], [Some(12.0), Some(15.0), Some(14.0), Some(4.0), Some(5.0)]);
        assert_eq!([far(""), far("1/0"), far("("), far("foo(2)")], [None; 4]);
    }

    #[test]
    fn converts() {
        let c = |s: &str| convert(s).map(|(v, u)| format!("{} {u}", format(v, false)));
        assert_eq!(c("5 miles to km").as_deref(), Some("8.04672 km"));
        assert_eq!(c("100f in c").as_deref(), Some("37.7777777778 °C"));
        assert_eq!(c("2*3 ft in cm").as_deref(), Some("182.88 cm"));
        assert_eq!(c("90 km/h to m/s").as_deref(), Some("25 m/s"));
        assert_eq!(c("1.5 gb to mb").as_deref(), Some("1 500 mb"));
        assert_eq!(c("3 m2 to ft2").as_deref(), Some("32.2917312501 ft2"));
        for bad in ["5 km to kg", "km to m", "send mail to me", "5 to 6", "", "to", "5 foo to bar"] {
            assert_eq!(c(bad), None, "{bad}");
        }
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
