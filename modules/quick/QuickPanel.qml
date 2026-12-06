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
    implicitWidth: 400
    implicitHeight: col.implicitHeight + 36

    ColumnLayout {
        id: col
        anchors {
            left: parent.left
            right: parent.right
            top: parent.top
            margins: 18
        }
        spacing: 12

        RowLayout {
            Layout.fillWidth: true
            spacing: 10
            Icon {
                visible: Power.hasBattery
                name: Power.icon
                font.pixelSize: 26
                color: Power.low ? Colors.error : Power.charging ? Colors.primary : Colors.textOnSurface
            }
            Column {
                Layout.fillWidth: true
                visible: Power.hasBattery
                Txt {
                    text: Power.percent + "%" + (Power.charging ? " · charging" : "")
                    font.weight: Font.Bold
                    font.pixelSize: Theme.font.large
                }
                Txt {
                    text: Power.timeText() || (Power.charging ? "Plugged in" : "On battery")
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                }
            }
            Item {
                Layout.fillWidth: true
                visible: !Power.hasBattery
            }
            IconButton {
                icon: "monitor_heart"
                onClicked: {
                    root.done();
                    Sys.open = true;
                }
            }
            IconButton {
                icon: "wallpaper"
                onClicked: {
                    root.done();
                    Bus.openGallery();
                }
            }
            IconButton {
                icon: "settings"
                onClicked: root.openSettings("")
            }
        }

        Segmented {
            visible: Power.profilesAvailable
            Layout.fillWidth: true
            value: Power.profile
            options: [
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
            onPicked: k => Power.setProfile(k)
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
            value: Audio.volume
            muted: Audio.muted
            onMoved: v => Audio.setVolume(v)
            onIconClicked: Audio.toggleMute()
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
                    text: Audio.streams.length === 1 ? "1 app playing" : Audio.streams.length + " apps playing"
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
            model: col.appsOpen ? Audio.streams : []
            delegate: Level {
                required property var modelData
                Layout.fillWidth: true
                icon: modelData.audio?.muted ? "volume_off" : "graphic_eq"
                label: (modelData.properties?.["application.name"] || Audio.nameOf(modelData)) + (modelData.properties?.["media.name"]
                                                                                                  ? " · " + modelData.properties["media.name"] :
                                                                                                    "")
                value: modelData.audio?.volume ?? 0
                muted: modelData.audio?.muted ?? false
                tint: Colors.secondary
                onMoved: v => {
                    if (modelData.audio) {
                        modelData.audio.muted = false;
                        modelData.audio.volume = v;
                    }
                }
                onIconClicked: if (modelData.audio)
                                   modelData.audio.muted = !modelData.audio.muted
            }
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
    }
}
