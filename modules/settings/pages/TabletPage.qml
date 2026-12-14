import QtQuick
import QtQuick.Layouts
import ".."
import "../../../components"
import "../../../services"
import "../../../theme"

ColumnLayout {
    id: page
    property var host
    spacing: Theme.spacing.xl

    readonly property var cfg: Config.tablet
    Component.onCompleted: {
        Tablet.wanted++;
        Display.refresh();
    }
    Component.onDestruction: Tablet.wanted--

    readonly property var main: Display.monitors.find(m => m.name !== Tablet.output) ?? null

    // ── The two screens, side by side ─────────────────────────────────
    Rectangle {
        Layout.fillWidth: true
        implicitHeight: 210
        radius: Theme.radius.large
        color: Colors.surfaceContainer
        clip: true

        Item {
            id: stage
            anchors.centerIn: parent
            readonly property real k: 0.085
            readonly property real mw: (page.main ? page.main.width / page.main.scale : 1920) * k
            readonly property real mh: (page.main ? page.main.height / page.main.scale : 1080) * k
            readonly property real tw: page.cfg.width / page.cfg.scale * k
            readonly property real th: page.cfg.height / page.cfg.scale * k
            readonly property bool row: page.cfg.side === "left" || page.cfg.side === "right"
            width: row ? mw + tw + 10 : Math.max(mw, tw)
            height: row ? Math.max(mh, th) : mh + th + 10

            Rectangle {
                id: pc
                width: stage.mw
                height: stage.mh
                x: page.cfg.side === "left" ? stage.tw + 10 : stage.row ? 0 : (stage.width - width) / 2
                y: page.cfg.side === "above" ? stage.th + 10 : stage.row ? (stage.height - height) / 2 : 0
                radius: 10
                color: Colors.surfaceContainerHigh
                Column {
                    anchors.centerIn: parent
                    Icon {
                        anchors.horizontalCenter: parent.horizontalCenter
                        name: "desktop_windows"
                        font.pixelSize: 26
                        color: Colors.textOnSurfaceVariant
                    }
                    Txt {
                        text: page.main?.name ?? "Screen"
                        font.pixelSize: Theme.font.small
                        color: Colors.textOnSurfaceVariant
                    }
                }
            }
            Rectangle {
                width: stage.tw
                height: stage.th
                x: page.cfg.side === "right" ? stage.mw + 10 : page.cfg.side === "left" ? 0 : (stage.width - width) / 2
                y: page.cfg.side === "below" ? stage.mh + 10 : page.cfg.side === "above" ? 0 : (stage.height - height) / 2
                radius: 14
                color: Tablet.on ? Colors.primaryContainer : "transparent"
                border.width: 2
                border.color: Tablet.on ? Colors.primary : Colors.outlineVariant
                Behavior on color {
                    ColorAnimation {
                        duration: Theme.anim.medium
                    }
                }
                Column {
                    anchors.centerIn: parent
                    spacing: 2
                    Icon {
                        anchors.horizontalCenter: parent.horizontalCenter
                        name: "tablet_android"
                        fill: Tablet.on ? 1 : 0
                        font.pixelSize: 30
                        color: Tablet.on ? Colors.textOnPrimaryContainer : Colors.textOnSurfaceVariant
                    }
                    Txt {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: page.cfg.width + " × " + page.cfg.height
                        font.pixelSize: Theme.font.small
                        color: Tablet.on ? Colors.textOnPrimaryContainer : Colors.textOnSurfaceVariant
                    }
                }
            }
        }
    }

    Group {
        title: "Tablet as a second screen"
        note: "Sunshine streams a virtual screen to Moonlight on the tablet"
        ToggleRow {
            enabled: !Tablet.busy && Tablet.installed
            icon: "tablet_android"
            title: Tablet.busy ? (Tablet.on ? "Turning off…" : "Turning on…") : "Second screen"
            subtitle: !Tablet.installed ? "Sunshine isn't installed: NixOS services.sunshine.enable = true, then rebuild" : Tablet.error
                                                                                                                             !== "" ? Tablet.error :
                                                                                                                                      Tablet.on
                                                                                                                                      && Tablet.sunshine ?
                                                                                                                                      "Ready: open Moonlight on the tablet and tap this PC › Desktop" :
                                                                                                                                      Tablet.on ?
                                                                                                                                      "The screen is there; Sunshine is starting…" :
                                                                                                                                      "Off"
            checked: Tablet.on
            onToggled: Tablet.toggle()
        }
        SettingRow {
            icon: "link"
            title: "Pair the tablet (once)"
            subtitle: "Opens Sunshine in your browser: make a login the first time, then type the PIN Moonlight shows"
            clickable: true
            onClicked: Qt.openUrlExternally("https://localhost:47990/pin")
            Icon {
                name: "open_in_new"
                font.pixelSize: 20
                color: Colors.textOnSurfaceVariant
            }
        }
        SettingRow {
            visible: Tablet.addresses.length > 0
            icon: "lan"
            title: "If Moonlight doesn't see this PC"
            subtitle: "Tap + in Moonlight and type: " + Tablet.addresses.map(a => a.ip + (a.usb ? " (USB cable)" : "")).join("  ·  ")
        }
    }

    Group {
        title: "The screen"
        note: "Changes apply right away while it's on"
        SettingRow {
            icon: "view_quilt"
            title: "Where it sits"
            subtitle: "Move the mouse off that edge of " + (page.main?.name ?? "your screen") + " to reach it"
            Segmented {
                value: page.cfg.side
                options: [
                    {
                        key: "left",
                        name: "Left"
                    },
                    {
                        key: "right",
                        name: "Right"
                    },
                    {
                        key: "above",
                        name: "Above"
                    },
                    {
                        key: "below",
                        name: "Below"
                    }
                ]
                onPicked: k => page.cfg.side = k
            }
        }
        SettingRow {
            icon: "aspect_ratio"
            title: "Resolution"
            subtitle: "The Tab A9+ is 1920 × 1200; lower is lighter over Wi-Fi"
            extra: Flow {
                width: parent ? parent.width : 400
                spacing: 8
                Repeater {
                    model: [[1920, 1200], [1680, 1050], [1440, 900], [1280, 800]]
                    Chip {
                        required property var modelData
                        text: modelData[0] + " × " + modelData[1]
                        on: page.cfg.width === modelData[0] && page.cfg.height === modelData[1]
                        onClicked: {
                            page.cfg.width = modelData[0];
                            page.cfg.height = modelData[1];
                        }
                    }
                }
            }
        }
        SettingRow {
            icon: "speed"
            title: "Frame rate"
            subtitle: "Set the same in Moonlight. 90 is smoother on the A9+, and needs a good 5 GHz Wi-Fi or the cable"
            Segmented {
                value: String(page.cfg.refresh)
                options: [
                    {
                        key: "30",
                        name: "30"
                    },
                    {
                        key: "60",
                        name: "60"
                    },
                    {
                        key: "90",
                        name: "90"
                    }
                ]
                onPicked: k => page.cfg.refresh = +k
            }
        }
        SettingRow {
            icon: "zoom_in"
            title: "Scale"
            subtitle: "How big things look on the tablet"
            extra: Flow {
                width: parent ? parent.width : 400
                spacing: 8
                Repeater {
                    model: [1, 1.25, 1.5, 1.75, 2]
                    Chip {
                        required property real modelData
                        text: Math.round(modelData * 100) + "%"
                        on: Math.abs(page.cfg.scale - modelData) < 0.01
                        onClicked: page.cfg.scale = modelData
                    }
                }
            }
        }
    }

    Group {
        title: "In Moonlight, on the tablet"
        SettingRow {
            icon: "settings"
            title: "Moonlight's settings (gear icon)"
            subtitle: "Resolution: " + page.cfg.width + " × " + page.cfg.height + " (or Native) · Frame rate: " + page.cfg.refresh
                      + " FPS · Touch: turn off “Use touchscreen as a virtual trackpad” so a tap clicks where you touch"
        }
        SettingRow {
            icon: "usb"
            title: "Over a USB cable"
            subtitle: "Plug the tablet in, turn on Settings › Connections › Mobile hotspot and tethering › USB tethering, then add this PC in Moonlight by the address marked USB above"
        }
    }

    component Chip: Rectangle {
        id: chip
        property string text
        property bool on: false
        signal clicked
        width: cl.implicitWidth + 26
        height: 36
        radius: on ? 12 : 18
        color: on ? Colors.primary : cm.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainer
        Behavior on radius {
            Anim {
                type: "island"
            }
        }
        Txt {
            id: cl
            anchors.centerIn: parent
            text: chip.text
            font.weight: Font.DemiBold
            color: chip.on ? Colors.textOnPrimary : Colors.textOnSurface
        }
        MouseArea {
            id: cm
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: chip.clicked()
        }
    }
}
