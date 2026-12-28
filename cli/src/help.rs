use crate::cli::Cli;
use anyhow::Result;
use clap::{Command, CommandFactory};
use rustix::termios::{self, LocalModes, InputModes, OptionalActions, SpecialCodeIndex, Termios};
use std::io::{IsTerminal, Read, Write};

struct Entry {
    name: &'static str,
    short: &'static str,
    examples: &'static [&'static str],
    // NOTE: Enter in the browser runs these: they need nothing more and do no harm.
    runs: bool,
}
const fn e(name: &'static str, short: &'static str, examples: &'static [&'static str]) -> Entry {
    Entry { name, short, examples, runs: false }
}
const fn go(name: &'static str, short: &'static str, examples: &'static [&'static str]) -> Entry {
    Entry { name, short, examples, runs: true }
}

const GROUPS: &[(&str, &[Entry])] = &[
    ("The shell", &[
        e("run", "start it, or switch between Rust and QML", &["najm run", "najm run --rust", "najm run --qml"]),
        e("shell", "restart, stop, or ask if it runs", &["najm shell restart", "najm shell status"]),
        e("kill", "stop it", &["najm kill"]),
        go("doctor", "check your setup, with a fix for each problem", &["najm doctor"]),
        e("guard", "undo what another shell changed", &["najm guard --dry-run", "najm guard"]),
        go("install", "put this command in ~/.local/bin", &["najm install"]),
    ]),
    ("Open something", &[
        go("launcher", "apps, > commands, : emoji, / files, maths", &["najm launcher", "najm launcher '>wall'", "najm launcher '2^10/3'"]),
        go("settings", "the settings, on any page", &["najm settings", "najm settings wallpaper"]),
        go("monitor", "what is slowing the computer down", &["najm monitor"]),
        go("overview", "every workspace with its windows, live", &["najm overview"]),
        go("calc", "a calculator, or an answer right here", &["najm calc", "najm calc 2^10/3", "najm calc 5 miles to km"]),
        e("eq", "the equalizer", &["najm eq", "najm eq bass", "najm eq off"]),
        go("player", "the player, or the lyrics", &["najm player", "najm player lyrics"]),
        e("lock", "lock the screen", &["najm lock", "najm lock --preview"]),
    ]),
    ("Look", &[
        e("wallpaper", "a random one, or this one", &["najm wallpaper random", "najm wallpaper set ~/Pictures/moon.jpg"]),
        e("theme", "your apps follow the wallpaper", &["najm theme apply", "najm theme apply --only kitty,zed", "najm theme remove kitty"]),
        e("rgb", "lights in the wallpaper's colours", &["najm rgb devices", "najm rgb apply", "najm rgb off"]),
        e("setup", "najm's look for the terminal and Neovim", &["najm setup terminal", "najm setup all"]),
    ]),
    ("Every day", &[
        e("shot", "screenshots", &["najm shot", "najm shot region", "najm shot now"]),
        e("record", "record the screen", &["najm record", "najm record quick", "najm record replay", "najm record stop"]),
        e("volume", "louder, quieter, mute", &["najm volume up", "najm volume set 40", "najm volume mic"]),
        e("media", "play, pause, next", &["najm media toggle", "najm media next"]),
        e("caffeine", "keep the computer awake", &["najm caffeine", "najm caffeine off"]),
        e("game", "everything out of the way of a game", &["najm game", "najm game status"]),
    ]),
    ("Make it yours", &[
        e("config", "read, change or undo a setting", &["najm config get bar.height", "najm config set bar.height 36", "najm config history", "najm config restore"]),
        e("plugin", "add, update and remove plugins", &["najm plugin list", "najm plugin install pomodoro", "najm plugin update"]),
        e("hypr", "Hyprland's config and every shortcut", &["najm hypr binds", "najm hypr bind terminal \"SUPER + Return\"", "najm hypr check"]),
        e("apps", "your default browser, terminal, files…", &["najm apps list", "najm apps set browser zen-beta.desktop"]),
    ]),
    ("For scripts", &[
        e("ipc", "call the running shell", &["najm ipc media toggle", "najm ipc wallpaper next"]),
        e("scheme", "colours from a picture, as JSON", &["najm scheme ~/Pictures/moon.jpg", "najm scheme --list-presets"]),
        e("clip", "the clipboard's history", &["najm clip list --limit 5", "najm clip clear"]),
        e("notif", "the notifications' history", &["najm notif list --limit 5", "najm notif read all"]),
        e("sys", "the monitor's numbers, live", &["najm sys stream"]),
        e("devices", "what is plugged in: a window, or a list", &["najm devices show", "najm devices list", "najm devices watch"]),
        e("weather", "the weather, as JSON", &["najm weather", "najm weather --refresh"]),
        e("wall", "wallpapers in a folder", &["najm wall list ~/Pictures/Wallpapers"]),
        e("fuzzy", "rank lines against a word", &["ls | najm fuzzy conf"]),
        e("gif", "a GIF as sticker, video, file", &[]),
        e("rec", "names and thumbnails of recordings", &[]),
        e("keyboard", "layouts the keyboard can have", &["najm keyboard list"]),
        e("db", "the shell's small memory", &["najm db recent-list"]),
    ]),
];

const LOGO: [&str; 6] = [
    "███╗   ██╗ █████╗      ██╗███╗   ███╗",
    "████╗  ██║██╔══██╗     ██║████╗ ████║",
    "██╔██╗ ██║███████║     ██║██╔████╔██║",
    "██║╚██╗██║██╔══██║██   ██║██║╚██╔╝██║",
    "██║ ╚████║██║  ██║╚█████╔╝██║ ╚═╝ ██║",
    "╚═╝  ╚═══╝╚═╝  ╚═╝ ╚════╝ ╚═╝     ╚═╝",
];

type Rgb = [u8; 3];
fn mix(a: Rgb, b: Rgb, k: f32) -> Rgb {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * k).round() as u8)
}

#[derive(Clone, Copy, PartialEq)]
enum Paint {
    Plain,
    Few,
    Full,
}
#[derive(Clone)]
struct Theme {
    paint: Paint,
    main: Rgb,
    other: Rgb,
    quiet: Rgb,
    good: Rgb,
    back: Rgb,
    ink: Rgb,
}
impl Theme {
    fn read(tty: bool) -> Self {
        let scheme: serde_json::Value = std::fs::read(najm_core::paths::state().join("scheme.json")).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default();
        let colour = |name: &str, or: Rgb| {
            let hex = scheme["colors"][name].as_str().and_then(|s| u32::from_str_radix(s.trim_start_matches('#').get(..6)?, 16).ok());
            hex.map_or(or, |v| [(v >> 16) as u8, (v >> 8) as u8, v as u8])
        };
        let paint = match std::env::var("COLORTERM") {
            _ if !tty || std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) || std::env::var("TERM").is_ok_and(|t| t == "dumb") => Paint::Plain,
            Ok(c) if c == "truecolor" || c == "24bit" => Paint::Full,
            _ => Paint::Few,
        };
        Self {
            paint,
            main: colour("primary", [205, 192, 236]),
            other: colour("tertiary", [255, 207, 239]),
            quiet: colour("outline", [130, 125, 138]),
            good: [126, 200, 140],
            back: colour("primaryContainer", [87, 77, 114]),
            ink: colour("textOnPrimaryContainer", [233, 222, 255]),
        }
    }
    fn code(&self, c: Rgb, layer: u8) -> String {
        match self.paint {
            Paint::Full => format!("{layer};2;{};{};{}", c[0], c[1], c[2]),
            _ => {
                let step = |v: u8| (v as u16 * 5 + 127) / 255;
                format!("{layer};5;{}", 16 + 36 * step(c[0]) + 6 * step(c[1]) + step(c[2]))
            }
        }
    }
}

#[derive(Clone)]
struct Span {
    text: String,
    ink: Option<Rgb>,
    back: Option<Rgb>,
    bold: bool,
}
#[derive(Clone, Default)]
struct Line(Vec<Span>);
impl Line {
    fn add(mut self, text: impl Into<String>, ink: Option<Rgb>, bold: bool) -> Self {
        self.0.push(Span { text: text.into(), ink, back: None, bold });
        self
    }
    fn say(text: impl Into<String>) -> Self {
        Self::default().add(text, None, false)
    }
    fn width(&self) -> usize {
        self.0.iter().map(|s| s.text.chars().count()).sum()
    }
    fn pad(self, to: usize) -> Self {
        let gap = to.saturating_sub(self.width());
        if gap > 0 { self.add(" ".repeat(gap), None, false) } else { self }
    }
    fn cut(mut self, to: usize) -> Self {
        let mut room = to;
        let long = self.width() > to;
        self.0.retain_mut(|s| {
            let n = s.text.chars().count();
            if n > room {
                s.text = s.text.chars().take(room.saturating_sub(1)).collect::<String>() + if long && room > 0 { "…" } else { "" };
            }
            let had = room > 0;
            room = room.saturating_sub(n);
            had
        });
        self
    }
    fn on(mut self, back: Rgb, ink: Rgb) -> Self {
        for s in &mut self.0 {
            (s.back, s.ink) = (Some(back), Some(ink));
        }
        self
    }
    fn then(mut self, o: Self) -> Self {
        self.0.extend(o.0);
        self
    }
    fn draw(&self, t: &Theme) -> String {
        let mut out = String::new();
        for s in &self.0 {
            let mut codes = vec![];
            if s.bold {
                codes.push("1".to_string());
            }
            codes.extend(s.ink.map(|c| t.code(c, 38)));
            codes.extend(s.back.map(|c| t.code(c, 48)));
            if t.paint == Paint::Plain || codes.is_empty() {
                out += &s.text;
            } else {
                out += &format!("\x1b[{}m{}\x1b[0m", codes.join(";"), s.text);
            }
        }
        out
    }
}

fn wrap(text: &str, w: usize) -> Vec<String> {
    let mut out = vec![String::new()];
    for word in text.split_whitespace() {
        let last = out.last_mut().unwrap();
        if !last.is_empty() && last.chars().count() + 1 + word.chars().count() > w {
            out.push(word.into());
        } else {
            if !last.is_empty() {
                last.push(' ');
            }
            last.push_str(word);
        }
    }
    out
}

fn logo(t: &Theme) -> Vec<Line> {
    let wide = LOGO[0].chars().count() as f32;
    let row = |(y, l): (usize, &&str)| {
        l.chars().enumerate().fold(Line::default(), |line, (x, c)| {
            let ink = mix(t.main, t.other, ((x as f32 + y as f32 * 2.0) / (wide + 10.0)).min(1.0));
            line.add(c, Some(if c == '█' { ink } else { mix(ink, t.back, 0.55) }), false)
        })
    };
    LOGO.iter().enumerate().map(row).collect()
}

fn commands() -> Command {
    let mut c = Cli::command();
    c.build();
    c
}
fn entries() -> impl Iterator<Item = &'static Entry> {
    GROUPS.iter().flat_map(|g| g.1)
}

fn beside(t: &Theme) -> Vec<Line> {
    let state = if crate::shell::running() { Line::default().add("● ", Some(t.good), false).add("running", None, false) } else { Line::default().add("○ not running", Some(t.quiet), false).add("  najm run", None, false) };
    let name = Line::default().add("najm ", Some(t.main), true).add(env!("CARGO_PKG_VERSION"), Some(t.quiet), false);
    let swatch = [t.main, mix(t.main, t.other, 0.5), t.other, t.back].into_iter().fold(Line::default(), |l, c| l.add("██", Some(c), false));
    vec![Line::default(), name, Line::say("a Hyprland shell that melts"), state, if t.paint == Paint::Plain { Line::default() } else { swatch }, Line::default()]
}
fn banner(t: &Theme, w: usize) -> Vec<Line> {
    let side = beside(t);
    if w < 72 {
        return side.into_iter().skip(1).collect();
    }
    logo(t).into_iter().zip(side).map(|(a, b)| Line::say("  ").then(a).add("   ", None, false).then(b)).collect()
}

fn page(t: &Theme, w: usize) -> Vec<Line> {
    let block = |(title, all): &(&str, &[Entry]), w: usize| {
        let mut out = vec![Line::say("  ").add(*title, Some(t.other), true)];
        for x in all.iter() {
            out.push(Line::default().add(format!("    {:<11}", x.name), Some(t.main), true).add(x.short, None, false).cut(w));
        }
        out.push(Line::default());
        out
    };
    let mut out = banner(t, w);
    out.push(Line::default());
    if w >= 112 {
        let half = w / 2;
        for pair in GROUPS.chunks(2) {
            let left = block(&pair[0], half - 2);
            let right = pair.get(1).map(|g| block(g, half)).unwrap_or_default();
            for i in 0..left.len().max(right.len()) {
                let l = left.get(i).cloned().unwrap_or_default().pad(half);
                out.push(l.then(right.get(i).cloned().unwrap_or_default()));
            }
        }
    } else {
        GROUPS.iter().for_each(|g| out.extend(block(g, w)));
    }
    let hint = |a: &str, b: &str| Line::say("  ").add(format!("{a:<22}"), Some(t.main), false).add(b, Some(t.quiet), false).cut(w);
    out.extend([hint("najm help", "look around: type to search, arrows to move"), hint("najm COMMAND --help", "everything one command can do")]);
    out
}

fn detail(t: &Theme, c: &mut Command, w: usize) -> Vec<Line> {
    let full = c.get_bin_name().unwrap_or(c.get_name()).to_string();
    let top = full.split(' ').nth(1).unwrap_or("").to_string();
    let head = |s: &str| Line::default().add(s, Some(t.other), true);
    let mut out = vec![Line::default().add(full.clone(), Some(t.main), true)];
    out.extend(wrap(&c.get_about().map(|a| a.to_string()).unwrap_or_default(), w).into_iter().map(Line::say));

    let usage = c.render_usage().to_string();
    out.extend([Line::default(), head("Usage")]);
    out.extend(usage.trim_start_matches("Usage:").lines().map(str::trim).filter(|l| !l.is_empty()).map(|l| Line::say("  ").add(l, None, false).cut(w)));

    let pairs = |out: &mut Vec<Line>, title: &str, all: Vec<(String, String)>| {
        if all.is_empty() {
            return;
        }
        out.extend([Line::default(), head(title)]);
        let col = all.iter().map(|a| a.0.chars().count()).max().unwrap_or(0).min(26);
        for (name, about) in all {
            let mut words = wrap(&about, w.saturating_sub(col + 4).max(20)).into_iter();
            out.push(Line::say("  ").add(format!("{name:<col$}  "), Some(t.main), false).add(words.next().unwrap_or_default(), None, false).cut(w));
            out.extend(words.map(|l| Line::say(" ".repeat(col + 4)).add(l, None, false).cut(w)));
        }
    };
    let about = |a: &clap::Arg| {
        let mut s = a.get_help().map(|h| h.to_string()).unwrap_or_default();
        let or = a.get_default_values().iter().map(|v| v.to_string_lossy()).collect::<Vec<_>>().join(" ");
        if !or.is_empty() && !matches!(a.get_action(), clap::ArgAction::SetTrue) {
            s += &format!(" (default {or})");
        }
        s.trim().to_string()
    };
    let subs = c.get_subcommands().filter(|s| s.get_name() != "help").map(|s| (s.get_name().to_string(), s.get_about().map(|a| a.to_string()).unwrap_or_default())).collect();
    pairs(&mut out, "Commands", subs);
    let places = c.get_positionals().filter(|a| a.get_help().is_some()).map(|a| (a.get_id().to_string().to_uppercase(), about(a))).collect();
    pairs(&mut out, "Arguments", places);
    let flags = c.get_opts().chain(c.get_arguments().filter(|a| matches!(a.get_action(), clap::ArgAction::SetTrue)));
    let flags = flags.filter_map(|a| Some((format!("--{}{}", a.get_long()?, if a.get_action().takes_values() { format!(" {}", a.get_id().to_string().to_uppercase()) } else { String::new() }), about(a)))).collect();
    pairs(&mut out, "Options", flags);

    let examples = entries().find(|x| x.name == top).map(|x| x.examples).unwrap_or_default();
    let mine: Vec<_> = examples.iter().filter(|x| x.contains(full.as_str())).collect();
    if !mine.is_empty() {
        out.extend([Line::default(), head("Try")]);
        out.extend(mine.into_iter().map(|x| Line::default().add("  $ ", Some(t.quiet), false).add(*x, None, false).cut(w)));
    }
    out
}

fn size() -> (usize, usize) {
    let s = termios::tcgetwinsize(std::io::stdout()).ok().filter(|s| s.ws_col > 0 && s.ws_row > 0);
    s.map_or((80, 24), |s| (s.ws_col as usize, s.ws_row as usize))
}
fn print(lines: &[Line], t: &Theme) -> Result<()> {
    let text: String = lines.iter().map(|l| l.draw(t).trim_end().to_string() + "\n").collect();
    // NOTE: `najm --help | head` closes the pipe early: that is no error.
    let _ = std::io::stdout().write_all(format!("\n{text}\n").as_bytes());
    Ok(())
}

// NOTE: What `najm ... --help` is asked about: the deepest command that was named.
fn asked<'a>(all: &'a mut Command, args: &[String]) -> (&'a mut Command, bool) {
    let mut c = all;
    let mut deep = false;
    for a in args.iter().filter(|a| *a != "help" && !a.starts_with('-')) {
        if c.find_subcommand(a).is_none() {
            break;
        }
        c = c.find_subcommand_mut(a).unwrap();
        deep = true;
    }
    (c, deep)
}

pub fn show(args: &[String]) -> Result<()> {
    let tty = std::io::stdout().is_terminal();
    let (t, w) = (Theme::read(tty), size().0);
    let mut all = commands();
    let (c, deep) = asked(&mut all, args);
    if deep {
        let lines: Vec<Line> = detail(&t, c, w.min(100) - 4).into_iter().map(|l| Line::say("  ").then(l)).collect();
        return print(&lines, &t);
    }
    if args == ["help"] && tty && std::io::stdin().is_terminal() && w >= 60 && size().1 >= 16 && t.paint != Paint::Plain {
        return browse(&t);
    }
    print(&page(&t, w.min(140)), &t)
}

struct Screen(Termios);
impl Screen {
    fn open() -> Result<Self> {
        let was = termios::tcgetattr(std::io::stdin())?;
        let mut raw = was.clone();
        raw.local_modes -= LocalModes::ICANON | LocalModes::ECHO | LocalModes::ISIG;
        raw.input_modes -= InputModes::ICRNL | InputModes::IXON;
        raw.special_codes[SpecialCodeIndex::VMIN] = 0;
        raw.special_codes[SpecialCodeIndex::VTIME] = 2;
        termios::tcsetattr(std::io::stdin(), OptionalActions::Now, &raw)?;
        print!("\x1b[?1049h\x1b[?25l");
        Ok(Self(was))
    }
}
impl Drop for Screen {
    fn drop(&mut self) {
        print!("\x1b[?25h\x1b[?1049l");
        let _ = std::io::stdout().flush();
        let _ = termios::tcsetattr(std::io::stdin(), OptionalActions::Now, &self.0);
    }
}

#[derive(Debug, PartialEq)]
enum Press {
    Up,
    Down,
    Enter,
    Quit,
    Back,
    Type(String),
    Other,
}
fn press(b: &[u8]) -> Press {
    match b {
        b"\x1b[A" | b"\x1bOA" | b"\x1b[Z" | b"\x10" => Press::Up,
        b"\x1b[B" | b"\x1bOB" | b"\t" | b"\x0e" => Press::Down,
        b"\r" | b"\n" => Press::Enter,
        b"\x1b" | b"\x03" | b"\x04" => Press::Quit,
        b"\x7f" | b"\x08" => Press::Back,
        _ => match std::str::from_utf8(b) {
            Ok(s) if !s.chars().any(char::is_control) => Press::Type(s.into()),
            _ => Press::Other,
        },
    }
}

fn found(query: &str) -> Vec<&'static Entry> {
    let q = query.trim().to_lowercase();
    let all = commands();
    let mut out: Vec<(u8, &Entry)> = entries()
        .filter_map(|x| {
            let about = all.find_subcommand(x.name).and_then(|c| c.get_about()).map(|a| a.to_string().to_lowercase()).unwrap_or_default();
            let rank = if q.is_empty() || x.name.starts_with(&q) {
                0
            } else if x.name.contains(&q) {
                1
            } else if x.short.to_lowercase().contains(&q) || x.examples.iter().any(|e| e.to_lowercase().contains(&q)) {
                2
            } else if about.contains(&q) {
                3
            } else {
                return None;
            };
            Some((rank, x))
        })
        .collect();
    out.sort_by_key(|x| x.0);
    out.into_iter().map(|x| x.1).collect()
}

fn boxed(t: &Theme, title: Line, lines: Vec<Line>, w: usize, h: usize) -> Vec<Line> {
    let edge = Some(mix(t.quiet, t.back, 0.45));
    let side = |l: Line| Line::default().add("│ ", edge, false).then(l.cut(w - 4).pad(w - 4)).add(" │", edge, false);
    let title = title.cut(w - 6);
    let rest = w - 4 - title.width() - if title.0.is_empty() { 0 } else { 2 };
    let top = Line::default().add("╭─", edge, false);
    let top = if title.0.is_empty() { top } else { top.add(" ", None, false).then(title).add(" ", None, false) };
    let mut out = vec![top.add("─".repeat(rest + 1) + "╮", edge, false)];
    let more = lines.len() > h.saturating_sub(2);
    let mut lines = lines.into_iter();
    out.extend((2..h).map(|_| side(lines.next().unwrap_or_default())));
    out.push(Line::default().add("╰", edge, false).add(if more { "─ more ".to_string() + &"─".repeat(w - 9) } else { "─".repeat(w - 2) } + "╯", edge, false));
    out
}

fn frame(t: &Theme, all: &mut Command, head: &[Line], query: &str, list: &[&Entry], at: usize, (w, h): (usize, usize)) -> Vec<Line> {
    let head = if h >= 27 { head } else { &[] };
    let quiet = Some(t.quiet);
    let mut out = if head.is_empty() { vec![] } else { vec![Line::default()] };
    out.extend_from_slice(head);
    let typed = if query.is_empty() { Line::default().add("type to search", quiet, false) } else { Line::default().add(query, None, true).add("▏", Some(t.main), false) };
    out.extend([Line::default(), Line::default().add("  › ", Some(t.main), true).then(typed), Line::default()]);
    let room = h.saturating_sub(out.len() + 2);

    let names = if w >= 130 { 62 } else { 40.min(w / 2) };
    let inner = names - 4;
    let mut left: Vec<Line> = vec![];
    let (mut mine, mut last) = (0, "");
    for (i, x) in list.iter().enumerate() {
        let group = GROUPS.iter().find(|g| g.1.iter().any(|y| y.name == x.name)).map_or("", |g| g.0);
        if query.trim().is_empty() && group != last {
            if !left.is_empty() {
                left.push(Line::default());
            }
            left.push(Line::default().add(group, Some(t.other), true));
            last = group;
        }
        if i == at {
            mine = left.len();
        }
        let line = Line::say(" ").add(format!("{:<11}", x.name), Some(t.main), true).add(x.short, quiet, false).cut(inner - 1).pad(inner - 1);
        left.push(if i == at { Line::default().add("▌", Some(t.main), false).then(line.on(t.back, t.ink)) } else { Line::say(" ").then(line) });
    }
    if list.is_empty() {
        left.push(Line::default().add("nothing by that name", quiet, false));
    }
    let tall = room.saturating_sub(2);
    let from = mine.saturating_sub(tall / 2).min(left.len().saturating_sub(tall));
    let left = left.split_off(from.min(left.len()));
    let wide = w - names - 2;
    let mut right = list.get(at).and_then(|x| all.find_subcommand_mut(x.name)).map(|c| detail(t, c, wide - 4)).unwrap_or_default();
    let title = if right.is_empty() { Line::default() } else { right.remove(0) };
    let count = Line::default().add(format!("{} commands", list.len()), quiet, false);
    out.extend(boxed(t, count, left, names, room).into_iter().zip(boxed(t, title, right, wide, room)).map(|(l, r)| Line::say(" ").then(l).then(r)));
    let enter = if list.get(at).is_some_and(|x| x.runs) { "run it" } else { "show it" };
    let key = |l: Line, k: &str, what: &str| l.add(format!("  {k} "), Some(t.main), true).add(what, quiet, false);
    out.push(Line::default());
    out.push(key(key(key(Line::default(), "↑↓", "move"), "enter", enter), "esc", if query.is_empty() { "leave" } else { "clear" }));
    out
}

fn browse(t: &Theme) -> Result<()> {
    let mut all = commands();
    let (mut query, mut at) = (String::new(), 0usize);
    let screen = Screen::open()?;
    let head = banner(t, size().0);
    let mut seen = None;
    let chosen = loop {
        let list = found(&query);
        at = at.min(list.len().saturating_sub(1));
        let now = (size(), query.clone(), at);
        if seen.as_ref() != Some(&now) {
            let lines: Vec<String> = frame(t, &mut all, &head, &query, &list, at, now.0).iter().take(now.0.1).map(|l| l.draw(t) + "\x1b[K").collect();
            print!("\x1b[H{}\x1b[J", lines.join("\r\n"));
            std::io::stdout().flush()?;
            seen = Some(now);
        }
        let mut b = [0u8; 32];
        let n = std::io::stdin().read(&mut b)?;
        if n == 0 {
            continue;
        }
        match press(&b[..n]) {
            Press::Up => at = at.checked_sub(1).unwrap_or(list.len().saturating_sub(1)),
            Press::Down => at = if at + 1 < list.len() { at + 1 } else { 0 },
            Press::Enter if !list.is_empty() => break Some(list[at]),
            Press::Quit if query.is_empty() || b[0] == 3 => break None,
            Press::Quit => (query, at) = (String::new(), 0),
            Press::Back => {
                query.pop();
                at = 0;
            }
            Press::Type(s) => {
                query += &s;
                at = 0;
            }
            _ => {}
        }
    };
    drop(screen);
    match chosen {
        Some(x) if x.runs => {
            let status = std::process::Command::new(std::env::current_exe()?).arg(x.name).status()?;
            std::process::exit(status.code().unwrap_or(1))
        }
        Some(x) => show(&[x.name.to_string()]),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn plain() -> Theme {
        Theme { paint: Paint::Plain, ..Theme::read(false) }
    }
    fn text(lines: &[Line]) -> String {
        lines.iter().map(|l| l.draw(&plain()) + "\n").collect()
    }

    #[test]
    fn every_command_is_in_the_help_once() {
        let real: BTreeSet<String> = commands().get_subcommands().map(|c| c.get_name().to_string()).filter(|n| n != "help").collect();
        let told: Vec<String> = entries().map(|x| x.name.to_string()).collect();
        assert_eq!(told.len(), real.len());
        assert_eq!(told.into_iter().collect::<BTreeSet<_>>(), real);
    }

    #[test]
    fn every_example_works() {
        use clap::Parser;
        for x in entries().flat_map(|x| x.examples) {
            let line = x.split('|').next_back().unwrap().replace(['\'', '"'], "");
            let args: Vec<&str> = line.split_whitespace().collect();
            assert!(Cli::try_parse_from(&args).is_ok(), "{x}");
        }
    }

    #[test]
    fn finds_the_command_that_is_meant() {
        let mut all = commands();
        let args = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
        assert_eq!(asked(&mut all, &args("hypr bind --help")).0.get_bin_name(), Some("najm hypr bind"));
        assert_eq!(asked(&mut all, &args("help config")).0.get_bin_name(), Some("najm config"));
        assert!(!asked(&mut all, &args("--help")).1);
        assert_eq!(found("lyr").first().map(|x| x.name), Some("player"));
        assert_eq!(found("wall").first().map(|x| x.name), Some("wallpaper"));
        assert!(found("zzzz").is_empty());
    }

    #[test]
    fn nothing_is_wider_than_the_terminal() {
        let mut all = commands();
        for w in [60, 80, 120, 200] {
            assert!(page(&plain(), w).iter().all(|l| l.width() <= w), "{w}");
            let list = found("");
            for at in 0..list.len() {
                for h in [16, 40] {
                    let f = frame(&plain(), &mut all, &[], "", &list, at, (w, h));
                    assert!(f.len() <= h && f.iter().all(|l| l.width() <= w), "{w}x{h} {}", list[at].name);
                    assert!(text(&f).contains(list[at].name));
                }
            }
        }
    }

    #[test]
    fn knows_the_keys() {
        assert_eq!(press(b"\x1b[A"), Press::Up);
        assert_eq!(press(b"\x1b"), Press::Quit);
        assert_eq!(press("é".as_bytes()), Press::Type("é".into()));
        assert_eq!(press(b"\x1b[5~"), Press::Other);
    }
}
