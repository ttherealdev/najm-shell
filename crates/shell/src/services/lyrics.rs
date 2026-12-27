//! The words of a song, from lrclib.net: a free library anyone can add to

use super::News;
use crate::act::Act;
use crate::player::Do;
use serde::Deserialize;
use std::process::{Command, Stdio};

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// When it is sung, in seconds; nothing if nobody has written that down
    pub at: Option<f64>,
    pub text: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Lyrics {
    #[default]
    Nothing,
    Loading,
    /// They couldn't be asked for
    Unreachable,
    Unknown,
    Instrumental,
    Words(Vec<Line>),
}
impl Lyrics {
    pub fn timed(&self) -> Option<&[Line]> {
        match self {
            Self::Words(l) if l.first().is_some_and(|l| l.at.is_some()) => Some(l),
            _ => None,
        }
    }
    /// The line that is sung at this second
    pub fn index(&self, now: f64) -> Option<usize> {
        self.timed()?.partition_point(|l| l.at.is_some_and(|at| at <= now)).checked_sub(1)
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Hit {
    duration: Option<f64>,
    instrumental: Option<bool>,
    plain_lyrics: Option<String>,
    synced_lyrics: Option<String>,
}

/// Titles come with "(Official Video)" and the like, and browsers put the artist in front of them
fn clean(title: &str, artist: &str, browser: bool) -> (String, String) {
    // What says nothing about the song. "(live)" does: it is another recording.
    const NOISE: [&str; 15] =
        ["official", "video", "audio", "lyric", "visualiser", "visualizer", "mv", "m/v", "hd", "hq", "4k", "remaster", "explicit", "clip", "color coded"];
    let mut t = String::new();
    let mut rest = title;
    while let Some(open) = rest.find(['(', '[', '【']) {
        let Some(close) = rest[open..].find([')', ']', '】']).map(|c| c + open) else { break };
        let end = close + rest[close..].chars().next().map_or(1, char::len_utf8);
        let inside = rest[open..close].to_lowercase();
        t.push_str(&rest[..open]);
        if !NOISE.iter().any(|n| inside.contains(n)) {
            t.push_str(&rest[open..end]);
        }
        rest = &rest[end..];
    }
    t.push_str(rest);
    let cut = |s: &str, at: &[&str]| {
        let low = s.to_lowercase();
        // where it has as many bytes as its small letters, the places are the same
        let end = (low.len() == s.len()).then(|| at.iter().filter_map(|a| low.find(a)).min()).flatten().unwrap_or(s.len());
        s[..end].trim().to_string()
    };
    let mut t = cut(&t, &["|", "｜", " ft.", " ft ", " feat.", " feat "]);
    let mut a = cut(artist, &[" - topic", "vevo", " official"]);
    if browser && let Some((who, what)) = [" - ", " – ", " — "].iter().find_map(|d| t.split_once(d)) {
        (a, t) = (who.trim().into(), what.trim().into());
    }
    (t, a)
}

fn parse(text: &str) -> Vec<Line> {
    let mut out = vec![];
    for raw in text.lines() {
        let (mut rest, mut times) = (raw.trim(), vec![]);
        while let Some((tag, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            let at = tag.split_once(':').and_then(|(m, s)| Some(m.parse::<f64>().ok()? * 60.0 + s.parse::<f64>().ok()?));
            times.extend(at);
            rest = after.trim_start();
        }
        out.extend(times.into_iter().map(|at| Line { at: Some(at), text: rest.trim().into() }));
    }
    out.sort_by(|a, b| a.at.unwrap_or(0.0).total_cmp(&b.at.unwrap_or(0.0)));
    out
}

/// The recording that is as long as this one; timed words before plain ones
fn pick(all: &[Hit], length: f64) -> Option<Lyrics> {
    let some = |s: &Option<String>| s.as_ref().is_some_and(|s| !s.trim().is_empty());
    let usable: Vec<&Hit> = all.iter().filter(|h| some(&h.synced_lyrics) || some(&h.plain_lyrics) || h.instrumental == Some(true)).collect();
    let off = |h: &Hit| (h.duration.unwrap_or(0.0) - length).abs();
    let mut close: Vec<&Hit> = usable.iter().copied().filter(|h| length <= 0.0 || off(h) <= 20.0).collect();
    if close.is_empty() {
        close = usable.into_iter().take(3).collect();
    }
    close.sort_by(|a, b| {
        let by_length = if length > 0.0 { off(a).total_cmp(&off(b)) } else { std::cmp::Ordering::Equal };
        some(&b.synced_lyrics).cmp(&some(&a.synced_lyrics)).then(by_length)
    });
    let best = close.first()?;
    if best.instrumental == Some(true) {
        return Some(Lyrics::Instrumental);
    }
    if let Some(l) = best.synced_lyrics.as_deref().map(parse).filter(|l| !l.is_empty()) {
        return Some(Lyrics::Words(l));
    }
    let plain = best.plain_lyrics.as_deref()?;
    Some(Lyrics::Words(plain.lines().map(|l| Line { at: None, text: l.into() }).collect()))
}

fn search(words: &[(&str, &str)]) -> Option<Vec<Hit>> {
    let mut c = Command::new("curl");
    c.args(["-sfG", "--max-time", "12", "-A", "najm", "https://lrclib.net/api/search"]);
    for (k, v) in words {
        c.arg("--data-urlencode").arg(format!("{k}={v}"));
    }
    let out = c.stdin(Stdio::null()).stderr(Stdio::null()).output().ok().filter(|o| o.status.success())?;
    serde_json::from_slice(&out.stdout).ok()
}

/// `key` comes back with the answer: by then another song may be on
pub fn find(key: String, title: String, artist: String, browser: bool, length: f64, news: News) {
    std::thread::spawn(move || {
        let (t, a) = clean(&title, &artist, browser);
        let mut words = vec![("track_name", t.as_str())];
        if !a.is_empty() {
            words.push(("artist_name", &a));
        }
        let first = search(&words);
        let found = first.as_deref().and_then(|l| pick(l, length));
        let all = format!("{a} {t}");
        let lyrics = match (first, found) {
            (_, Some(l)) => l,
            (None, _) => Lyrics::Unreachable,
            _ => search(&[("q", all.trim())]).map_or(Lyrics::Unreachable, |l| pick(&l, length).unwrap_or(Lyrics::Unknown)),
        };
        news.send(Act::Player(Do::Lyrics(key, lyrics)));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_noise_off_titles() {
        let c = |t, a, b| clean(t, a, b);
        assert_eq!(c("Rick Astley - Never Gonna Give You Up (Official Video)", "RickAstleyVEVO", true), ("Never Gonna Give You Up".into(), "Rick Astley".into()));
        assert_eq!(c("Blue (Da Ba Dee) [HD]", "Eiffel 65 - Topic", false), ("Blue (Da Ba Dee)".into(), "Eiffel 65".into()));
        assert_eq!(c("Song ft. Somebody | Album", "X", false).0, "Song");
        assert_eq!(c("أغنية", "فيروز", false), ("أغنية".into(), "فيروز".into()));
    }
    #[test]
    fn reads_times() {
        let l = Lyrics::Words(parse("[ar:Somebody]\n[00:12.50]One\n[00:20.00][00:05.00]Again\n\nno time"));
        assert_eq!(l.timed().unwrap().iter().map(|l| (l.at.unwrap(), l.text.as_str())).collect::<Vec<_>>(), [(5.0, "Again"), (12.5, "One"), (20.0, "Again")]);
        assert_eq!([l.index(1.0), l.index(5.0), l.index(13.0), l.index(99.0)], [None, Some(0), Some(1), Some(2)]);
    }
    #[test]
    fn prefers_the_same_recording_with_times() {
        let hit = |duration: f64, synced: Option<&str>| Hit { duration: Some(duration), plain_lyrics: Some("plain".into()), synced_lyrics: synced.map(String::from), ..Default::default() };
        let all = [hit(200.0, None), hit(500.0, Some("[00:01.00]far")), hit(210.0, Some("[00:01.00]near"))];
        assert!(matches!(pick(&all, 201.0), Some(Lyrics::Words(l)) if l[0].text == "near"));
        assert!(matches!(pick(&all[..1], 201.0), Some(Lyrics::Words(l)) if l[0].at.is_none()));
        assert_eq!(pick(&[], 0.0), None);
    }
}
