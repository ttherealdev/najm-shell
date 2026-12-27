use crate::services::apps::{App, of_class};
use crate::services::system::Proc;
use std::collections::HashMap;
use std::sync::Arc;

pub const SERVICES: &str = "services";
const CORE: [&str; 6] = ["hyprland", "start-hyprland", "sway", "systemd", "xwayland", "najm-shell"];
const RUNNERS: [&str; 9] = ["electron", "node", "bun", "java", "bash", "sh", "ruby", "perl", "mainthread"];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Group {
    pub key: Arc<str>,
    pub name: String,
    pub icon: Option<String>,
    pub cpu: f32,
    pub mem: f64,
    pub io: f64,
    pub gpu: f32,
    pub procs: Vec<Proc>,
}
impl Group {
    pub fn is_core(&self) -> bool {
        &*self.key == SERVICES || CORE.contains(&&*self.key)
    }
    // NOTE: Ending the ones on top is enough: they take care of their own children.
    pub fn roots(&self) -> Vec<i64> {
        let inside = |pid| self.procs.iter().any(|p| p.pid == pid);
        self.procs.iter().filter(|p| !inside(p.ppid)).map(|p| p.pid).collect()
    }
    pub fn paused(&self) -> bool {
        !self.procs.is_empty() && self.procs.iter().all(|p| p.state == "T")
    }
}

fn base(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
// NOTE: Nix wraps programs as `.name-wrapped`, and the kernel cuts names after 15 letters.
fn clean(name: &str) -> &str {
    let name = name.strip_prefix('.').unwrap_or(name);
    name.rfind("-wrap").filter(|i| *i > 0).map_or(name, |i| &name[..i])
}
fn runs_others(name: &str) -> bool {
    RUNNERS.contains(&&*name.to_lowercase()) || name.starts_with("python")
}
fn script(cmd: &str) -> Option<String> {
    if let Some((_, module)) = cmd.split_once(" -m ") {
        return module.split_whitespace().next().map(String::from);
    }
    if cmd.split_whitespace().any(|a| a == "-c") {
        return None;
    }
    let path = cmd.split_whitespace().skip(1).find(|a| !a.starts_with('-') && a.contains('/'))?;
    let dull = ["app.asar", "app", "main", "index", "cli", "server", "__main__", "resources", "lib", "libexec", "bin", "src", "dist", "share", "opt"];
    let part = path.rsplit('/').map(|p| p.rsplit_once('.').filter(|p| p.1.len() <= 4).map_or(p, |p| p.0)).find(|p| !p.is_empty() && !dull.contains(p))?;
    let hash = part.split_once('-').filter(|(h, _)| h.len() == 32);
    let part = hash.map_or(part, |h| h.1);
    Some(part.split_once("-").filter(|(_, v)| hash.is_some() && v.starts_with(|c: char| c.is_ascii_digit())).map_or(part, |p| p.0).to_string())
}

fn app_of<'a>(apps: &'a [Arc<App>], name: &str) -> Option<&'a App> {
    let ends = ["-editor", "-browser", "-bin", "-desktop"].iter().find_map(|e| name.strip_suffix(e));
    let starts = |a: &&Arc<App>| a.id.to_lowercase().strip_prefix(&name.to_lowercase()).is_some_and(|r| r.starts_with('-'));
    let runs = |a: &&Arc<App>| a.command.first().is_some_and(|c| base(c) == name) && !RUNNERS.contains(&name);
    of_class(apps, name)
        .or_else(|| of_class(apps, ends?))
        .or_else(|| apps.iter().find(runs).map(|a| &**a))
        .or_else(|| apps.iter().filter(|_| name.len() > 2).find(starts).map(|a| &**a))
}

pub struct Who<'a> {
    apps: &'a [Arc<App>],
    all: HashMap<i64, &'a Proc>,
    known: HashMap<String, Option<&'a App>>,
}
impl<'a> Who<'a> {
    fn app(&mut self, p: &Proc) -> Option<&'a App> {
        let first = p.cmd.split_whitespace().next().unwrap_or("");
        let script = script(&p.cmd).filter(|_| runs_others(clean(&p.name))).unwrap_or_default();
        [clean(&p.name), clean(base(first)), &script].into_iter().filter(|n| !n.is_empty()).find_map(|n| {
            if let Some(a) = self.known.get(n) {
                return *a;
            }
            let a = app_of(self.apps, n);
            self.known.insert(n.into(), a);
            a
        })
    }
    fn owner(&mut self, p: &'a Proc) -> Option<&'a App> {
        let mut at = p;
        for step in 0..12 {
            match self.app(at) {
                Some(a) if step > 0 && a.categories.iter().any(|c| c == "TerminalEmulator") => return None,
                Some(a) => return Some(a),
                None if CORE.contains(&&*clean(&at.name).to_lowercase()) => return None,
                None => at = self.all.get(&at.ppid)?,
            }
        }
        None
    }
}

fn own_name(p: &Proc) -> String {
    let name = clean(&p.name);
    if name == "najm" {
        return "najm-shell".into();
    }
    if runs_others(name) {
        return script(&p.cmd).unwrap_or_else(|| name.into());
    }
    name.into()
}

pub fn gather(procs: &[Proc], apps: &[Arc<App>], cores: f32) -> Vec<Group> {
    let mut who = Who { apps, all: procs.iter().map(|p| (p.pid, p)).collect(), known: HashMap::new() };
    let mut out: HashMap<Arc<str>, Group> = HashMap::new();
    for p in procs {
        let (key, name, icon) = match who.owner(p) {
            Some(a) => (a.id.to_lowercase(), a.name.clone(), Some(a.icon.clone())),
            None if p.service => (SERVICES.into(), "System services".into(), None),
            None => {
                let name = own_name(p);
                (name.to_lowercase(), name, None)
            }
        };
        let g = out.entry(key.as_str().into()).or_insert_with(|| Group { key: key.as_str().into(), name, icon, ..Group::default() });
        g.cpu += p.cpu / cores.max(1.0);
        g.mem += p.own;
        g.io += p.io;
        g.gpu += p.gpu;
        g.procs.push(p.clone());
    }
    let mut out: Vec<Group> = out.into_values().collect();
    for g in &mut out {
        g.procs.sort_by(|a, b| b.cpu.total_cmp(&a.cpu).then(b.own.total_cmp(&a.own)));
    }
    out.sort_by(|a, b| a.key.cmp(&b.key));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str, name: &str, command: &str, kind: &str) -> Arc<App> {
        Arc::new(App { id: id.into(), name: name.into(), icon: id.into(), command: vec![command.into()], categories: vec![kind.into()], ..App::default() })
    }
    fn proc(pid: i64, ppid: i64, name: &str, cmd: &str) -> Proc {
        Proc { pid, ppid, name: name.into(), cmd: cmd.into(), cpu: 12.0, own: 5.0, ..Proc::default() }
    }

    #[test]
    fn puts_processes_with_their_app() {
        let apps = [app("zen-beta", "Zen", "zen-beta", ""), app("kitty", "kitty", "kitty", "TerminalEmulator"), app("dev.zed.Zed", "Zed", "zeditor", ""), app("brave-browser", "Brave Web Browser", "/x/brave", "")];
        let mut service = proc(9, 1, "udisksd", "");
        service.service = true;
        let all = [
            proc(2, 1, ".zen-beta-wrapp", "/run/.zen-beta-wrapped"),
            proc(3, 2, "Web Content", "/nix/zen -contentproc"),
            proc(4, 1, ".kitty-wrapped", "kitty"),
            proc(5, 4, "fish", "fish"),
            proc(6, 5, "rustc", "rustc a.rs"),
            proc(7, 1, "zed-editor", "/x/zed-editor"),
            proc(8, 7, "rust-analyzer", "rust-analyzer"),
            service,
            proc(10, 5, "python3.14", "/n/python3 -u /home/me/render.py --fast"),
            proc(11, 1, "brave", "/opt/brave/brave --x"),
            proc(12, 1, "electron", "/n/electron /nix/store/0123456789abcdef0123456789abcdef-obsidian-1.15.1/share/app.asar"),
        ];
        let got = gather(&all, &apps, 12.0);
        let said: Vec<_> = got.iter().map(|g| (&*g.name, g.procs.len())).collect();
        assert_eq!(said, [("Brave Web Browser", 1), ("Zed", 2), ("fish", 1), ("kitty", 1), ("obsidian", 1), ("render", 1), ("rustc", 1), ("System services", 1), ("Zen", 2)]);
        let zen = got.last().unwrap();
        assert_eq!((zen.cpu, zen.mem, zen.roots()), (2.0, 10.0, vec![2]));
    }
}
