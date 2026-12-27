//! Every emoji, its names and its skin tones: emojibase (MIT), trimmed into assets/emoji/emoji.json

use super::News;
use crate::act::Act;
use serde::Deserialize;
use std::sync::Arc;

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Emoji {
    #[serde(rename = "e")]
    pub sign: String,
    #[serde(rename = "n")]
    pub name: String,
    /// Smileys, people, animals…
    #[serde(rename = "g")]
    pub group: u32,
    /// Words people look for it with
    #[serde(rename = "t", default)]
    pub tags: String,
    #[serde(rename = "c", default)]
    pub codes: Vec<String>,
    /// The five skin tones, light to dark
    #[serde(rename = "s", default)]
    pub tones: Vec<String>,
}
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Emojis {
    pub list: Vec<Emoji>,
}

pub fn load(news: News) {
    std::thread::spawn(move || {
        let file = najm_core::paths::shell_dir().join("assets/emoji/emoji.json");
        let all = std::fs::read(file).ok().and_then(|t| serde_json::from_slice::<Emojis>(&t).ok()).unwrap_or_default();
        news.send(Act::Emojis(Arc::new(all)));
    });
}

impl Emoji {
    /// `skin` is 0 for yellow, then 1 to 5
    pub fn glyph(&self, skin: u32) -> &str {
        (skin as usize).checked_sub(1).and_then(|i| self.tones.get(i)).unwrap_or(&self.sign)
    }
    fn score(&self, word: &str) -> u32 {
        let name = self.name.to_lowercase();
        let all = format!(" {name} {}", self.tags.to_lowercase());
        if name == word {
            6
        } else if name.starts_with(word) {
            5
        } else if name.split([' ', ':', '-']).any(|w| w.starts_with(word)) {
            4
        } else if all.contains(&format!(" {word}")) {
            3
        } else if all.contains(word) {
            2
        } else {
            0
        }
    }
}
impl Emojis {
    /// The best ones for these words; every word has to fit
    pub fn find(&self, text: &str, limit: usize) -> Vec<&Emoji> {
        self.find_numbers(text, limit).into_iter().map(|i| &self.list[i]).collect()
    }
    pub fn find_numbers(&self, text: &str, limit: usize) -> Vec<usize> {
        let text = text.to_lowercase();
        let words: Vec<&str> = text.trim_matches(':').split_whitespace().collect();
        if words.is_empty() {
            return vec![];
        }
        let sum = |e: &Emoji| words.iter().map(|w| Some(e.score(w)).filter(|s| *s > 0)).sum::<Option<u32>>();
        let mut hits: Vec<_> = self.list.iter().enumerate().filter_map(|(i, e)| Some((sum(e)?, i))).collect();
        hits.sort_by_key(|h| std::cmp::Reverse(h.0));
        hits.into_iter().take(limit).map(|h| h.1).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_by_name_and_by_word() {
        let e = |sign: &str, name: &str, tags: &str| Emoji { sign: sign.into(), name: name.into(), tags: tags.into(), ..Default::default() };
        let all = Emojis { list: vec![e("😺", "grinning cat", "smile pet"), e("🐱", "cat face", "pet"), e("🐈", "cat", "pet"), e("🐕", "dog", "pet")] };
        let find = |q| all.find(q, 9).iter().map(|e| e.sign.clone()).collect::<Vec<_>>();
        assert_eq!(find("cat"), ["🐈", "🐱", "😺"]);
        assert_eq!(find("cat smile"), ["😺"]);
        assert_eq!(find("pet").len(), 4);
        assert!(find(" ").is_empty());
        let hand = Emoji { sign: "👋".into(), tones: vec!["👋🏻".into(), "👋🏼".into()], ..Default::default() };
        assert_eq!([hand.glyph(0), hand.glyph(2), hand.glyph(5)], ["👋", "👋🏼", "👋"]);
    }
}
