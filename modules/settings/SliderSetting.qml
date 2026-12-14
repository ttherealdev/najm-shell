import QtQuick
import "../../components"
import "../../theme"

SettingRow {
    id: root
    property real value: 0
    property real from: 0
    property real to: 100
    property real step: 1
    property string unit: ""
    property real shownScale: 1
    property var resetTo: undefined
    property int decimals: 0
    signal moved(real v)

    readonly property bool dragging: slider.pressed

    IconButton {
        visible: root.resetTo !== undefined && Math.abs(root.value - root.resetTo) > 0.0001
        anchors.verticalCenter: parent ? parent.verticalCenter : undefined
        icon: "restart_alt"
        size: 32
        iconSize: 17
        onClicked: root.moved(root.resetTo)
    }
    Rectangle {
        width: Math.max(60, label.implicitWidth + 24)
        height: 32
        radius: root.dragging ? 10 : 16
        color: root.dragging ? Colors.primary : Colors.secondaryContainer
        scale: root.dragging ? 1.08 : 1
        Behavior on radius {
            Anim {
                type: "island"
            }
        }
        Behavior on color {
            ColorAnimation {
                duration: Theme.anim.fast
            }
        }
        Behavior on scale {
            Anim {
                type: "island"
            }
        }
        Txt {
            id: label
            anchors.centerIn: parent
            text: (root.value * root.shownScale).toFixed(root.decimals) + root.unit
            font.weight: Font.DemiBold
            font.features: {
                "tnum": 1
            }
            color: root.dragging ? Colors.textOnPrimary : Colors.textOnSecondaryContainer
        }
    }

    extra: Slider {
        id: slider
        width: parent ? parent.width : 200
        height: 32
        trackHeight: 14
        value: (root.value - root.from) / Math.max(0.0001, root.to - root.from)
        onMoved: v => {
            const raw = root.from + v * (root.to - root.from);
            const snapped = Math.round(raw / root.step) * root.step;
            root.moved(Math.max(root.from, Math.min(root.to, Number(snapped.toFixed(4)))));
        }
    }
}
