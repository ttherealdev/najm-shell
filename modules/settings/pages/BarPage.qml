import QtQuick
import QtQuick.Layouts
import ".."
import "../../../components"
import "../../../services"
import "../../../theme"

ColumnLayout {
    property var host
    spacing: Theme.spacing.xl

    Group {
        title: "Layout"
        note: "Where the three islands sit on the top edge"
        SettingRow {
            icon: Config.bar.layout === "left" ? "align_horizontal_left" : Config.bar.layout === "right" ? "align_horizontal_right" :
                                                                                                           Config.bar.layout === "center"
                                                                                                           ? "align_horizontal_center" :
                                                                                                             Config.bar.layout === "inset"
                                                                                                             ? "padding" : "width_full"
            title: "Islands"
            part: "bar"
            subtitle: Config.bar.layout === "left" ? "All three together on the left" : Config.bar.layout === "right" ? "All three together on the right" :
                                                                                                                        Config.bar.layout
                                                                                                                        === "center"
                                                                                                                        ? "Together, around the clock" :
                                                                                                                          Config.bar.layout
                                                                                                                          === "inset"
                                                                                                                          ? "In from the edges" :
                                                                                                                            "At the edges, the clock in the middle"
            Segmented {
                value: Config.bar.layout
                options: [
                    {
                        key: "spread",
                        name: "Edges",
                        icon: "width_full"
                    },
                    {
                        key: "inset",
                        name: "Inset",
                        icon: "padding"
                    },
                    {
                        key: "left",
                        name: "Left",
                        icon: "align_horizontal_left"
                    },
                    {
                        key: "center",
                        name: "Centre",
                        icon: "align_horizontal_center"
                    },
                    {
                        key: "right",
                        name: "Right",
                        icon: "align_horizontal_right"
                    }
                ]
                onPicked: k => Config.bar.layout = k
            }
        }
        SliderSetting {
            visible: Config.bar.layout === "inset"
            icon: "padding"
            title: "Distance from the edges"
            part: "bar"
            from: 0
            to: 600
            step: 10
            unit: " px"
            value: Config.bar.inset
            onMoved: v => Config.bar.inset = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        SliderSetting {
            visible: ["center", "left", "right"].includes(Config.bar.layout)
            icon: "space_bar"
            title: "Space between the islands"
            part: "bar"
            from: 0
            to: 80
            step: 2
            unit: " px"
            value: Config.bar.islandGap
            onMoved: v => Config.bar.islandGap = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        ToggleRow {
            icon: "swap_horiz"
            title: "Swap sides"
            subtitle: "Workspaces on the right, status icons on the left"
            part: "bar"
            checked: Config.bar.mirror
            onToggled: Config.bar.mirror = !Config.bar.mirror
        }
        ToggleRow {
            icon: "blur_on"
            title: "Shadow"
            subtitle: "Under the bar, the frame and every panel"
            checked: Config.bar.shadow
            onToggled: Config.bar.shadow = !Config.bar.shadow
        }
    }

    Group {
        title: "Size"
        SliderSetting {
            icon: "height"
            title: "Height"
            subtitle: "Windows move down to make room"
            from: 32
            to: 56
            unit: " px"
            value: Config.bar.height
            onMoved: v => Config.bar.height = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        SliderSetting {
            icon: "rounded_corner"
            title: "Corners"
            subtitle: "The round bottom corners of each island"
            from: 6
            to: 28
            unit: " px"
            value: Config.bar.radius
            onMoved: v => Config.bar.radius = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
    }

    Group {
        title: "Pills"
        note: Theme.bar.style === "pills" ? "" : "Only for the Pills style"
        SliderSetting {
            enabled: Theme.bar.style === "pills"
            icon: "vertical_align_top"
            title: "Float gap"
            subtitle: "How far the pills float off the frame"
            from: 0
            to: 20
            unit: " px"
            value: Config.bar.gap
            onMoved: v => Config.bar.gap = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
    }

    Group {
        title: "Panels"
        note: "How quick settings, the window menu and notifications come out of the bar"
        SettingRow {
            icon: "view_agenda"
            title: "Panel style"
            subtitle: Config.bar.panels === "morph" ? "The island itself grows into the panel" : "The panel melts out from under the island"
            Segmented {
                value: Config.bar.panels
                options: [
                    {
                        key: "morph",
                        name: "Morph",
                        icon: "expand_content"
                    },
                    {
                        key: "melt",
                        name: "Melt",
                        icon: "water_drop"
                    }
                ]
                onPicked: k => Config.bar.panels = k
            }
        }
    }

    Group {
        title: "Quick panel"
        note: "Wi-Fi, Bluetooth, sound and battery, out of the bar's status icons"
        SettingRow {
            icon: "ads_click"
            title: "Opens on"
            subtitle: Config.bar.popouts === "press" ? "Press a status icon; click elsewhere to close" :
                                                       "Rest the pointer on the status icons; pressing pins it open"
            Segmented {
                value: Config.bar.popouts
                options: [
                    {
                        key: "hover",
                        name: "Hover",
                        icon: "mouse"
                    },
                    {
                        key: "press",
                        name: "Press",
                        icon: "touch_app"
                    }
                ]
                onPicked: k => Config.bar.popouts = k
            }
        }
        SliderSetting {
            visible: Config.bar.popouts !== "press"
            icon: "timer"
            title: "Hover delay"
            from: 0
            to: 600
            step: 20
            value: Config.bar.popoutDelay
            unit: " ms"
            onMoved: v => Config.bar.popoutDelay = v
        }
    }

    Group {
        title: "Left island"
        SettingRow {
            icon: "apps"
            title: "Launcher logo"
            subtitle: "The logo that opens the launcher"
            clickable: true
            onClicked: Config.bar.showLogo = !Config.bar.showLogo
            Switch {
                checked: Config.bar.showLogo
                onToggled: Config.bar.showLogo = !Config.bar.showLogo
            }
        }
        SliderSetting {
            icon: "grid_view"
            title: "Workspaces shown"
            subtitle: "At least this many; more appear when they have windows"
            from: 1
            to: 10
            step: 1
            value: Config.bar.workspaces
            onMoved: v => Config.bar.workspaces = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        SettingRow {
            icon: "bubble_chart"
            title: "Jelly workspace pill"
            subtitle: "The active pill stretches thin as it slides, then springs back"
            clickable: true
            onClicked: Config.bar.wsJelly = !Config.bar.wsJelly
            Switch {
                checked: Config.bar.wsJelly
                onToggled: Config.bar.wsJelly = !Config.bar.wsJelly
            }
        }
        SettingRow {
            icon: "swap_vert"
            title: "Scroll to switch"
            subtitle: "Scrolling on the workspaces moves between them"
            clickable: true
            onClicked: Config.bar.wsScroll = !Config.bar.wsScroll
            Switch {
                checked: Config.bar.wsScroll
                onToggled: Config.bar.wsScroll = !Config.bar.wsScroll
            }
        }
        SettingRow {
            icon: "title"
            title: "Window title"
            subtitle: "The focused app and its title"
            clickable: true
            onClicked: Config.bar.showTitle = !Config.bar.showTitle
            Switch {
                checked: Config.bar.showTitle
                onToggled: Config.bar.showTitle = !Config.bar.showTitle
            }
        }
        SliderSetting {
            visible: Config.bar.showTitle
            icon: "width"
            title: "Title width"
            from: 60
            to: 400
            step: 10
            unit: " px"
            value: Config.bar.titleWidth
            onMoved: v => Config.bar.titleWidth = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
    }

    Group {
        title: "Right island"
        ToggleRow {
            icon: "apps"
            title: "App tray"
            subtitle: "Discord, Steam, OpenRGB… click the app, right-click its menu"
            checked: Config.bar.tray
            onToggled: Config.bar.tray = !Config.bar.tray
        }
        SliderSetting {
            visible: Config.bar.tray
            icon: "more_horiz"
            title: "Tray icons before folding"
            from: 1
            to: 12
            step: 1
            value: Config.bar.trayMax
            onMoved: v => Config.bar.trayMax = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        ToggleRow {
            visible: Config.bar.tray
            icon: "visibility"
            title: "Show idle ones too"
            subtitle: "Apps that say there's nothing to show"
            checked: Config.bar.trayPassive
            onToggled: Config.bar.trayPassive = !Config.bar.trayPassive
        }
        SliderSetting {
            icon: "space_bar"
            title: "Gap between items"
            subtitle: "Space between the icons in the right island"
            from: 0
            to: 16
            step: 1
            unit: " px"
            value: Config.bar.rightGap
            onMoved: v => Config.bar.rightGap = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        SettingRow {
            icon: "percent"
            title: "Percentages"
            subtitle: "Volume and battery numbers next to their icons"
            clickable: true
            onClicked: Config.bar.showLabels = !Config.bar.showLabels
            Switch {
                checked: Config.bar.showLabels
                onToggled: Config.bar.showLabels = !Config.bar.showLabels
            }
        }
        SettingRow {
            icon: "coffee"
            title: "Mode icons"
            subtitle: "A coffee or gamepad shows while caffeine or game mode is on"
            clickable: true
            onClicked: Config.bar.indicators = !Config.bar.indicators
            Switch {
                checked: Config.bar.indicators
                onToggled: Config.bar.indicators = !Config.bar.indicators
            }
        }
    }
}
