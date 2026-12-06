import QtQuick
import "../components"
import "../services"
import "../theme"

Island {
    id: root
    spacing: Config.bar.rightGap
    property int volume: 0
    property bool muted: false
    property int battery: 0
    property bool charging: false
    property int wifiLevel: 3
    property bool bluetooth: true
    property bool btConnected: false
    property bool hasBattery: true
    property bool wired: false
    property bool quickOpen: false
    property string openPage: ""
    signal powerClicked
    signal powerHovered(bool on)
    property bool powerOpen: false
    signal settingsClicked
    signal statusHovered(bool on)
    signal statusClicked
    readonly property string hoverPage: netBtn.hovered ? "net" : btBtn.hovered ? "bt" : soundBtn.hovered ? "sound" : keysBtn.hovered
                                                                                                           ? "keys" : (gearBtn.hovered
                                                                                                                       || batBtn.hovered
                                                                                                                       || cafBtn.hovered
                                                                                                                       || gameBtn.hovered
                                                                                                                       || trayHover.hovered)
                                                                                                             ? "quick" : ""

    readonly property bool low: battery <= 15 && !charging

    readonly property string wifiIcon: wired ? "lan" : wifiLevel < 0 ? "wifi_find" : wifiLevel === 0 ? "wifi_off" : wifiLevel === 1
                                                                                                       ? "wifi_1_bar" : wifiLevel === 2
                                                                                                         ? "wifi_2_bar" : "wifi"
    readonly property string volIcon: muted ? "volume_off" : volume === 0 ? "volume_mute" : volume < 50 ? "volume_down" : "volume_up"
    readonly property string batIcon: charging ? "battery_charging_full" : battery >= 95 ? "battery_full" : "battery_" + Math.max(0, Math.round(
                                                                                                                                      battery / 100
                                                                                                                                      * 6)) + "_bar"

    Rectangle {
        visible: Capture.recording
        anchors.verticalCenter: parent.verticalCenter
        width: recRow.implicitWidth + 20
        height: 28
        radius: 14
        color: Colors.errorContainer
        Row {
            id: recRow
            anchors.centerIn: parent
            spacing: 6
            Rectangle {
                anchors.verticalCenter: parent.verticalCenter
                width: 9
                height: 9
                radius: 5
                color: Colors.error
                SequentialAnimation on opacity {
                    running: Capture.recording && !Capture.paused
                    loops: Animation.Infinite
                    NumberAnimation {
                        to: 0.25
                        duration: 600
                    }
                    NumberAnimation {
                        to: 1
                        duration: 600
                    }
                }
            }
            Txt {
                anchors.verticalCenter: parent.verticalCenter
                text: (Capture.paused ? "Paused " : "") + Capture.clock
                font.weight: Font.DemiBold
                font.features: {
                    "tnum": 1
                }
                color: Colors.textOnErrorContainer
            }
            Icon {
                anchors.verticalCenter: parent.verticalCenter
                name: "stop"
                fill: 1
                font.pixelSize: 16
                color: Colors.textOnErrorContainer
            }
        }
        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.LeftButton | Qt.RightButton
            cursorShape: Qt.PointingHandCursor
            onClicked: e => e.button === Qt.RightButton ? Capture.pause() : Capture.stop()
        }
    }

    BarButton {
        visible: Capture.replayOn && !Capture.recording
        anchors.verticalCenter: parent.verticalCenter
        icon: "replay"
        tint: Colors.error
        onClicked: Capture.saveReplay()
    }

    Tray {
        anchors.verticalCenter: parent.verticalCenter
        HoverHandler {
            id: trayHover
        }
    }

    Row {
        visible: Config.bar.indicators && (Idle.caffeine || GameMode.enabled)
        anchors.verticalCenter: parent.verticalCenter
        BarButton {
            id: cafBtn
            anchors.verticalCenter: parent.verticalCenter
            visible: Idle.caffeine
            icon: "coffee"
            fill: 1
            tint: Colors.primary
            onClicked: Idle.toggleCaffeine()
        }
        BarButton {
            id: gameBtn
            anchors.verticalCenter: parent.verticalCenter
            visible: GameMode.enabled
            icon: "sports_esports"
            fill: 1
            tint: Colors.primary
            onClicked: GameMode.toggle()
        }
    }

    BarButton {
        id: keysBtn
        anchors.verticalCenter: parent.verticalCenter
        visible: Config.keyboard.showLayout && Keyboard.layouts.length > 1
        label: Keyboard.short
        onClicked: Keyboard.next()
    }

    Row {
        anchors.verticalCenter: parent.verticalCenter
        spacing: Config.bar.rightGap
        BarButton {
            id: netBtn
            anchors.verticalCenter: parent.verticalCenter
            active: root.openPage === "net"
            icon: root.wifiIcon
            tint: root.wired || root.wifiLevel > 0 ? Colors.textOnSurface : Colors.textOnSurfaceVariant
            onClicked: root.statusClicked()
        }
        BarButton {
            id: btBtn
            anchors.verticalCenter: parent.verticalCenter
            active: root.openPage === "bt"
            visible: root.bluetooth
            icon: root.btConnected ? "bluetooth_connected" : "bluetooth"
            onClicked: root.statusClicked()
        }
        BarButton {
            id: soundBtn
            anchors.verticalCenter: parent.verticalCenter
            active: root.openPage === "sound"
            icon: root.volIcon
            label: root.muted || !Config.bar.showLabels ? "" : root.volume + "%"
            tint: root.muted ? Colors.error : Colors.textOnSurface
            onClicked: root.statusClicked()
            onScrolled: s => Audio.step(s * Config.sound.scrollStep / 100)
        }
        BarButton {
            id: batBtn
            anchors.verticalCenter: parent.verticalCenter
            visible: root.hasBattery
            active: root.openPage === "quick"
            icon: root.batIcon
            label: Config.bar.showLabels ? root.battery + "%" : ""
            tint: root.low ? Colors.error : root.charging ? Colors.primary : Colors.textOnSurface
            onClicked: root.statusClicked()
        }
    }
    BarButton {
        id: gearBtn
        anchors.verticalCenter: parent.verticalCenter
        icon: "settings"
        fill: hovered ? 1 : 0
        onClicked: root.settingsClicked()
    }
    BarButton {
        anchors.verticalCenter: parent.verticalCenter
        active: root.powerOpen
        HoverHandler {
            id: powerHover
            onHoveredChanged: root.powerHovered(hovered)
        }
        icon: "power_settings_new"
        tint: hovered ? Colors.error : Colors.textOnSurface
        onClicked: root.powerClicked()
    }

    HoverHandler {
        id: islandHover
    }
    readonly property bool quickZone: islandHover.hovered && !powerHover.hovered && !trayHover.hovered
    onQuickZoneChanged: {
        root.statusHovered(quickZone);
    }
}
