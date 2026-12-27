use crate::services::apps::App;
use crate::services::audio::{Audio, Target};
use crate::services::emoji::Emojis;
use crate::services::media::{self, Player};
use crate::services::stored::{LayoutNames, Notes};
use crate::services::{hypr::Desk, links, tray, screen::Lamps, weather::Weather};
use crate::theme::Palette;
use najm_core::config::Config;
use std::path::PathBuf;
use std::sync::{Arc, mpsc};

/// Everything that can happen. What a service found out, what the user did.
#[derive(Clone)]
pub enum Act {
    // ── From the services ──
    Settings(Arc<Config>),
    Palette(Arc<Palette>),
    Desk(Arc<Desk>),
    /// Hyprland read its config again
    Reloaded,
    /// The lights had time to fade
    LightsOut,
    Audio(Arc<Audio>),
    Links(Arc<links::Links>),
    Lamps(Arc<Lamps>),
    Weather(Arc<Weather>),
    /// The players there are
    Media(Arc<[Player]>),
    /// A song's picture: its address, the file, and the colours in it once they are known
    Art(String, PathBuf, Option<Arc<Palette>>),
    Tray(Arc<[tray::Item]>),
    /// The menu of an item
    TrayMenu((String, String), Arc<[tray::Entry]>),
    /// Switching the tablet on or off is done; what went wrong, if anything
    Tablet(String),
    Notes(Arc<Notes>),
    Apps(Arc<[Arc<App>]>),
    LayoutNames(Arc<LayoutNames>),
    Emojis(Arc<Emojis>),
    Minute,
    /// How the app itself can hear back from work it starts
    News(crate::services::News),
    Notif(crate::notifs::Do),
    /// A command from outside, and where the answer goes
    Ipc(Arc<[String]>, mpsc::Sender<String>),

    // ── From the user ──
    /// Outside everything that is open
    Away,
    Quick(crate::quick::Do),
    Launcher(crate::launcher::Do),
    Wall(crate::wallpaper::Do),
    Lock(crate::lock::Do),
    Player(crate::player::Do),
    WinMenu(crate::winmenu::Do),
    Clip(crate::clip::Do),
    Emoji(crate::emoji::Do),
    Monitor(crate::monitor::Do),
    Capture(crate::capture::Do),
    Plugin(crate::plugins::Do),
    Prefs(crate::prefs::Do),
    /// What was tuned last stays (if it still is the last)
    KeepTuned(u32),
    /// Its page in the settings
    OpenPlugin(String),
    /// Keep the last seconds that were filmed
    SaveReplay,
    TrayDo(crate::bar::tray::Do),
    /// Tell an item in the tray
    Ask(tray::Do),
    /// Tell the player that is on
    Play(media::Do),
    Workspace(i32),
    VolumeBy(i32),
    Volume(Target, f32),
    Mute(Target, bool),
    /// An output (true) or an input, by its key
    UseDevice(bool, String),
    Link(links::Do),
    NextLayout,
    UseLayout(usize),
    ToggleCaffeine,
    ToggleNight,
    /// Do not disturb
    ToggleQuiet,
    ToggleGame,
    ToggleTablet,
    /// Of the screen in use, 0 to 1
    Brightness(f32),
    /// Of this screen, without a word about it
    BrightnessOf(String, f32),
    /// Log out, restart…
    Power(&'static str),
    /// One of najm's windows
    Open(&'static str),
    /// A page of the settings
    OpenPage(&'static str),

    /// Change settings: a section, and what in it
    Set(&'static str, Arc<serde_json::Map<String, serde_json::Value>>),

    // ── The app to itself ──
    /// The pop-up may say something from now on; it has said it long enough
    OsdWake,
    OsdHide(u32),
    LoadNotes,
    LoadLayouts,
    SaveNotes(Arc<Notes>),
    /// Ask for the weather; `true` for "not the one you still have"
    AskWeather(bool),
    /// The brightness has stood still for a moment (if this is still the last change)
    KeepBrightness(u32),
    /// A device that didn't answer by now won't
    Unpair(String),
}
