import QtQuick
import "../theme"
import "Wheel.js" as W

Flickable {
    id: root

    property real step: 96
    readonly property real limit: Math.max(0, contentHeight - height)
    readonly property bool scrolling: glide.running || recently.running

    interactive: false
    clip: true
    contentWidth: width
    boundsBehavior: Flickable.StopAtBounds

    function clamp(y) {
        return Math.max(0, Math.min(limit, y));
    }
    function scrollTo(y, animate) {
        const to = clamp(y);
        if (animate === false) {
            glide.stop();
            contentY = to;
            return;
        }
        glide.stop();
        glide.from = contentY;
        glide.to = to;
        glide.start();
    }

    onLimitChanged: if (contentY > limit) {
                        glide.stop();
                        contentY = limit;
                    }

    NumberAnimation {
        id: glide
        target: root
        property: "contentY"
        duration: 340
        easing.type: Easing.OutQuint
    }
    Timer {
        id: recently
        interval: 700
    }

    WheelHandler {
        target: null
        acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
        onWheel: e => {
            recently.restart();
            if (W.touch(e) && e.pixelDelta.y !== 0) {
                glide.stop();
                root.contentY = root.clamp(root.contentY - e.pixelDelta.y);
            } else if (e.angleDelta.y !== 0) {
                const base = glide.running ? glide.to : root.contentY;
                root.scrollTo(base - e.angleDelta.y / 120 * root.step);
            }
            e.accepted = true;
        }
    }

    Item {
        id: track
        parent: root
        anchors {
            right: parent.right
            top: parent.top
            bottom: parent.bottom
            margins: 2
        }
        width: 10
        visible: root.limit > 0
        opacity: root.scrolling || barMouse.containsMouse || barMouse.pressed ? 1 : 0
        Behavior on opacity {
            Anim {
                type: "fast"
            }
        }

        Rectangle {
            readonly property real len: Math.max(36, track.height * root.height / Math.max(1, root.contentHeight))
            x: (track.width - width) / 2
            y: root.limit > 0 ? (track.height - len) * root.contentY / root.limit : 0
            width: barMouse.containsMouse || barMouse.pressed ? 6 : 4
            height: len
            radius: width / 2
            color: barMouse.pressed ? Colors.primary : Colors.outline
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
        }
        MouseArea {
            id: barMouse
            anchors.fill: parent
            hoverEnabled: true
            preventStealing: true
            cursorShape: Qt.PointingHandCursor
            function seek(my) {
                root.scrollTo((my / track.height) * root.contentHeight - root.height / 2, false);
            }
            onPressed: m => seek(m.y)
            onPositionChanged: m => {
                if (pressed)
                    seek(m.y);
            }
        }
    }
}
