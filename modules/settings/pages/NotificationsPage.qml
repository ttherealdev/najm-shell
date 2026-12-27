import QtQuick
import QtQuick.Layouts
import Quickshell
import ".."
import "../../../components"
import "../../../services"
import "../../../theme"

ColumnLayout {
    id: page
    property var host
    spacing: Theme.spacing.xl

    Group {
        title: "Pop-ups"
        note: "Click the bell or Super + N for the centre"
        ToggleRow {
            icon: "do_not_disturb_on"
            title: "Do not disturb"
            subtitle: "No pop-ups; critical ones still come, everything waits in the centre"
            checked: Config.notifs.dnd
            onToggled: Notifs.toggleDnd()
        }
        SettingRow {
            icon: "vertical_align_top"
            title: "Pop up from"
            subtitle: "They melt out of that island"
            Segmented {
                value: Config.notifs.popupAt
                options: [
                    {
                        key: "left",
                        name: "Left",
                        icon: "west"
                    },
                    {
                        key: "clock",
                        name: "Clock",
                        icon: "schedule"
                    },
                    {
                        key: "right",
                        name: "Right",
                        icon: "east"
                    }
                ]
                onPicked: k => Config.notifs.popupAt = k
            }
        }
        SliderSetting {
            icon: "timer"
            title: "Stay for"
            from: 2
            to: 20
            step: 1
            unit: " s"
            value: Config.notifs.timeout
            onMoved: v => Config.notifs.timeout = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        SliderSetting {
            icon: "stacks"
            title: "At most at once"
            from: 1
            to: 5
            step: 1
            value: Config.notifs.maxPopups
            onMoved: v => Config.notifs.maxPopups = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        ToggleRow {
            icon: "priority_high"
            title: "Critical ones stay"
            subtitle: "Until you close them"
            checked: Config.notifs.criticalStays
            onToggled: Config.notifs.criticalStays = !Config.notifs.criticalStays
        }
        ToggleRow {
            icon: "visibility_off"
            title: "Private pop-ups"
            subtitle: "Show only the app; read it in the centre"
            checked: Config.notifs.privacy
            onToggled: Config.notifs.privacy = !Config.notifs.privacy
        }
        ToggleRow {
            icon: "image"
            title: "Pictures"
            subtitle: "Avatars and previews the app sends"
            checked: Config.notifs.showImages
            onToggled: Config.notifs.showImages = !Config.notifs.showImages
        }
        SettingRow {
            icon: "science"
            title: "Try it"
            subtitle: "Send a test notification"
            clickable: true
            onClicked: Quickshell.execDetached(["notify-send", "-a", "najm", "-A", "ok=Nice", "Hello", "This is how a pop-up looks"])
        }
    }

    Group {
        title: "USB devices"
        note: "With buttons to open or eject a drive"
        ToggleRow {
            icon: "usb"
            title: "Tell me when I plug something in"
            checked: Config.devices.usb
            onToggled: Config.devices.usb = !Config.devices.usb
        }
        ToggleRow {
            visible: Config.devices.usb
            icon: "usb_off"
            title: "And when I unplug it"
            checked: Config.devices.usbRemoved
            onToggled: Config.devices.usbRemoved = !Config.devices.usbRemoved
        }
        ToggleRow {
            visible: Config.devices.usb
            icon: "keyboard"
            title: "Keyboards and mice too"
            checked: Config.devices.usbInputs
            onToggled: Config.devices.usbInputs = !Config.devices.usbInputs
        }
    }

    Group {
        title: "Volume & brightness pop-up"
        note: "A small level that melts out of the frame when you change them"
        ToggleRow {
            icon: "tune"
            title: "Show it"
            checked: Config.osd.enabled
            onToggled: Config.osd.enabled = !Config.osd.enabled
        }
        SettingRow {
            visible: Config.osd.enabled
            icon: "place_item"
            title: "Where"
            subtitle: Config.osd.position === "right" ? "A tall bar on the right edge" : "A wide bar at the bottom edge"
            Segmented {
                value: Config.osd.position
                options: [
                    {
                        key: "bottom",
                        name: "Bottom",
                        icon: "call_to_action"
                    },
                    {
                        key: "right",
                        name: "Right",
                        icon: "view_sidebar"
                    }
                ]
                onPicked: k => Config.osd.position = k
            }
        }
        ToggleRow {
            visible: Config.osd.enabled
            icon: "volume_up"
            title: "Volume and microphone"
            checked: Config.osd.volume
            onToggled: Config.osd.volume = !Config.osd.volume
        }
        ToggleRow {
            visible: Config.osd.enabled
            icon: "brightness_6"
            title: "Brightness"
            checked: Config.osd.brightness
            onToggled: Config.osd.brightness = !Config.osd.brightness
        }
        ToggleRow {
            visible: Config.osd.enabled
            icon: "keyboard"
            title: "Keyboard layout"
            subtitle: "When you switch between your layouts"
            checked: Config.osd.keyboard
            onToggled: Config.osd.keyboard = !Config.osd.keyboard
        }
        SliderSetting {
            visible: Config.osd.enabled
            icon: "timer"
            title: "Stays for"
            from: 600
            to: 4000
            step: 100
            shownScale: 0.001
            decimals: 1
            unit: " s"
            resetTo: 1400
            value: Config.osd.timeout
            onMoved: v => Config.osd.timeout = v
            onDraggingChanged: if (page.host)
                                   page.host.dragging = dragging
        }
    }

    Group {
        title: "Muted apps"
        note: (Config.notifs.muted ?? []).length ? "They never pop up, but stay in the centre" :
                                                   "Right-click an app in the centre's filters to mute it"
        Repeater {
            model: Config.notifs.muted ?? []
            SettingRow {
                required property var modelData
                icon: "notifications_off"
                title: modelData
                IconButton {
                    icon: "close"
                    onClicked: Notifs.toggleMute(modelData)
                }
            }
        }
    }

    Group {
        title: "History"
        ToggleRow {
            icon: "history"
            title: "Keep them"
            subtitle: "In the centre after they pop, and after restarts"
            checked: Config.notifs.history
            onToggled: Config.notifs.history = !Config.notifs.history
        }
        SettingRow {
            icon: "delete_sweep"
            title: "Clear the history"
            subtitle: Notifs.list.length + " kept"
            clickable: true
            onClicked: Notifs.clear("")
        }
    }

    Group {
        title: "Clipboard"
        note: "Super + V, or >clip in the launcher"
        ToggleRow {
            icon: "content_paste"
            title: "Remember what you copy"
            subtitle: "Text and pictures; password managers are skipped"
            checked: Config.clip.enabled
            onToggled: Config.clip.enabled = !Config.clip.enabled
        }
        SliderSetting {
            icon: "format_list_numbered"
            title: "Keep"
            from: 20
            to: 1000
            step: 10
            unit: " items"
            value: Config.clip.max
            onMoved: v => Config.clip.max = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        SettingRow {
            icon: "delete_sweep"
            title: "Clear the clipboard history"
            subtitle: "Pinned ones stay"
            clickable: true
            onClicked: Clip.clear()
        }
    }
}
