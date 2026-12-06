.import M3Shapes 1.0 as M3

function tabs() {
    return [
        { key: "look", group: "Settings", title: "Appearance", subtitle: "Frame, bar, windows, glass, motion", icon: "palette",
          shape: M3.MaterialShape.Flower },
        { key: "wallpaper", group: "Settings", title: "Wallpaper & colours", subtitle: "Pictures, animated, scheme", icon: "wallpaper",
          shape: M3.MaterialShape.Arch },
        { key: "panels", group: "Settings", title: "Launcher & player", subtitle: "Apps, commands, music", icon: "apps",
          shape: M3.MaterialShape.Cookie4Sided },
        { key: "notifs", group: "Settings", title: "Notifications", subtitle: "Pop-ups, do not disturb, clipboard", icon: "notifications",
          shape: M3.MaterialShape.Sunny },
        { key: "connect", group: "Settings", title: "Connections", subtitle: "Wi-Fi, Bluetooth, Ethernet", icon: "wifi",
          shape: M3.MaterialShape.SoftBurst },
        { key: "sound", group: "Settings", title: "Sound", subtitle: "Output, microphone, apps", icon: "volume_up",
          shape: M3.MaterialShape.Sunny },
        { key: "power", group: "Settings", title: "Power & capture", subtitle: "Profiles, lock, screenshots", icon: "power_settings_new",
          shape: M3.MaterialShape.Cookie6Sided },
        { key: "input", group: "Settings", title: "Keyboard & input", subtitle: "Layouts, region, shortcuts", icon: "keyboard",
          shape: M3.MaterialShape.Pill },
        { key: "apps", group: "Settings", title: "Default apps", subtitle: "Browser, terminal, files, editor, viewers", icon: "apps",
          shape: M3.MaterialShape.Clover4Leaf },
        { key: "about", group: "Settings", title: "About", subtitle: "Config file, reset", icon: "info",
          shape: M3.MaterialShape.Clover4Leaf }
    ];
}

function all() {
    return [
        { key: "frame", tab: "look", title: "Frame & bar", subtitle: "Style, frame, melt", icon: "crop_free",
          shape: M3.MaterialShape.Flower, source: "pages/FramePage.qml", preview: true },
        { key: "bar", tab: "look", title: "Bar", subtitle: "Height, corners, spacing", icon: "toolbar",
          shape: M3.MaterialShape.Pill, source: "pages/BarPage.qml", preview: true },
        { key: "wallpaper", tab: "wallpaper", title: "Wallpaper & colours", subtitle: "Pictures, animated, scheme", icon: "wallpaper",
          shape: M3.MaterialShape.Arch, source: "pages/WallpaperPage.qml" },
        { key: "glass", tab: "look", title: "Windows & glass", subtitle: "Corners, gaps, opacity, blur, shadow", icon: "blur_on",
          shape: M3.MaterialShape.Gem, source: "pages/LookPage.qml" },
        { key: "motion", tab: "look", title: "Motion", subtitle: "How fast things move", icon: "animation",
          shape: M3.MaterialShape.SoftBurst, source: "pages/MotionPage.qml", preview: true },

        { key: "launcher", tab: "panels", title: "Launcher", subtitle: "Apps and > commands, from the bottom", icon: "apps",
          shape: M3.MaterialShape.Cookie4Sided, source: "pages/LauncherPage.qml", preview: true },
        { key: "player", tab: "panels", title: "Music player", subtitle: "Opening, jelly, cover", icon: "music_note",
          shape: M3.MaterialShape.Sunny, source: "pages/PlayerPage.qml", preview: true },
        { key: "notifications", tab: "notifs", title: "Notifications", subtitle: "Pop-ups, do not disturb, clipboard", icon: "notifications",
          shape: M3.MaterialShape.Cookie4Sided, source: "pages/NotificationsPage.qml" },

        { key: "connections", tab: "connect", title: "Connections", subtitle: "Wi-Fi, Bluetooth, Ethernet", icon: "wifi",
          shape: M3.MaterialShape.SoftBurst, source: "pages/ConnectionsPage.qml" },
        { key: "sound", tab: "sound", title: "Sound", subtitle: "Output, microphone, apps", icon: "volume_up",
          shape: M3.MaterialShape.Sunny, source: "pages/SoundPage.qml" },
        { key: "power", tab: "power", title: "Power & lock", subtitle: "Profiles, caffeine, game mode, idle, lock screen", icon: "power_settings_new",
          shape: M3.MaterialShape.Cookie6Sided, source: "pages/PowerPage.qml" },
        { key: "capture", tab: "power", title: "Screenshot & record", subtitle: "Capture, recording, instant replay", icon: "screenshot_region",
          shape: M3.MaterialShape.Cookie9Sided, source: "pages/CapturePage.qml" },
        { key: "apps", tab: "apps", title: "Default apps", subtitle: "Browser, terminal, files, editor, viewers", icon: "apps",
          shape: M3.MaterialShape.Clover4Leaf, source: "pages/AppsPage.qml" },
        { key: "about", tab: "about", title: "About", subtitle: "Config file, reset", icon: "info",
          shape: M3.MaterialShape.Clover4Leaf, source: "pages/AboutPage.qml" },

        { key: "keyboard", tab: "input", title: "Keyboard", subtitle: "Layouts, the switch key, key repeat", icon: "keyboard",
          shape: M3.MaterialShape.Pill, source: "pages/KeyboardPage.qml" },
        { key: "region", tab: "input", title: "Region & time", subtitle: "Time zone, clock, date", icon: "public",
          shape: M3.MaterialShape.Sunny, source: "pages/RegionPage.qml" },
        { key: "shortcuts", tab: "input", title: "Shortcuts", subtitle: "Every keybind; press new keys to change one", icon: "keyboard_command_key",
          shape: M3.MaterialShape.Cookie6Sided, source: "pages/ShortcutsPage.qml" }
    ].map(p => Object.assign({ group: tabs().find(t => t.key === p.tab).title }, p));
}
