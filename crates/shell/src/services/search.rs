//! Files by name, with `fd`

use super::News;
use crate::act::Act;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub path: PathBuf,
    pub folder: bool,
}
impl Found {
    pub fn name(&self) -> String {
        self.path.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned())
    }
    /// The folder it is in, short
    pub fn place(&self) -> String {
        let dir = self.path.parent().map_or(String::new(), |p| p.to_string_lossy().into_owned());
        let home = najm_core::paths::home();
        dir.strip_prefix(home.to_string_lossy().as_ref()).map(|rest| format!("~{rest}")).unwrap_or(dir)
    }
    pub fn icon(&self) -> &'static str {
        let name = self.name().to_lowercase();
        match name.rsplit_once('.').map_or("", |(_, x)| x) {
            _ if self.folder => "folder",
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" | "avif" | "heic" => "image",
            "mp4" | "mkv" | "webm" | "mov" | "avi" => "movie",
            "mp3" | "flac" | "ogg" | "wav" | "m4a" | "opus" => "music_note",
            "pdf" => "picture_as_pdf",
            "zip" | "tar" | "gz" | "xz" | "7z" | "rar" | "zst" => "folder_zip",
            "js" | "ts" | "qml" | "rs" | "py" | "c" | "cpp" | "h" | "go" | "lua" | "nix" | "sh" | "json" | "toml" | "yaml" | "yml" | "html" | "css" => "code",
            "md" | "txt" | "doc" | "docx" | "odt" | "rtf" => "description",
            _ => "draft",
        }
    }
    /// The start of a name is worth more than its middle, and a short way more than a long one
    fn worth(&self, q: &str) -> f32 {
        let name = self.name().to_lowercase();
        let fits = if name.starts_with(q) { 3.0 } else if name.contains(q) { 2.0 } else { 1.0 };
        fits - self.path.components().count() as f32 * 0.01
    }
}

const NOT_IN: [&str; 8] = [".git", "node_modules", ".cache", ".local/share/Trash", "target", ".npm", ".cargo", ".rustup"];

/// Every word has to be in the name
pub fn files(query: String, news: News) {
    std::thread::spawn(move || {
        let escaped = |w: &str| w.chars().flat_map(|c| (!c.is_alphanumeric() && c.is_ascii()).then_some('\\').into_iter().chain([c])).collect::<String>();
        let mut words = query.split_whitespace().map(escaped);
        let first = words.next().unwrap_or_else(|| ".".into());
        let mut c = Command::new("fd");
        c.args(["--hidden", "--ignore-case", "--max-results", "60", "--max-depth", "8"]);
        for folder in NOT_IN {
            c.args(["--exclude", folder]);
        }
        for w in words {
            c.args(["--and", &w]);
        }
        c.arg("--").arg(first).arg(najm_core::paths::home());
        let out = c.stdin(Stdio::null()).stderr(Stdio::null()).output().map(|o| o.stdout).unwrap_or_default();
        let lines = String::from_utf8_lossy(&out);
        // fd ends folders with a slash
        let mut found: Vec<Found> = lines.lines().map(|l| Found { path: l.trim_end_matches('/').into(), folder: l.ends_with('/') }).collect();
        let q = query.to_lowercase();
        found.sort_by(|a, b| b.worth(&q).total_cmp(&a.worth(&q)));
        news.send(Act::Launcher(crate::launcher::Do::Files(query, found.into())));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn better_names_come_first() {
        let f = |p: &str| Found { path: p.into(), folder: false };
        assert!(f("/home/a/notes.md").worth("not") > f("/home/a/my notes.md").worth("not"));
        assert!(f("/home/a/notes.md").worth("not") > f("/home/a/b/c/notes.md").worth("not"));
        assert_eq!((f("/x/A.PDF").icon(), f("/x/Makefile").icon(), Found { folder: true, ..f("/x/a.pdf") }.icon()), ("picture_as_pdf", "draft", "folder"));
    }
}
