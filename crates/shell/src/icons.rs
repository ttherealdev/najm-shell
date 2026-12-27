use najm_ui::images::Source;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct Icons {
    themes: Vec<PathBuf>,
    loose: Vec<PathBuf>,
    found: RefCell<HashMap<String, Option<PathBuf>>>,
}

const SIZES: [&str; 9] = [
    "scalable", "512x512", "256x256", "192x192", "128x128", "96x96", "64x64", "48x48", "32x32",
];
const KINDS: [&str; 6] = [
    "apps",
    "devices",
    "status",
    "mimetypes",
    "places",
    "categories",
];

impl Icons {
    pub fn new() -> Self {
        let own = najm_core::paths::home().join(".local/share");
        let dirs =
            std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
        let dirs: Vec<PathBuf> = std::iter::once(own)
            .chain(dirs.split(':').map(PathBuf::from))
            .collect();
        let picked = std::process::Command::new("dconf")
            .args(["read", "/org/gnome/desktop/interface/icon-theme"])
            .output()
            .ok();
        let picked = picked
            .map(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .trim()
                    .trim_matches('\'')
                    .to_string()
            })
            .filter(|t| !t.is_empty());
        let themes = picked
            .iter()
            .map(String::as_str)
            .chain(["hicolor", "Adwaita"]);
        Self {
            themes: themes
                .flat_map(|t| dirs.iter().map(move |d| d.join("icons").join(t)))
                .filter(|d| d.is_dir())
                .collect(),
            loose: dirs
                .iter()
                .map(|d| d.join("pixmaps"))
                .filter(|d| d.is_dir())
                .collect(),
            found: RefCell::default(),
        }
    }

    pub fn find(&self, name: &str) -> Option<Source> {
        if name.is_empty() {
            return None;
        }
        let path = name.strip_prefix("file://").unwrap_or(name);
        if path.starts_with('/') {
            return Some(Source::File(path.into())).filter(|_| Path::new(path).is_file());
        }
        if let Some(p) = self.found.borrow().get(name) {
            return p.clone().map(Source::File);
        }
        let p = self
            .search(name)
            .or_else(|| self.search(&name.to_lowercase()));
        self.found.borrow_mut().insert(name.into(), p.clone());
        p.map(Source::File)
    }

    fn search(&self, name: &str) -> Option<PathBuf> {
        let files = [format!("{name}.svg"), format!("{name}.png")];
        for theme in &self.themes {
            for size in SIZES {
                for kind in KINDS {
                    let bare = size.split('x').next().unwrap_or(size);
                    for dir in [theme.join(size).join(kind), theme.join(kind).join(bare)] {
                        if let Some(f) = files.iter().map(|f| dir.join(f)).find(|f| f.is_file()) {
                            return Some(f);
                        }
                    }
                }
            }
        }
        self.loose
            .iter()
            .flat_map(|d| files.iter().map(move |f| d.join(f)))
            .find(|f| f.is_file())
    }
}
