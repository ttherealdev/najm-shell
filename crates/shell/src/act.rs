use crate::services::apps::App;
use crate::services::audio::{Audio, Target};
use crate::services::emoji::Emojis;
use crate::services::media::{self, Player};
use crate::services::stored::{LayoutNames, Notes};
use crate::services::{hypr::Desk, links, screen::Lamps, tray, weather::Weather};
use crate::theme::Palette;
use najm_core::config::Config;
use std::path::PathBuf;
use std::sync::{Arc, mpsc};

#[derive(Clone)]
pub enum Act {
    Settings(Arc<Config>),
    Palette(Arc<Palette>),
    Desk(Arc<Desk>),
    Reloaded,
    LightsOut,
    Audio(Arc<Audio>),
    Links(Arc<links::Links>),
    Lamps(Arc<Lamps>),
    Weather(Arc<Weather>),
    Media(Arc<[Player]>),
    Art(String, PathBuf, Option<Arc<Palette>>),
    Tray(Arc<[tray::Item]>),
    TrayMenu((String, String), Arc<[tray::Entry]>),
    Tablet(String),
    Notes(Arc<Notes>),
    Apps(Arc<[Arc<App>]>),
    LayoutNames(Arc<LayoutNames>),
    Emojis(Arc<Emojis>),
    // NOTE: Which row of ticks it belongs to: a new one starts when the seconds are wanted, or no longer.
    Tick(u32),
    News(crate::services::News),
    Notif(crate::notifs::Do),
    Ipc(Arc<[String]>, mpsc::Sender<String>),

    Away,
    Quick(crate::quick::Do),
    Calculator(crate::calculator::Do),
    Gadgets(crate::gadgets::Do),
    Launcher(crate::launcher::Do),
    Wall(crate::wallpaper::Do),
    Lock(crate::lock::Do),
    Player(crate::player::Do),
    WinMenu(crate::winmenu::Do),
    Clip(crate::clip::Do),
    Emoji(crate::emoji::Do),
    Monitor(crate::monitor::Do),
    Capture(crate::capture::Do),
    Overview(crate::overview::Do),
    Plugin(crate::plugins::Do),
    Prefs(crate::prefs::Do),
    KeepTuned(u32),
    OpenPlugin(String),
    SaveReplay,
    TrayDo(crate::bar::tray::Do),
    Ask(tray::Do),
    Play(media::Do),
    Workspace(i32),
    VolumeBy(i32),
    Volume(Target, f32),
    Mute(Target, bool),
    UseDevice(bool, String),
    Link(links::Do),
    NextLayout,
    UseLayout(usize),
    ToggleCaffeine,
    ToggleNight,
    ToggleQuiet,
    ToggleGame,
    ToggleTablet,
    Brightness(f32),
    BrightnessOf(String, f32),
    Power(&'static str),
    Open(&'static str),
    OpenPage(&'static str),

    Set(
        &'static str,
        Arc<serde_json::Map<String, serde_json::Value>>,
    ),

    OsdWake,
    OsdHide(u32),
    LoadNotes,
    LoadLayouts,
    SaveNotes(Arc<Notes>),
    AskWeather(bool),
    KeepBrightness(u32),
    Unpair(String),
    // NOTE: How connecting or pairing went; with words when it didn't work.
    Tried(String, Option<String>),
    Asked(Option<links::Question>),
    UseHeadset(String, String),
    LookedLong(u32),
    TurnedLong(u32),
}
