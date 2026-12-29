use clap::builder::styling::{AnsiColor, Styles};
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

const STYLES: Styles = Styles::styled()
    .error(AnsiColor::Red.on_default().bold())
    .valid(AnsiColor::Cyan.on_default().bold())
    .literal(AnsiColor::Cyan.on_default())
    .usage(AnsiColor::Magenta.on_default().bold());

#[derive(Parser)]
#[command(name = "najm", version, about = "The najm shell: a Hyprland shell that melts", styles = STYLES)]
pub struct Cli {
    #[command(subcommand)]
    pub cmd: Cmd,
}

#[derive(Subcommand)]
pub enum Cmd {
    #[command(about = "Make Material 3 colour schemes from a wallpaper (image or video) and print JSON")]
    Scheme(SchemeArgs),
    #[command(about = "Wallpapers")]
    Wall {
        #[command(subcommand)]
        cmd: WallCmd,
    },
    #[command(about = "The shell's database (~/.local/state/najm/najm.db): recent apps, small values")]
    Db {
        #[command(subcommand)]
        cmd: DbCmd,
    },
    #[command(about = "Notification history (the shell is the notification server)")]
    Notif {
        #[command(subcommand)]
        cmd: NotifCmd,
    },
    #[command(about = "The system monitor's data: CPU, memory, GPU, network, disks, processes")]
    Sys {
        #[command(subcommand)]
        cmd: SysCmd,
    },
    #[command(about = "Your apps follow the wallpaper: kitty, Zed, Neovim, GTK, Zen, Strata, Yazi, mpv, Telegram")]
    Theme {
        #[command(subcommand)]
        cmd: ThemeCmd,
    },
    #[command(about = "RGB lighting through OpenRGB's SDK server: devices, apply the wallpaper gradient, off")]
    Rgb {
        #[command(subcommand)]
        cmd: RgbCmd,
    },
    #[command(about = "Default apps: list every role (JSON), or set one: najm apps set browser zen-beta.desktop")]
    Apps {
        #[command(subcommand)]
        cmd: AppsCmd,
    },
    #[command(about = "Put najm's app configs in ~/.config: terminal (kitty, fish, starship, fastfetch), nvim, all")]
    Setup { what: String },
    #[command(about = "The calculator window (again = close), or the answer right here: najm calc 2^10/3")]
    Calc {
        #[arg(allow_hyphen_values = true)]
        sum: Vec<String>,
    },
    #[command(about = "Every workspace with its windows, live (again = close)")]
    Overview,
    #[command(about = "The system monitor window (again = close)")]
    Monitor,
    #[command(about = "Check your setup: programs, fonts, Hyprland, config, crashes, with a fix for each problem")]
    Doctor,
    #[command(about = "After another shell ran: put back what it changed (settings, app colours, cursor)")]
    Guard {
        #[arg(long, help = "Only say what is no longer najm's")]
        dry_run: bool,
    },
    #[command(about = "USB devices: list them, or be told when one is plugged in")]
    Devices {
        #[command(subcommand)]
        cmd: DevicesCmd,
    },
    #[command(about = "Plugins: list, install ID|GIT-URL|FOLDER, update, uninstall, enable, disable, deps")]
    Plugin {
        #[command(subcommand)]
        cmd: PluginCmd,
    },
    #[command(about = "Read or change a setting: najm config get plugins.tablet · najm config set plugins.tablet true")]
    Config {
        #[command(subcommand)]
        cmd: ConfigCmd,
    },
    #[command(about = "A GIF from the picker, as: gif, mp4, sticker (WhatsApp), still (static sticker), tg (Telegram video sticker), save")]
    Gif {
        how: String,
        url: String,
        #[arg(long)]
        id: Option<String>,
        #[arg(long)]
        mp4: Option<String>,
        #[arg(long)]
        title: Option<String>,
    },
    #[command(about = "The weather for the city in your settings (JSON, cached 15 minutes; Open-Meteo)")]
    Weather {
        #[arg(long, help = "Fetch now, ignoring the cache")]
        refresh: bool,
        #[arg(long, help = "Only print the city najm would use automatically (from the time zone)")]
        guess: bool,
    },
    #[command(about = "Keyboard layouts xkeyboard-config knows (for Settings → Input)")]
    Keyboard {
        #[command(subcommand)]
        cmd: KeyboardCmd,
    },
    #[command(about = "Clipboard history")]
    Clip {
        #[command(subcommand)]
        cmd: ClipCmd,
    },
    #[command(about = "Rank candidate lines from stdin against a query; prints [{i, score}] best first")]
    Fuzzy {
        query: String,
        #[arg(help = "At most this many results (0 = all that match)")]
        #[arg(long, default_value_t = 0)]
        limit: usize,
        #[arg(help = "stdin is a JSON array of strings instead of one candidate per line")]
        #[arg(long)]
        json: bool,
    },
    #[command(about = "Call a function of the running shell")]
    Ipc { target: String, function: String, args: Vec<String> },
    #[command(about = "Screenshots: freeze the screen, crop, save, copy, edit")]
    Shot {
        #[command(subcommand)]
        cmd: Option<ShotCmd>,
    },
    #[command(about = "Screen recording: toggle (default), quick (whole screen now), region, window, screen, stop, pause, replay, status")]
    Record { action: Option<String> },
    #[command(about = "The shell itself: start (default), restart, kill, status")]
    Shell {
        action: Option<String>,
        #[arg(help = "Accepted for the old najm CLI (starting is always detached)")]
        #[arg(long)]
        daemon: bool,
    },
    #[command(about = "Volume: up, down, mute, mic, set PERCENT, get")]
    Volume { action: String, value: Option<u32> },
    #[command(about = "Media keys: toggle, next, prev")]
    Media { action: String },
    #[command(about = "The player drawer: toggle (default), lyrics")]
    Player { action: Option<String> },
    #[command(about = "The equalizer: on, off, or a preset like bass; alone it switches")]
    Eq { what: Option<String> },
    #[command(about = "The launcher (again = close); `najm launcher TEXT` opens it searching TEXT")]
    Launcher { text: Vec<String> },
    #[command(about = "The settings window, optionally on a page (bar, wallpaper, sound, power, capture, ...)")]
    Settings { page: Option<String> },
    #[command(about = "Lock the screen (`--preview` shows it without locking)")]
    Lock {
        #[arg(long)]
        preview: bool,
    },
    #[command(about = "Caffeine: toggle (default), on, off, status")]
    Caffeine { action: Option<String> },
    #[command(about = "Game mode: toggle (default), on, off, status")]
    Game { action: Option<String> },
    #[command(about = "Wallpaper: random, set FILE, get")]
    Wallpaper { action: String, file: Option<String> },
    #[command(about = "najm's Hyprland config: install, check, reload, shortcuts, ...")]
    Hypr {
        #[command(subcommand)]
        cmd: HyprCmd,
    },
    #[command(about = "Put this binary in ~/.local/bin as `najm`")]
    Install,
    #[command(about = "Screen recordings: file names, and finishing a saved one")]
    Rec {
        #[command(subcommand)]
        cmd: RecCmd,
    },
    #[command(alias = "start", about = "Start the shell (detached): the one used last, or the one asked for")]
    Run {
        #[arg(long, help = "Use the Rust shell from now on")]
        rust: bool,
        #[arg(long, conflicts_with = "rust", help = "Use the QML shell from now on")]
        qml: bool,
    },
    #[command(about = "Stop the shell")]
    Kill,
}

#[derive(Subcommand)]
pub enum WallCmd {
    #[command(about = "List the wallpapers (images and videos) in folders, with thumbnails, as JSON")]
    List {
        dirs: Vec<PathBuf>,
        #[arg(help = "Thumbnail width in px")]
        #[arg(long, default_value_t = 360)]
        size: u32,
    },
}

#[derive(Args, Clone)]
pub struct ShotFlags {
    #[arg(help = "Don't copy it to the clipboard")]
    #[arg(long)]
    pub no_copy: bool,
    #[arg(help = "Don't save a file (clipboard only)")]
    #[arg(long)]
    pub no_save: bool,
    #[arg(help = "Open it in swappy afterwards")]
    #[arg(long)]
    pub edit: bool,
    #[arg(help = "Folder to save in (default: Pictures/Screenshots)")]
    #[arg(long)]
    pub dir: Option<PathBuf>,
    #[arg(help = "png or jpg")]
    #[arg(long, default_value = "png")]
    pub format: String,
    #[arg(help = "jpg quality")]
    #[arg(long, default_value_t = 92)]
    pub quality: u8,
}

#[derive(Subcommand)]
pub enum ShotCmd {
    #[command(about = "The overlay (the default)")]
    Open,
    #[command(about = "The overlay, in region mode")]
    Region,
    #[command(about = "The overlay, in window mode")]
    Window,
    #[command(about = "The overlay, in screen mode")]
    Screen,
    #[command(about = "The whole screen, no overlay")]
    Now,
    #[command(about = "Grab the whole monitor into the freeze file the overlay shows")]
    Freeze {
        output: String,
        #[arg(long)]
        cursor: bool,
    },
    #[command(about = "Crop the freeze file: logical X Y W H times SCALE")]
    Crop {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        scale: f64,
        #[command(flatten)]
        flags: ShotFlags,
    },
    #[command(about = "The whole monitor, straight away")]
    Full {
        output: String,
        #[arg(long)]
        cursor: bool,
        #[command(flatten)]
        flags: ShotFlags,
    },
}

#[derive(Subcommand)]
pub enum RecCmd {
    #[command(about = "Print a fresh file name for a recording")]
    Path {
        #[arg(long)]
        dir: Option<PathBuf>,
        #[arg(long, default_value = "mp4")]
        container: String,
    },
    #[command(about = "A recording was saved: thumbnail, notification, JSON")]
    Done {
        path: PathBuf,
        #[arg(long)]
        copy: bool,
    },
}

#[derive(Subcommand)]
pub enum AppsCmd {
    #[command(about = "Every role, its default now and the apps that can fill it")]
    List,
    #[command(about = "Make an app the default for a role (browser, terminal, files, editor, images, video, music, pdf, mail)")]
    Set { role: String, id: String },
}

#[derive(Subcommand)]
pub enum RgbCmd {
    #[command(about = "Devices and zones (JSON)")]
    Devices,
    #[command(about = "Paint the zones from the colours and the rgb settings in config.json")]
    Apply {
        #[arg(long, help = "Only print the colours, don't touch the lights")]
        dry: bool,
        #[arg(long, help = "The rgb settings as JSON instead of reading config.json")]
        settings: Option<String>,
    },
    #[command(about = "Stay connected and paint every JSON line from stdin ({\"cfg\":{…},\"on\":true}), fading between them")]
    Serve,
    #[command(about = "Turn the chosen zones dark")]
    Off,
}

#[derive(Subcommand)]
pub enum ThemeCmd {
    #[command(about = "Write the scheme out for every installed app (or --only kitty,zed,… / --skip cava,…)")]
    Apply {
        #[arg(long)]
        only: Option<String>,
        #[arg(long)]
        skip: Option<String>,
    },
    #[command(about = "Every themable app: installed, themed, live (JSON)")]
    Status,
    #[command(about = "Take najm's colours out of one app, back to its own look")]
    Remove { app: String },
}

#[derive(Subcommand)]
pub enum SysCmd {
    #[command(about = "One JSON line per tick until killed")]
    Stream {
        #[arg(long, default_value_t = 1000)]
        interval: u64,
        #[arg(help = "How many processes (busiest first)")]
        #[arg(long, default_value_t = 400)]
        procs: usize,
    },
    #[command(about = "Stop processes (SIGTERM, or SIGKILL with --force)")]
    Kill {
        #[arg(required = true)]
        pids: Vec<u32>,
        #[arg(long)]
        force: bool,
        #[arg(long, help = "stop (pause), cont (resume) or hup (reload) instead of ending it")]
        signal: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum KeyboardCmd {
    #[command(about = "Layouts, their variants, and the keys that switch them, as JSON")]
    List,
}

#[derive(Subcommand)]
pub enum HyprCmd {
    #[command(about = "Link the project into ~/.config/hypr (your config is backed up first)")]
    Install {
        #[arg(help = "Copy the files instead of linking them")]
        #[arg(long)]
        copy: bool,
    },
    #[command(about = "Put the last backup back")]
    Uninstall,
    #[command(about = "Installed? Errors? Shortcuts? (JSON)")]
    Status,
    #[command(about = "Hyprland's config errors, clashing shortcuts, missing apps")]
    Check,
    #[command(about = "Reload Hyprland and show any errors")]
    Reload,
    #[command(about = "Every shortcut, yours applied")]
    Binds {
        #[arg(long)]
        json: bool,
    },
    #[command(about = "Change a shortcut: najm hypr bind terminal \"SUPER + Return\"  (no keys = off)")]
    Bind {
        id: String,
        keys: Vec<String>,
        #[arg(help = "Back to the default")]
        #[arg(long)]
        reset: bool,
    },
    #[command(about = "Your overrides (~/.config/najm/hypr.lua) in $EDITOR")]
    Edit,
    #[command(about = "Back up ~/.config/hypr now")]
    Backup,
    #[command(about = "Where the project is")]
    Path,
}

#[derive(Subcommand)]
pub enum NotifCmd {
    #[command(about = "Store one (JSON on stdin); prints its id")]
    Add,
    #[command(about = "Newest first, as JSON")]
    List {
        #[arg(long, default_value_t = 200)]
        limit: usize,
    },
    #[command(about = "Forget one")]
    Rm { id: i64 },
    #[command(about = "Mark one (or \"all\") read")]
    Read { which: String },
    #[command(about = "Forget all, or one app's")]
    Clear {
        #[arg(long)]
        app: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum ClipCmd {
    #[command(about = "Store what was copied (stdin); for `wl-paste --watch najm clip store`")]
    Store {
        #[arg(long, default_value_t = 300)]
        max: usize,
    },
    #[command(about = "Newest first, pinned on top, as JSON")]
    List {
        #[arg(long, default_value_t = 300)]
        limit: usize,
    },
    #[command(about = "Put one back on the clipboard")]
    Copy { id: i64 },
    #[command(about = "Print one's whole text")]
    Get { id: i64 },
    #[command(about = "Forget one")]
    Rm { id: i64 },
    #[command(about = "Pin or unpin one (pinned ones are never forgotten)")]
    Pin { id: i64 },
    #[command(about = "Forget everything not pinned")]
    Clear,
}

#[derive(Subcommand)]
pub enum DbCmd {
    #[command(about = "Remember that an app was launched")]
    RecentAdd { id: String },
    #[command(about = "Recent apps, best first (often and lately), as JSON")]
    RecentList {
        #[arg(long, default_value_t = 24)]
        limit: usize,
    },
    #[command(about = "Forget an app in the recents")]
    RecentForget { id: String },
    #[command(about = "Read a value (JSON string or null)")]
    Get { key: String },
    #[command(about = "Store a value")]
    Set { key: String, value: String },
}

#[derive(Args)]
pub struct SchemeArgs {
    #[arg(help = "Wallpaper: an image, a video (a frame is taken), or a file:// URL")]
    pub image: Option<String>,
    #[arg(help = "dark, light, or auto (from how bright the wallpaper is)")]
    #[arg(long, value_enum, default_value_t = Mode::Auto)]
    pub mode: Mode,
    #[arg(long, value_enum, default_value_t = Variant::TonalSpot)]
    pub variant: Variant,
    #[arg(help = "-1 (less) … 0 (standard) … 1 (more contrast)")]
    #[arg(long, default_value_t = 0.0, allow_hyphen_values = true)]
    pub contrast: f64,
    #[arg(help = "Turn the colour around the colour wheel, in degrees (-180 … 180)")]
    #[arg(long, default_value_t = 0.0, allow_hyphen_values = true)]
    pub hue: f64,
    #[arg(help = "Colourfulness of the accents: 0 (grey) … 1 (as made) … 2 (twice as vivid)")]
    #[arg(long, default_value_t = 1.0)]
    pub chroma: f64,
    #[arg(help = "How much colour backgrounds and text carry: 0 (pure grey) … 1 (as made) … 3 (strongly tinted)")]
    #[arg(long, default_value_t = 1.0)]
    pub tint: f64,
    #[arg(help = "Backgrounds darker (-1, near black in dark mode) … 0 … lighter (1)")]
    #[arg(long, default_value_t = 0.0, allow_hyphen_values = true)]
    pub depth: f64,
    #[arg(help = "Use this colour (#rrggbb) instead of the wallpaper's best one")]
    #[arg(long)]
    pub source: Option<String>,
    #[arg(
        help = "How the wallpaper's colour is chosen: auto (neutral base with the vivid colour as accent when the picture is mostly black / white / grey), vivid (Material: the most colourful), dominant (what covers the most of the picture)"
    )]
    #[arg(long, value_enum, default_value_t = Strategy::Auto)]
    pub strategy: Strategy,
    #[arg(help = "A ready-made scheme instead of the wallpaper: catppuccin-mocha, gruvbox-dark, nord, … (`najm scheme --list-presets`)")]
    #[arg(long)]
    pub preset: Option<String>,
    #[arg(
        help = "The preset's accent: catppuccin has rosewater, flamingo, pink, mauve, red, maroon, peach, yellow, green, teal, sky, sapphire, blue, lavender"
    )]
    #[arg(long)]
    pub accent: Option<String>,
    #[arg(help = "Print the presets (and their accents) as JSON and exit")]
    #[arg(long)]
    pub list_presets: bool,
    #[arg(help = "Use the wallpaper's n-th candidate colour (0 = best) instead of the best one")]
    #[arg(long)]
    pub pick: Option<usize>,
    #[arg(help = "How many candidate colours to offer (each with a preview per variant)")]
    #[arg(long, default_value_t = 5)]
    pub candidates: usize,
    #[arg(help = "Write the JSON here (atomically) instead of printing it")]
    #[arg(long)]
    pub out: Option<PathBuf>,
    #[arg(help = "Echoed back in the JSON, so the shell knows which request a file answers")]
    #[arg(long, default_value = "")]
    pub tag: String,
}

#[derive(Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum Strategy {
    Auto,
    Vivid,
    Dominant,
}

#[derive(Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum Mode {
    Auto,
    Dark,
    Light,
}

#[derive(Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum Variant {
    TonalSpot,
    Vibrant,
    Expressive,
    Content,
    Fidelity,
    Neutral,
    Monochrome,
    Rainbow,
    FruitSalad,
}

impl Variant {
    pub const ALL: [Variant; 9] = [
        Variant::TonalSpot,
        Variant::Vibrant,
        Variant::Expressive,
        Variant::Content,
        Variant::Fidelity,
        Variant::Neutral,
        Variant::Monochrome,
        Variant::Rainbow,
        Variant::FruitSalad,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Variant::TonalSpot => "tonal-spot",
            Variant::Vibrant => "vibrant",
            Variant::Expressive => "expressive",
            Variant::Content => "content",
            Variant::Fidelity => "fidelity",
            Variant::Neutral => "neutral",
            Variant::Monochrome => "monochrome",
            Variant::Rainbow => "rainbow",
            Variant::FruitSalad => "fruit-salad",
        }
    }
}

#[derive(Subcommand)]
pub enum ConfigCmd {
    #[command(about = "Print a section, a key, or everything (JSON)")]
    Get { key: Option<String> },
    #[command(about = "Set section.key to a value (JSON, or plain text)")]
    Set { key: String, value: String },
    #[command(about = "Where config.json is")]
    Path,
    #[command(about = "Repair config.json if something damaged, deleted or reset it (the shell does this when it starts)")]
    Check,
    #[command(about = "Earlier versions of your settings, and what is different in each")]
    History,
    #[command(about = "Go back to an earlier version (1 = the one before now; see `najm config history`)")]
    Restore {
        #[arg(default_value_t = 1)]
        version: usize,
    },
    #[command(about = "Keep the settings as they are now as a version (the shell does this after a change)")]
    Snapshot,
}

#[derive(Subcommand)]
pub enum DevicesCmd {
    #[command(about = "USB devices plugged in now (JSON)")]
    List,
    #[command(about = "The same, with everything that is known about each: battery, storage, speed (JSON)")]
    Info,
    #[command(about = "Open a drive or phone in the file manager, by its port from the list")]
    Open { port: String },
    #[command(about = "Unmount a drive and switch it off")]
    Eject { port: String },
    #[command(about = "The launcher, with your devices beside the apps (again = close)")]
    Show,
    #[command(about = "Send a notification when a USB device is plugged in or removed, until stopped")]
    Watch {
        #[arg(long, help = "Not when one is removed")]
        no_removed: bool,
        #[arg(long, help = "Not for keyboards and mice")]
        no_inputs: bool,
        #[arg(long, hide = true)]
        shell: bool,
    },
}

#[derive(Subcommand)]
pub enum PluginCmd {
    #[command(about = "Every plugin: built-in, installed and in the catalog (JSON)")]
    List,
    #[command(about = "Install by id (from the catalog), a git link, or a folder with a plugin.json")]
    Install { target: String },
    #[command(about = "Remove a plugin, and what it saved unless --keep-data")]
    Uninstall {
        id: String,
        #[arg(long)]
        keep_data: bool,
    },
    #[command(about = "Get the newest version of one plugin, or of every plugin that has one")]
    Update { id: Option<String> },
    #[command(about = "Look for newer versions")]
    Check,
    #[command(about = "Switch an installed plugin on")]
    Enable { id: String },
    #[command(about = "Switch a plugin off (it stays installed)")]
    Disable { id: String },
    #[command(about = "The command that installs what a plugin needs, for this system")]
    Deps { id: String },
}
