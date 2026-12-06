import QtQuick
import QtQuick.Layouts
import Quickshell.Services.Pipewire
import "../../components"
import "../settings"
import "../../services"
import "../../theme"

Item {
    id: root
    signal openSettings(string page)
    signal done
    property bool compact: false
    implicitWidth: 400
    implicitHeight: col.implicitHeight + 32

    ColumnLayout {
        id: col
        anchors {
            left: parent.left
            right: parent.right
            top: parent.top
            margins: 16
        }
        spacing: 10

        RowLayout {
            Layout.fillWidth: true
            z: 5
            spacing: 6

            Rectangle {
                id: group
                visible: Power.profilesAvailable
                readonly property var options: [
                    {
                        key: "power-saver",
                        name: "Saver",
                        icon: "energy_savings_leaf"
                    },
                    {
                        key: "balanced",
                        name: "Balanced",
                        icon: "balance"
                    }
                ].concat(Power.hasPerformance ? [
                                                    {
                                                        key: "performance",
                                                        name: "Performance",
                                                        icon: "bolt"
                                                    }
                                                ] : [])
                implicitWidth: segs.implicitWidth + 8
                implicitHeight: 44
                radius: 22
                color: Colors.surfaceContainerHigh
                Row {
                    id: segs
                    anchors.centerIn: parent
                    spacing: 2
                    Repeater {
                        model: group.options
                        delegate: Rectangle {
                            id: seg
                            required property var modelData
                            readonly property bool on: Power.profile === modelData.key
                            width: on ? segLabel.implicitWidth + 50 : 40
                            height: 36
                            radius: 18
                            color: on ? Colors.primary : segHover.hovered ? Colors.surfaceContainerHighest : "transparent"
                            clip: true
                            Behavior on width {
                                Anim {
                                    type: "island"
                                }
                            }
                            Behavior on color {
                                ColorAnimation {
                                    duration: Theme.anim.medium
                                }
                            }
                            Icon {
                                id: segIcon
                                x: seg.on ? 12 : (seg.width - width) / 2
                                anchors.verticalCenter: parent.verticalCenter
                                name: seg.modelData.icon
                                fill: seg.on ? 1 : 0
                                font.pixelSize: 19
                                color: seg.on ? Colors.textOnPrimary : Colors.textOnSurfaceVariant
                                Behavior on x {
                                    Anim {
                                        type: "island"
                                    }
                                }
                            }
                            Txt {
                                id: segLabel
                                x: 38
                                anchors.verticalCenter: parent.verticalCenter
                                text: seg.modelData.name
                                font.weight: Font.Bold
                                color: Colors.textOnPrimary
                                opacity: seg.on ? 1 : 0
                                Behavior on opacity {
                                    Anim {
                                        type: "fast"
                                    }
                                }
                            }
                            HoverHandler {
                                id: segHover
                                cursorShape: Qt.PointingHandCursor
                            }
                            TapHandler {
                                onTapped: Power.setProfile(seg.modelData.key)
                            }
                        }
                    }
                }
            }

            Item {
                Layout.fillWidth: true
            }

            Rectangle {
                visible: Power.hasBattery
                implicitWidth: batRow.implicitWidth + 20
                implicitHeight: 36
                radius: 18
                color: Power.low ? Colors.errorContainer : Colors.surfaceContainerHigh
                Row {
                    id: batRow
                    anchors.centerIn: parent
                    spacing: 4
                    Icon {
                        anchors.verticalCenter: parent.verticalCenter
                        name: Power.icon
                        fill: 1
                        font.pixelSize: 18
                        color: Power.low ? Colors.error : Power.charging ? Colors.primary : Colors.textOnSurface
                    }
                    Txt {
                        anchors.verticalCenter: parent.verticalCenter
                        text: Power.percent + "%"
                        font.weight: Font.Bold
                    }
                }
            }

            Repeater {
                model: [
                    {
                        icon: "monitor_heart",
                        name: "System monitor",
                        go: () => {
                            root.done();
                            Sys.open = true;
                        }
                    },
                    {
                        icon: "wallpaper",
                        name: "Wallpapers",
                        go: () => {
                            root.done();
                            Bus.openGallery();
                        }
                    },
                    {
                        icon: "settings",
                        name: "Settings",
                        go: () => root.openSettings("")
                    }
                ]
                delegate: Item {
                    id: act
                    required property var modelData
                    implicitWidth: 40
                    implicitHeight: 44
                    Rectangle {
                        anchors.centerIn: parent
                        width: actHover.hovered ? 40 : 36
                        height: width
                        radius: width / 2
                        color: actHover.hovered ? Colors.secondaryContainer : Colors.surfaceContainerHigh
                        scale: actTap.pressed ? 0.88 : 1
                        Behavior on width {
                            Anim {
                                type: "fast"
                            }
                        }
                        Behavior on color {
                            ColorAnimation {
                                duration: Theme.anim.fast
                            }
                        }
                        Behavior on scale {
                            Anim {
                                type: "fast"
                            }
                        }
                        Icon {
                            anchors.centerIn: parent
                            name: act.modelData.icon
                            fill: actHover.hovered ? 1 : 0
                            font.pixelSize: 19
                            color: actHover.hovered ? Colors.textOnSecondaryContainer : Colors.textOnSurfaceVariant
                        }
                    }
                    Rectangle {
                        visible: opacity > 0
                        opacity: actHover.hovered ? 1 : 0
                        anchors.horizontalCenter: parent.horizontalCenter
                        y: parent.height + 4
                        z: 10
                        width: tip.implicitWidth + 14
                        height: 22
                        radius: 11
                        color: Colors.textOnSurface
                        Behavior on opacity {
                            Anim {
                                type: "fast"
                            }
                        }
                        Txt {
                            id: tip
                            anchors.centerIn: parent
                            text: act.modelData.name
                            font.pixelSize: 11
                            font.weight: Font.DemiBold
                            color: Colors.surface
                        }
                    }
                    HoverHandler {
                        id: actHover
                        cursorShape: Qt.PointingHandCursor
                    }
                    TapHandler {
                        id: actTap
                        onTapped: act.modelData.go()
                    }
                }
            }
        }

        GridLayout {
            Layout.fillWidth: true
            columns: 2
            rowSpacing: 8
            columnSpacing: 8
            Tile {
                Layout.fillWidth: true
                icon: Wifi.enabled ? (Wifi.connected ? Wifi.icon : "wifi") : "wifi_off"
                title: "Wi-Fi"
                subtitle: !Wifi.available ? "No Wi-Fi card" : !Wifi.enabled ? (Ethernet.connected ? "Off · on Ethernet" : "Off") : Wifi.connected
                                                                              ? Wifi.ssid : "Not connected"
                active: Wifi.enabled
                opens: true
                onToggled: Wifi.toggle()
                onOpenRequested: root.openSettings("connections")
            }
            Tile {
                Layout.fillWidth: true
                icon: Bt.icon
                title: "Bluetooth"
                subtitle: !Bt.available ? "No adapter" : !Bt.enabled ? "Off" : Bt.connected ? Bt.deviceName : "On"
                active: Bt.enabled
                opens: true
                onToggled: Bt.toggle()
                onOpenRequested: root.openSettings("connections")
            }
            Tile {
                Layout.fillWidth: true
                icon: "coffee"
                title: "Caffeine"
                subtitle: Idle.caffeine ? "On · staying awake" : Config.idle.sleepAfter > 0 ? "Sleep in " + Config.idle.sleepAfter + " min" :
                                                                                              "Off"
                active: Idle.caffeine
                opens: true
                onToggled: Idle.toggleCaffeine()
                onOpenRequested: root.openSettings("power")
            }
            Tile {
                Layout.fillWidth: true
                icon: GameMode.icon
                title: "Game mode"
                subtitle: GameMode.enabled ? "No animations, blur or gaps" : "Off"
                active: GameMode.enabled
                onToggled: GameMode.toggle()
            }
            Tile {
                Layout.fillWidth: true
                icon: Capture.recording ? "stop_circle" : "screen_record"
                title: Capture.recording ? "Recording" : "Record"
                subtitle: Capture.recording ? (Capture.paused ? "Paused · " : "") + Capture.clock + " · click to save" :
                                              "Region, window or screen"
                active: Capture.recording
                onToggled: {
                    if (Capture.recording)
                        Capture.stop();
                    else {
                        root.done();
                        Qt.callLater(() => Capture.open("", true));
                    }
                }
            }
            Tile {
                Layout.fillWidth: true
                icon: "lock"
                title: "Lock"
                subtitle: "Lock now"
                onToggled: {
                    root.done();
                    Lock.lock();
                }
            }
        }

        Level {
            Layout.fillWidth: true
            icon: Audio.icon
            label: Audio.nameOf(Audio.sink)
            max: Config.sound.maxVolume / 100
            value: Audio.volume
            muted: Audio.muted
            onMoved: v => Audio.setVolume(v)
            onIconClicked: Audio.toggleMute()
        }
        Level {
            Layout.fillWidth: true
            visible: Audio.hasMic
            icon: Audio.micMuted ? "mic_off" : "mic"
            label: Audio.nameOf(Audio.source)
            value: Audio.micVolume
            muted: Audio.micMuted
            tint: Colors.tertiary
            onMoved: v => Audio.setMicVolume(v)
            onIconClicked: Audio.toggleMic()
        }

        property bool appsOpen: false
        PwObjectTracker {
            objects: col.appsOpen ? Audio.streams : []
        }
        Rectangle {
            Layout.fillWidth: true
            visible: Audio.streams.length > 0
            implicitHeight: 34
            radius: 12
            color: appsMa.containsMouse ? Colors.surfaceContainerHigh : "transparent"
            Behavior on color {
                ColorAnimation {
                    duration: Theme.anim.fast
                }
            }
            RowLayout {
                anchors {
                    fill: parent
                    leftMargin: 10
                    rightMargin: 10
                }
                Icon {
                    name: "apps"
                    font.pixelSize: 18
                    color: Colors.textOnSurfaceVariant
                }
                Txt {
                    text: Audio.apps.length === 1 ? "1 app playing" : Audio.apps.length + " apps playing"
                    color: Colors.textOnSurfaceVariant
                    Layout.fillWidth: true
                }
                Icon {
                    name: col.appsOpen ? "expand_less" : "expand_more"
                    font.pixelSize: 20
                    color: Colors.textOnSurfaceVariant
                }
            }
            MouseArea {
                id: appsMa
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: col.appsOpen = !col.appsOpen
            }
        }
        Repeater {
            model: col.appsOpen ? Audio.apps : []
            delegate: Level {
                required property var modelData
                Layout.fillWidth: true
                icon: "graphic_eq"
                image: Audio.appIcon(modelData)
                label: modelData.name + (modelData.streams.length > 1 ? "  ·  " + modelData.streams.length + " streams" : "")
                value: Audio.appVolume(modelData)
                muted: Audio.appMuted(modelData)
                tint: Colors.secondary
                onMoved: v => Audio.setAppVolume(modelData, v)
                onIconClicked: Audio.toggleAppMute(modelData)
            }
        }
    }
}
