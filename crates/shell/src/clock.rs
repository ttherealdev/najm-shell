use jiff::{Zoned, fmt::strtime};

pub fn format(t: &Zoned, pattern: &str) -> String {
    let twelve = pattern.to_lowercase().contains("ap");
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(c) = rest.chars().next() {
        if c == '\'' {
            let quoted = &rest[1..];
            let end = quoted.find('\'').unwrap_or(quoted.len());
            out.push_str(&quoted[..end]);
            rest = quoted.get(end + 1..).unwrap_or("");
            continue;
        }
        let run = (rest.len() - rest.trim_start_matches(c).len()) / c.len_utf8();
        let code = match (c, run) {
            ('d', 1) => "%-d",
            ('d', 2) => "%d",
            ('d', 3) => "%a",
            ('d', _) => "%A",
            ('M', 1) => "%-m",
            ('M', 2) => "%m",
            ('M', 3) => "%b",
            ('M', _) => "%B",
            ('y', 2) => "%y",
            ('y', _) => "%Y",
            ('h', 1) if twelve => "%-I",
            ('h', _) if twelve => "%I",
            ('h' | 'H', 1) => "%-H",
            ('h' | 'H', _) => "%H",
            ('m', 1) => "%-M",
            ('m', _) => "%M",
            ('s', 1) => "%-S",
            ('s', _) => "%S",
            _ => "",
        };
        if let Some(ap) = rest.get(..2).filter(|s| s.eq_ignore_ascii_case("ap")) {
            let half = if t.hour() < 12 { "am" } else { "pm" };
            out.push_str(&if ap == "AP" {
                half.to_uppercase()
            } else {
                half.to_string()
            });
            rest = &rest[2..];
            continue;
        }
        if code.is_empty() {
            out.extend(std::iter::repeat_n(c, run));
        } else {
            out.push_str(&strtime::format(code, t).unwrap_or_default());
        }
        rest = &rest[run * c.len_utf8()..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn like_qt() {
        let t: Zoned = "2026-12-06T14:05:09[UTC]".parse().unwrap();
        for (pattern, want) in [
            ("h:mm AP", "2:05 PM"),
            ("HH:mm:ss", "14:05:09"),
            ("ddd d MMM", "Sun 6 Dec"),
            ("dddd, d MMMM yyyy", "Sunday, 6 December 2026"),
            ("d.M.yy 'at' h", "6.12.26 at 14"),
        ] {
            assert_eq!(format(&t, pattern), want);
        }
    }

    #[test]
    fn other_signs_stay_as_they_are() {
        let t: Zoned = "2026-12-27T06:51[America/New_York]".parse().unwrap();
        assert_eq!(format(&t, "h:mm AP  ·  dddd"), "6:51 AM  ·  Sunday");
        assert_eq!(format(&t, "d··M → yyyy"), "27··12 → 2026");
    }
}
