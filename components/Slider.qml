import QtQuick
import "../theme"

Item {
    id: root
    property real value: 0
    property bool interactive: true
    property real trackHeight: 16
    property real handleWidth: 6
    property real handleGap: 5
    property color tint: Colors.primary
    property color track: Colors.secondaryContainer
    readonly property bool pressed: mouse.pressed
    signal moved(real v)
    signal released

    implicitWidth: 220
    implicitHeight: 36

    property real held: -1
    property real eased: Math.max(0, Math.min(1, value))
    Behavior on eased {
        enabled: !mouse.pressed
        NumberAnimation {
            duration: 380
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Theme.anim.expressiveSpatial
        }
    }
    readonly property real shown: mouse.pressed && held >= 0 ? held : eased

    property real swell: mouse.pressed ? 1 : 0
    Behavior on swell {
        NumberAnimation {
            duration: 420
            easing.type: Easing.BezierSpline
            easing.bezierCurve: [0.3, 1.25, 0.4, 1, 1, 1]
        }
    }

    readonly property real hw: interactive ? handleWidth : 0
    readonly property real gap: interactive ? handleGap : 0
    readonly property real span: Math.max(1, width - hw)
    readonly property real hx: span * shown
    readonly property real th: Math.min(height, trackHeight + swell * 4)
    readonly property real outer: th / 2
    readonly property real inner: interactive ? 3 : outer

    Item {
        width: parent.width
        height: root.th
        anchors.verticalCenter: parent.verticalCenter

        Rectangle {
            width: Math.max(0, root.hx - root.gap)
            height: parent.height
            visible: width > 0.5
            color: root.tint
            topLeftRadius: Math.min(root.outer, width / 2)
            bottomLeftRadius: topLeftRadius
            topRightRadius: Math.min(root.inner, width / 2)
            bottomRightRadius: topRightRadius
        }
        Rectangle {
            id: empty
            x: root.hx + root.hw + root.gap
            width: Math.max(0, parent.width - x)
            height: parent.height
            visible: width > 0.5
            color: root.track
            topRightRadius: Math.min(root.outer, width / 2)
            bottomRightRadius: topRightRadius
            topLeftRadius: Math.min(root.inner, width / 2)
            bottomLeftRadius: topLeftRadius
        }
        Rectangle {
            width: 4
            height: 4
            radius: 2
            anchors.verticalCenter: parent.verticalCenter
            x: parent.width - root.outer - 2
            color: root.tint
            visible: root.interactive && x - empty.x > root.outer
        }
    }
    Rectangle {
        visible: root.interactive
        x: root.hx
        width: root.hw
        height: root.height
        anchors.verticalCenter: parent.verticalCenter
        radius: width / 2
        color: root.tint
        transform: Scale {
            origin.x: root.hw / 2
            origin.y: root.height / 2
            yScale: 1 - root.swell * 0.3
            xScale: 1 - root.swell * 0.15
        }
    }

    MouseArea {
        id: mouse
        anchors.fill: parent
        anchors.topMargin: -6
        anchors.bottomMargin: -6
        enabled: root.interactive
        preventStealing: true
        cursorShape: Qt.PointingHandCursor
        function set(mx) {
            const v = Math.max(0, Math.min(1, (mx - root.hw / 2) / root.span));
            if (v === root.held)
                return;
            root.held = v;
            root.moved(v);
        }
        onPressed: m => {
            root.held = -1;
            set(m.x);
        }
        onPositionChanged: m => {
            if (pressed)
                set(m.x);
        }
        onReleased: root.released()
    }
}
