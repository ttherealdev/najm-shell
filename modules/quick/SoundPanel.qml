import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Services.Pipewire
import "../../components"
import "../../services"
import "../../theme"

Item {
    id: root
    signal openSettings(string page)
    signal done
    property bool compact: false
    readonly property string status: head.subtitle
    implicitWidth: 380
    implicitHeight: col.implicitHeight + 32

    PwObjectTracker {
        objects: Audio.streams.concat(Audio.sinks).concat(Audio.sources)
    }

    property string picking: ""

    component Section: RowLayout {
        id: sec
        property string title
        property string device
        property string kind
        property int count: 0
        property string note
        Layout.fillWidth: true
        Layout.topMargin: 6
        Layout.leftMargin: 4
        spacing: 8
        Txt {
            text: sec.title
            font.pixelSize: 11
            font.weight: Font.Bold
            font.letterSpacing: 1.2
            color: Colors.textOnSurfaceVariant
        }
        Txt {
            visible: sec.note !== ""
            text: sec.note
            font.pixelSize: Theme.font.small
            color: Colors.textOnSurfaceVariant
            opacity: 0.7
        }
        Item {
            Layout.fillWidth: true
        }
        Rectangle {
            visible: sec.device !== ""
            Layout.maximumWidth: 210
            implicitWidth: devRow.implicitWidth + 16
            implicitHeight: 24
            radius: 12
            color: devHover.hovered && sec.count > 1 ? Colors.surfaceContainerHighest : "transparent"
            Behavior on color {
                ColorAnimation {
                    duration: Theme.anim.fast
                }
            }
            RowLayout {
                id: devRow
                anchors {
                    fill: parent
                    leftMargin: 8
                    rightMargin: 4
                }
                spacing: 2
                Txt {
                    Layout.fillWidth: true
                    text: sec.device
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                    elide: Text.ElideRight
                }
                Icon {
                    visible: sec.count > 1
                    name: root.picking === sec.kind ? "expand_less" : "expand_more"
                    font.pixelSize: 16
                    color: Colors.textOnSurfaceVariant
                }
            }
            HoverHandler {
                id: devHover
                cursorShape: sec.count > 1 ? Qt.PointingHandCursor : Qt.ArrowCursor
            }
            TapHandler {
                enabled: sec.count > 1
                onTapped: root.picking = root.picking === sec.kind ? "" : sec.kind
            }
        }
    }

    ColumnLayout {
        id: col
        anchors {
            left: parent.left
            right: parent.right
            top: parent.top
            margins: 16
        }
        spacing: 8

        MiniHead {
            id: head
            compact: root.compact
            icon: Audio.icon
            title: "Sound"
            subtitle: Audio.muted ? "Muted" : Audio.percent + "%" + (Audio.percent > 100 ? " · boosted" : "")
            onMore: root.openSettings("sound")
        }

        Section {
            Layout.topMargin: 0
            title: "OUTPUT"
            kind: "out"
            device: Audio.nameOf(Audio.sink)
            count: Audio.sinks.length
        }
        Level {
            Layout.fillWidth: true
            icon: Audio.icon
            label: Audio.percent > 100 ? "Boosted" : "Volume"
            max: Config.sound.maxVolume / 100
            value: Audio.volume
            muted: Audio.muted
            onMoved: v => Audio.setVolume(v)
            onIconClicked: Audio.toggleMute()
        }
        Repeater {
            model: root.picking === "out" ? Audio.sinks : []
            delegate: PickRow {
                required property var modelData
                implicitHeight: 40
                icon: Audio.iconOf(modelData)
                title: Audio.nameOf(modelData)
                active: modelData === Audio.sink
                onClicked: {
                    Audio.useSink(modelData);
                    root.picking = "";
                }
            }
        }

        Section {
            visible: Audio.hasMic
            title: "MICROPHONE"
            kind: "in"
            device: Audio.nameOf(Audio.source)
            count: Audio.sources.length
        }
        Level {
            visible: Audio.hasMic
            Layout.fillWidth: true
            icon: Audio.micMuted ? "mic_off" : "mic"
            label: "Input"
            value: Audio.micVolume
            muted: Audio.micMuted
            tint: Colors.tertiary
            onMoved: v => Audio.setMicVolume(v)
            onIconClicked: Audio.toggleMic()
        }
        Repeater {
            model: root.picking === "in" ? Audio.sources : []
            delegate: PickRow {
                required property var modelData
                implicitHeight: 40
                icon: Audio.iconOf(modelData)
                title: Audio.nameOf(modelData)
                active: modelData === Audio.source
                onClicked: {
                    Audio.useSource(modelData);
                    root.picking = "";
                }
            }
        }

        Section {
            title: "APPS"
            note: Audio.apps.length === 0 ? "nothing playing" : ""
        }
        Repeater {
            model: Audio.apps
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
