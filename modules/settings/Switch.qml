import QtQuick
import "../../components"
import "../../theme"

Rectangle {
    id: root
    property bool checked: false
    property real position: checked ? 1 : 0
    signal toggled

    implicitWidth: 52
    implicitHeight: 32
    radius: height / 2
    color: checked ? Colors.primary : Colors.surfaceContainerHighest
    border.width: 2
    border.color: checked ? Colors.primary : Colors.outline
    opacity: enabled ? 1 : 0.38

    Behavior on position {
        NumberAnimation {
            duration: Theme.anim.medium
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Theme.anim.emphasizedDecel
        }
    }
    Behavior on color {
        ColorAnimation {
            duration: Theme.anim.fast
        }
    }
    Behavior on border.color {
        ColorAnimation {
            duration: Theme.anim.fast
        }
    }

    Rectangle {
        readonly property real start: root.height / 2
        readonly property real end: root.width - root.height / 2
        property real size: mouse.pressed ? 28 : root.checked ? 24 : mouse.containsMouse ? 20 : 16
        width: size
        height: size
        radius: size / 2
        anchors.verticalCenter: parent.verticalCenter
        x: start + (end - start) * root.position - width / 2
        color: root.checked ? Colors.textOnPrimary : Colors.outline
        Behavior on size {
            Anim {
                type: "fast"
            }
        }
        Behavior on color {
            ColorAnimation {
                duration: Theme.anim.fast
            }
        }

        Rectangle {
            anchors.centerIn: parent
            z: -1
            width: 40
            height: 40
            radius: 20
            color: root.checked ? Colors.primary : Colors.textOnSurface
            opacity: mouse.containsMouse ? (mouse.pressed ? 0.18 : 0.10) : 0
            scale: mouse.containsMouse ? 1 : 0.6
            Behavior on opacity {
                Anim {
                    type: "fast"
                }
            }
            Behavior on scale {
                Anim {
                    type: "island"
                }
            }
        }

        Icon {
            anchors.centerIn: parent
            name: "check"
            font.pixelSize: 16
            color: Colors.primary
            opacity: root.checked ? 1 : 0
            Behavior on opacity {
                Anim {
                    type: "fast"
                }
            }
        }
    }
    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: root.toggled()
    }
}
