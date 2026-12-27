//! GIFs from KLIPY or GIPHY, with the user's own key

use super::{News, cli};
use crate::act::Act;
use crate::emoji::Do;
use najm_core::config::Emoji as Settings;
use najm_core::paths;
use serde_json::Value;
use std::collections::VecDeque;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gif {
    pub id: String,
    pub title: String,
    /// A small one, to look at
    pub thumb: String,
    pub url: String,
    pub mp4: String,
    pub w: f32,
    pub h: f32,
}

fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
pub fn key(s: &Settings) -> &str {
    if s.gif_provider == "giphy" { s.giphy_key.trim() } else { s.klipy_key.trim() }
}
/// `from` is where the last answer ended
fn address(s: &Settings, query: &str, from: &str) -> String {
    let (q, k) = (encode(query), encode(key(s)));
    if s.gif_provider == "giphy" {
        let what = if q.is_empty() { format!("trending?api_key={k}") } else { format!("search?api_key={k}&q={q}") };
        let from = if from.is_empty() { "0" } else { from };
        return format!("https://api.giphy.com/v1/gifs/{what}&limit=36&offset={from}&rating={}", encode(&s.rating));
    }
    let filter = match s.rating.as_str() {
        "g" => "high",
        "pg" => "medium",
        "r" => "off",
        _ => "low",
    };
    let what = if q.is_empty() { format!("featured?key={k}") } else { format!("search?q={q}&key={k}") };
    let from = if from.is_empty() { String::new() } else { format!("&pos={}", encode(from)) };
    format!("https://api.klipy.com/v2/{what}&limit=36&media_filter=tinygif,gif,nanogif,mp4&contentfilter={filter}{from}")
}

fn read(v: &Value, giphy: bool, from: &str) -> (Vec<Gif>, String) {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let first = |all: &[&Value]| all.iter().map(|v| text(v)).find(|t| !t.is_empty()).unwrap_or_default();
    // sizes come as numbers from one and as words from the other
    let number = |v: &Value, or: f32| v.as_f64().map(|n| n as f32).or_else(|| v.as_str()?.parse().ok()).filter(|n| *n > 0.0).unwrap_or(or);
    let named = |t: String| if t.is_empty() { "GIF".into() } else { t };
    let whole = |v: &Value| match v {
        Value::Number(n) => n.to_string(),
        v => text(v),
    };
    let list = v[if giphy { "data" } else { "results" }].as_array().cloned().unwrap_or_default();
    let one = |g: &Value| {
        if giphy {
            let i = &g["images"];
            return Gif {
                id: whole(&g["id"]),
                title: named(text(&g["title"])),
                thumb: first(&[&i["fixed_width_downsampled"]["url"], &i["fixed_width"]["url"]]),
                url: first(&[&i["original"]["url"], &i["downsized"]["url"]]),
                mp4: first(&[&i["original"]["mp4"], &i["downsized_small"]["mp4"]]),
                w: number(&i["fixed_width"]["width"], 200.0),
                h: number(&i["fixed_width"]["height"], 150.0),
            };
        }
        let m = &g["media_formats"];
        let small = ["tinygif", "nanogif", "gif"].iter().map(|k| &m[*k]).find(|v| v.is_object()).unwrap_or(&Value::Null);
        Gif {
            id: whole(&g["id"]),
            title: named(first(&[&g["content_description"], &g["title"]])),
            thumb: text(&small["url"]),
            url: first(&[&m["gif"]["url"], &small["url"]]),
            mp4: first(&[&m["mp4"]["url"], &m["tinymp4"]["url"]]),
            w: number(&small["dims"][0], 200.0),
            h: number(&small["dims"][1], 150.0),
        }
    };
    let next = if giphy { (from.parse::<usize>().unwrap_or(0) + list.len()).to_string() } else { whole(&v["next"]) };
    (list.iter().map(one).filter(|g| !g.thumb.is_empty() && !g.url.is_empty()).collect(), if list.is_empty() { String::new() } else { next })
}

/// `turn` comes back with the answer, to tell it from older ones
pub fn search(s: Settings, query: String, from: String, turn: u32, news: News) {
    std::thread::spawn(move || {
        let answer = ask(&address(&s, &query, &from)).map(|v| read(&v, s.gif_provider == "giphy", &from));
        news.send(Act::Emoji(Do::Found(turn, answer)));
    });
}
fn ask(url: &str) -> Result<Value, String> {
    // The address has the key in it, and what stands in a command everybody on this computer can read
    let mut c = Command::new("curl");
    c.args(["-sL", "--max-time", "15", "-A", "najm", "-w", "\n%{http_code}", "-K", "-"]);
    let mut child = c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|_| "GIF search needs curl")?;
    if let Some(mut i) = child.stdin.take() {
        let _ = writeln!(i, "url = \"{url}\"");
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    let out = String::from_utf8_lossy(&out.stdout);
    let (body, code) = out.rsplit_once('\n').unwrap_or(("", "0"));
    match code.trim().parse::<u32>().unwrap_or(0) {
        200 => serde_json::from_str(body).map_err(|_| "Couldn't read the answer".into()),
        401 | 403 => Err("The API key was refused".into()),
        429 => Err("Too many searches this hour (the free key's limit)".into()),
        0 => Err("No connection".into()),
        code => Err(format!("The GIF service answered {code}")),
    }
}

fn cache() -> PathBuf {
    paths::cache().join("gif-thumbs")
}
/// Fetch the small ones, a few at a time. Those from days ago are thrown away.
pub fn thumbs(all: Vec<Gif>, news: News) {
    std::thread::spawn(move || {
        let dir = cache();
        let _ = std::fs::create_dir_all(&dir);
        for f in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let old = f.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e > Duration::from_secs(3 * 86_400)));
            if old {
                let _ = std::fs::remove_file(f.path());
            }
        }
        let queue = Arc::new(Mutex::new(VecDeque::from(all)));
        for _ in 0..5 {
            let (queue, news, dir) = (queue.clone(), news.clone(), dir.clone());
            std::thread::spawn(move || {
                while let Some(g) = queue.lock().ok().and_then(|mut q| q.pop_front()) {
                    let mut h = DefaultHasher::new();
                    g.thumb.hash(&mut h);
                    let to = dir.join(format!("{:016x}.gif", h.finish()));
                    if !to.is_file() {
                        let part = to.with_extension("part");
                        let fine = Command::new("curl").args(["-sfL", "--max-time", "20", "--max-filesize", "8000000", "-o"]).arg(&part).args(["--", &g.thumb]).status();
                        if !fine.is_ok_and(|s| s.success()) || std::fs::rename(&part, &to).is_err() {
                            continue;
                        }
                    }
                    if !news.send(Act::Emoji(Do::Thumb(g.id, to))) {
                        return;
                    }
                }
            });
        }
    });
}

/// Fetch one and make of it what is wanted; the CLI knows how
pub fn make(g: Gif, how: &'static str, news: News) {
    std::thread::spawn(move || {
        let title: String = g.title.chars().take(60).collect();
        let out = Command::new(cli::program()).args(["gif", how, &g.url, "--id", &g.id, "--mp4", &g.mp4, "--title", &title]).stdin(Stdio::null()).output();
        let answer = match out {
            Ok(o) if o.status.success() => Ok(String::from_utf8_lossy(&o.stdout).trim().replace(paths::home().to_string_lossy().as_ref(), "~")),
            Ok(o) => {
                let said = String::from_utf8_lossy(&o.stderr);
                let last = said.trim().lines().last().unwrap_or("That didn't work");
                Err(last.trim_start_matches("Error: ").to_string())
            }
            Err(e) => Err(e.to_string()),
        };
        news.send(Act::Emoji(Do::Made(how, answer)));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn asks_each_service_its_own_way() {
        let mut s = Settings { klipy_key: " k/1 ".into(), giphy_key: "g".into(), rating: "pg".into(), ..Settings::default() };
        assert_eq!(address(&s, "", ""), "https://api.klipy.com/v2/featured?key=k%2F1&limit=36&media_filter=tinygif,gif,nanogif,mp4&contentfilter=medium");
        assert!(address(&s, "a&b", "x").contains("search?q=a%26b&key=k%2F1") && address(&s, "a", "x").ends_with("&pos=x"));
        s.gif_provider = "giphy".into();
        assert_eq!(address(&s, "قطة", "36"), "https://api.giphy.com/v1/gifs/search?api_key=g&q=%D9%82%D8%B7%D8%A9&limit=36&offset=36&rating=pg");
    }

    #[test]
    fn understands_both_answers() {
        let klipy = json!({ "next": "abc", "results": [{ "id": 5, "content_description": "Cat", "media_formats": { "tinygif": { "url": "t", "dims": [220, 110] }, "gif": { "url": "u" }, "mp4": { "url": "m" } } }, { "id": 6, "media_formats": {} }] });
        let (all, next) = read(&klipy, false, "");
        assert_eq!((all.len(), next.as_str()), (1, "abc"));
        assert_eq!(all[0], Gif { id: "5".into(), title: "Cat".into(), thumb: "t".into(), url: "u".into(), mp4: "m".into(), w: 220.0, h: 110.0 });
        let giphy = json!({ "data": [{ "id": "x", "title": "", "images": { "fixed_width": { "url": "t", "width": "200", "height": "100" }, "original": { "url": "u" } } }] });
        let (all, next) = read(&giphy, true, "36");
        assert_eq!((all[0].title.as_str(), all[0].h, next.as_str()), ("GIF", 100.0, "37"));
        assert_eq!(read(&json!({}), true, "36").1, "");
    }
}
