import QtQuick
import QtQuick.Effects
import M3Shapes
import "../../components"
import "../../theme"

Item {
    id: root
    required property var modelData
    required property int index
    property bool selected: false
    property bool launching: false
    property bool stagger: false
    signal hovered(real gx, real gy)
    signal activated

    property real pop: 0
    Component.onCompleted: popIn.start()
    SequentialAnimation {
        id: popIn
        PauseAnimation {
            duration: root.stagger ? Math.min(root.index, 24) * 22 : 0
        }
        NumberAnimation {
            target: root
            property: "pop"
            to: 1
            duration: Theme.anim.island
            easing.type: Easing.OutBack
            easing.overshoot: 1.3
        }
    }

    Item {
        id: frame
        x: 8
        y: 6
        width: parent.width - 16
        height: width * 0.62
        scale: root.pop * (root.launching ? 1.08 : mouse.pressed ? 0.95 : root.selected ? 1.03 : 1)
        Behavior on scale {
            enabled: root.pop >= 1
            Anim {
                type: "island"
            }
        }

        Rectangle {
            anchors.fill: parent
            anchors.margins: -4
            radius: 22
            color: "transparent"
            border.width: 3
            border.color: Colors.primary
            opacity: root.selected ? 1 : 0
            Behavior on opacity {
                Anim {
                    type: "fast"
                }
            }
        }
        Rectangle {
            id: placeholder
            anchors.fill: parent
            radius: 18
            color: Colors.surfaceContainerHighest
            Icon {
                anchors.centerIn: parent
                visible: thumb.status !== Image.Ready
                name: root.modelData.icon
                font.pixelSize: 28
                color: Colors.textOnSurfaceVariant
            }
        }
        Image {
            id: thumb
            anchors.fill: parent
            source: root.modelData.thumb ? "file://" + root.modelData.thumb : ""
            sourceSize: Qt.size(width * 2, height * 2)
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            cache: false
            visible: false
        }
        MultiEffect {
            anchors.fill: parent
            source: thumb
            visible: thumb.status === Image.Ready
            maskEnabled: true
            maskSource: mask
            maskThresholdMin: 0.5
            maskSpreadAtMin: 1
        }
        Rectangle {
            id: mask
            anchors.fill: parent
            radius: 18
            visible: false
            layer.enabled: true
        }

        Rectangle {
            visible: root.modelData.kind === "video"
            anchors {
                left: parent.left
                top: parent.top
                margins: 8
            }
            width: 28
            height: 28
            radius: 14
            color: Qt.alpha(Colors.surface, 0.8)
            Icon {
                anchors.centerIn: parent
                name: "play_arrow"
                fill: 1
                font.pixelSize: 18
                color: Colors.primary
            }
        }
        MaterialShape {
            anchors {
                right: parent.right
                top: parent.top
                margins: 8
            }
            width: 28
            height: 28
            implicitSize: 28
            shape: MaterialShape.Cookie9Sided
            color: Colors.primary
            scale: root.modelData.current ? 1 : 0
            Behavior on scale {
                Anim {
                    type: "island"
                }
            }
            Icon {
                anchors.centerIn: parent
                name: "check"
                fill: 1
                font.pixelSize: 16
                color: Colors.textOnPrimary
            }
        }
    }
    Txt {
        anchors {
            top: frame.bottom
            topMargin: 8
            horizontalCenter: parent.horizontalCenter
        }
        width: parent.width - 16
        horizontalAlignment: Text.AlignHCenter
        text: root.modelData.name
        elide: Text.ElideRight
        font.pixelSize: Theme.font.small + 1
        font.weight: root.selected ? Font.DemiBold : Font.Normal
        color: root.selected ? Colors.primary : Colors.textOnSurface
        opacity: root.pop
    }

    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onPositionChanged: m => {
            const p = mapToGlobal(m.x, m.y);
            root.hovered(p.x, p.y);
        }
        onClicked: root.activated()
    }
}
