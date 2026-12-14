import QtQuick
import QtQuick.Layouts
import ".."
import "../../../components"
import "../../../theme"

ColumnLayout {
    property var host
    spacing: Theme.spacing.xl

    Group {
        title: "Opening"
        SettingRow {
            icon: "back_hand"
            title: "Open on hover"
            subtitle: "Rest the pointer on the middle of the bottom edge. Off: drag it up, or use the shortcut"
            clickable: true
            onClicked: Config.launcher.hoverOpen = !Config.launcher.hoverOpen
            Switch {
                checked: Config.launcher.hoverOpen
                onToggled: Config.launcher.hoverOpen = !Config.launcher.hoverOpen
            }
        }
        SliderSetting {
            enabled: Config.launcher.hoverOpen
            icon: "timer"
            title: "Hover delay"
            subtitle: "Longer = brushing past the bottom edge does nothing"
            from: 0
            to: 800
            step: 10
            unit: " ms"
            value: Config.launcher.hoverDelay
            onMoved: v => Config.launcher.hoverDelay = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
    }
    Group {
        title: "Look"
        SettingRow {
            icon: "category"
            title: "Categories"
            subtitle: "Chips above the search: Internet, Develop, Games, …"
            clickable: true
            onClicked: Config.launcher.categories = !Config.launcher.categories
            Switch {
                checked: Config.launcher.categories
                onToggled: Config.launcher.categories = !Config.launcher.categories
            }
        }
        SettingRow {
            icon: "auto_awesome"
            title: "Pop in"
            subtitle: "Apps pop in one after another when it opens"
            clickable: true
            onClicked: Config.launcher.popIn = !Config.launcher.popIn
            Switch {
                checked: Config.launcher.popIn
                onToggled: Config.launcher.popIn = !Config.launcher.popIn
            }
        }
    }
    Group {
        title: "Wallpaper picker"
        note: "Type >wall in the launcher, or bind najm ipc wallpaper pick"
        SettingRow {
            icon: "wallpaper"
            title: "Opens as"
            subtitle: Config.launcher.wallStyle === "gallery" ? "Full screen slanted cards with colour filters" : Config.launcher.wallStyle
                                                                === "dock"
                                                                ? "A strip of thumbnails at the bottom; they swell under the pointer" :
                                                                  "A wide panel that drops from the clock"
            Segmented {
                value: Config.launcher.wallStyle
                options: [
                    {
                        key: "gallery",
                        name: "Gallery",
                        icon: "view_carousel"
                    },
                    {
                        key: "clock",
                        name: "From the clock",
                        icon: "schedule"
                    },
                    {
                        key: "dock",
                        name: "Dock strip",
                        icon: "call_to_action"
                    }
                ]
                onPicked: k => Config.launcher.wallStyle = k
            }
        }
        ToggleRow {
            icon: "preview"
            title: "Preview on the desktop"
            subtitle: "The wallpaper you rest on shows behind; Esc puts yours back"
            checked: Config.launcher.wallPreview
            onToggled: Config.launcher.wallPreview = !Config.launcher.wallPreview
        }
    }
    Group {
        title: "Search for more"
        note: "Start what you type with one of these"
        ToggleRow {
            icon: "calculate"
            title: "Maths"
            subtitle: "Type a sum like 2^10/3 or sqrt(2)*pi and Enter copies the answer. Start with = to force it"
            checked: Config.launcher.calc
            onToggled: Config.launcher.calc = !Config.launcher.calc
        }
        ToggleRow {
            icon: "mood"
            title: ":  Emoji"
            subtitle: ":fire finds 🔥; Enter copies it. The full picker is Super + ."
            checked: Config.launcher.emoji
            onToggled: Config.launcher.emoji = !Config.launcher.emoji
        }
        ToggleRow {
            icon: "folder_open"
            title: "/  Files"
            subtitle: "/ report finds files and folders in your home; Enter opens"
            checked: Config.launcher.files
            onToggled: Config.launcher.files = !Config.launcher.files
        }
    }
    Group {
        title: "Keys"
        SettingRow {
            icon: "keyboard"
            title: "In the launcher"
            subtitle: "Type to search · arrows move · Tab category · Enter open · > commands · : emoji · / files · = maths · Esc clears, then closes"
        }
    }
}
