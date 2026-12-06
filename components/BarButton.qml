import QtQuick
import "../theme"

Rectangle {
    id: root

    property string icon
    property string label
    property color tint: Colors.textOnSurface
    property real fill: 1
    property int iconSize: 18
    property bool active: false
    property bool badge: false
    default property alias content: row.data

    signal clicked
    signal rightClicked
    signal scrolled(int step)

    readonly property bool hovered: mouse.containsMouse
    readonly property color ink: active ? Colors.textOnSecondaryContainer : tint

    implicitHeight: Theme.bar.height - 12
    readonly property bool iconOnly: label === "" && icon !== "" && row.children.length <= 2
    implicitWidth: iconOnly ? implicitHeight : row.implicitWidth + 20
    radius: height / 2
    color: active ? Colors.secondaryContainer : hovered ? Qt.alpha(Colors.textOnSurface, 0.10) : "transparent"
    Behavior on color {
        ColorAnimation {
            duration: Theme.anim.fast
        }
    }
    Behavior on implicitWidth {
        Anim {
            type: "island"
        }
    }
    scale: mouse.pressed ? 0.92 : 1
    Behavior on scale {
        Anim {
            type: "fast"
        }
    }

    Row {
        id: row
        anchors.centerIn: parent
        spacing: 6
        Icon {
            anchors.verticalCenter: parent.verticalCenter
            visible: root.icon !== ""
            name: root.icon
            color: root.ink
            fill: root.fill
            font.pixelSize: root.iconSize
        }
        Txt {
            anchors.verticalCenter: parent.verticalCenter
            visible: root.label !== ""
            text: root.label
            color: root.active ? root.ink : Colors.textOnSurface
            font.weight: Font.Medium
            font.features: {
                "tnum": 1
            }
        }
    }

    Rectangle {
        visible: root.badge
        width: 8
        height: 8
        radius: 4
        x: parent.width - width - 4
        y: 4
        color: Colors.primary
        border.width: 2
        border.color: Colors.barPanel
    }

    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        onClicked: e => e.button === Qt.RightButton ? root.rightClicked() : root.clicked()
        onWheel: w => {
            if (w.angleDelta.y !== 0)
                root.scrolled(w.angleDelta.y > 0 ? 1 : -1);
        }
    }
}
