import QtQuick
import "../theme"

Item {
    id: root
    property real value: 0
    property real trackWidth: 18
    property real handleThick: 6
    property real handleGap: 5
    property real wheelStep: 0.05
    property color tint: Colors.primary
    property color track: Colors.secondaryContainer
    readonly property bool pressed: mouse.pressed
    signal moved(real v)

    implicitWidth: 40
    implicitHeight: 220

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
    readonly property real shown: Math.max(0, Math.min(1, mouse.pressed && held >= 0 ? held : eased))

    property real swell: mouse.pressed ? 1 : 0
    Behavior on swell {
        NumberAnimation {
            duration: 420
            easing.type: Easing.BezierSpline
            easing.bezierCurve: [0.3, 1.25, 0.4, 1, 1, 1]
        }
    }

    readonly property real tw: Math.min(width, trackWidth + swell * 4)
    readonly property real outer: tw / 2
    readonly property real inner: 3

    readonly property real span: Math.max(1, height - handleThick - handleGap * 2)
    readonly property real fillLen: span * shown
    readonly property real emptyLen: span * (1 - shown)
    readonly property real hy: fillLen + handleGap

    Item {
        width: root.tw
        height: parent.height
        anchors.horizontalCenter: parent.horizontalCenter

        Rectangle {
            visible: height > 0.5
            y: parent.height - height
            width: parent.width
            height: Math.max(0, root.fillLen)
            color: root.tint
            bottomLeftRadius: Math.min(root.outer, height / 2)
            bottomRightRadius: bottomLeftRadius
            topLeftRadius: Math.min(root.inner, height / 2)
            topRightRadius: topLeftRadius
        }
        Rectangle {
            id: empty
            visible: height > 0.5
            y: 0
            width: parent.width
            height: Math.max(0, root.emptyLen)
            color: root.track
            topLeftRadius: Math.min(root.outer, height / 2)
            topRightRadius: topLeftRadius
            bottomLeftRadius: Math.min(root.inner, height / 2)
            bottomRightRadius: bottomLeftRadius
        }
        Rectangle {
            width: 4
            height: 4
            radius: 2
            anchors.horizontalCenter: parent.horizontalCenter
            y: root.outer - 2
            color: root.tint
            opacity: Math.max(0, Math.min(1, (root.emptyLen - root.outer * 2) / 10))
            visible: opacity > 0
        }
    }
    Rectangle {
        x: 0
        y: root.height - root.hy - root.handleThick
        width: root.width
        height: root.handleThick
        radius: height / 2
        color: root.tint
        transform: Scale {
            origin.x: root.width / 2
            origin.y: root.handleThick / 2
            xScale: 1 - root.swell * 0.3
            yScale: 1 - root.swell * 0.15
        }
    }

    MouseArea {
        id: mouse
        anchors.fill: parent
        anchors.leftMargin: -6
        anchors.rightMargin: -6
        preventStealing: true
        cursorShape: Qt.PointingHandCursor
        function set(my) {
            const v = Math.max(0, Math.min(1, (root.height - my - root.handleGap - root.handleThick / 2) / root.span));
            if (v === root.held)
                return;
            root.held = v;
            root.moved(v);
        }
        onPressed: m => {
            root.held = -1;
            set(m.y);
        }
        onPositionChanged: m => {
            if (pressed)
                set(m.y);
        }
        onWheel: w => root.moved(Math.max(0, Math.min(1, root.eased + (w.angleDelta.y > 0 ? 1 : -1) * root.wheelStep)))
    }
}
