import QtQuick
import "../../components"
import "../../theme"

Item {
    id: root
    property string icon
    property string label
    property real value: 0
    property bool muted: false
    property color tint: Colors.primary
    signal moved(real v)
    signal iconClicked

    height: 58
    IconButton {
        id: btn
        anchors {
            left: parent.left
            verticalCenter: parent.verticalCenter
        }
        icon: root.icon
        on: !root.muted
        onClicked: root.iconClicked()
    }
    Txt {
        id: name
        anchors {
            left: btn.right
            leftMargin: 8
            top: parent.top
            topMargin: 4
            right: pct.left
            rightMargin: 8
        }
        text: root.label
        elide: Text.ElideRight
        font.pixelSize: Theme.font.small
        color: Colors.textOnSurfaceVariant
    }
    Txt {
        id: pct
        anchors {
            right: parent.right
            top: parent.top
            topMargin: 4
        }
        text: root.muted ? "Muted" : Math.round(root.value * 100) + "%"
        font.pixelSize: Theme.font.small
        font.weight: Font.DemiBold
        font.features: {
            "tnum": 1
        }
    }
    Slider {
        anchors {
            left: btn.right
            leftMargin: 8
            right: parent.right
            bottom: parent.bottom
            bottomMargin: 4
        }
        height: 26
        trackHeight: 20
        value: root.muted ? 0 : root.value
        tint: root.tint
        onMoved: v => root.moved(v)
    }
    WheelHandler {
        onWheel: e => root.moved(Math.max(0, Math.min(1, root.value + (e.angleDelta.y > 0 ? 0.05 : -0.05))))
    }
}
