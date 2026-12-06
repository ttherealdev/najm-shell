import QtQuick
import "../theme"

Rectangle {
    id: root
    property string icon
    property string kind: "ghost"
    property bool on: false
    property int size: Theme.button.size
    property int iconSize: Theme.button.iconSize
    property color ink: Colors.textOnSurface
    signal clicked

    readonly property bool hovered: mouse.containsMouse
    readonly property color fg: kind === "filled" ? Colors.textOnPrimary : kind === "tonal" || on ? Colors.textOnSecondaryContainer : ink

    implicitWidth: size
    implicitHeight: size
    radius: mouse.pressed ? size * 0.3 : height / 2
    opacity: enabled ? 1 : 0.38
    color: kind === "filled" ? Colors.primary : kind === "tonal" || on ? Colors.secondaryContainer : kind === "ghost" ? (mouse.containsMouse
                                                                                                                         ? Qt.alpha(
                                                                                                                               Colors.textOnSurface,
                                                                                                                               0.10) : "transparent") :
                                                                                                                        mouse.pressed
                                                                                                                        ? Colors.surfaceContainerHighest :
                                                                                                                          mouse.containsMouse
                                                                                                                          ? Colors.surfaceContainerHigh :
                                                                                                                            Colors.surfaceContainer
    Behavior on radius {
        Anim {
            type: "fast"
        }
    }
    Behavior on color {
        ColorAnimation {
            duration: Theme.anim.fast
        }
    }
    Behavior on opacity {
        Anim {
            type: "fast"
        }
    }

    Rectangle {
        anchors.fill: parent
        radius: parent.radius
        visible: root.kind === "filled" || root.kind === "tonal" || root.on
        color: root.fg
        opacity: mouse.pressed ? 0.12 : mouse.containsMouse ? 0.08 : 0
        Behavior on opacity {
            Anim {
                type: "fast"
            }
        }
    }
    Icon {
        anchors.centerIn: parent
        name: root.icon
        color: root.fg
        font.pixelSize: root.iconSize
        fill: root.kind === "filled" || root.on ? 1 : 0
    }
    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: root.clicked()
    }
}
