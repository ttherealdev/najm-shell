use anyhow::{Context, Result};
use nucleo_matcher::pattern::{AtomKind, CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};
use serde_json::{Value, json};
use std::io::Read;

pub fn run(query: &str, limit: usize, json_in: bool) -> Result<()> {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input)?;
    let items: Vec<String> = if json_in {
        serde_json::from_str(&input).context("stdin is not a JSON array of strings")?
    } else {
        input.lines().map(str::to_owned).collect()
    };
    let hits = rank(query, &items, limit);
    let out: Vec<Value> = hits.into_iter().map(|(i, s)| json!({ "i": i, "score": s })).collect();
    println!("{}", Value::Array(out));
    Ok(())
}

pub fn rank(query: &str, items: &[String], limit: usize) -> Vec<(usize, u32)> {
    let mut matcher = Matcher::new(Config::DEFAULT);
    let pattern = Pattern::new(query, CaseMatching::Ignore, Normalization::Smart, AtomKind::Fuzzy);
    let mut buf = Vec::new();
    let mut hits: Vec<(usize, u32)> =
        items.iter().enumerate().filter_map(|(i, s)| pattern.score(Utf32Str::new(s, &mut buf), &mut matcher).map(|sc| (i, sc))).collect();
    hits.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    if limit > 0 {
        hits.truncate(limit);
    }
    hits
}
