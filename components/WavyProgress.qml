import QtQuick
import QtQuick.Shapes
import "../theme"

Item {
    id: root
    property real value: 0
    property bool playing: false
    property bool interactive: true
    property color played: Colors.primary
    property color rest: Colors.outlineVariant
    signal seek(real fraction)

    readonly property real amp: Theme.player.wave
    readonly property real wl: Theme.player.wavelength
    readonly property real stroke: Theme.player.stroke
    readonly property real gap: 6
    implicitHeight: 28

    property real dragValue: -1
    property real holdValue: -1
    readonly property bool pressed: mouse.pressed
    readonly property real target: dragValue >= 0 ? dragValue : holdValue >= 0 ? holdValue : Math.max(0, Math.min(1, value))
    onValueChanged: if (holdValue >= 0 && Math.abs(value - holdValue) < 0.01)
                        holdValue = -1
    Timer {
        id: holdTimer
        interval: 1500
        onTriggered: root.holdValue = -1
    }

    property real shown: target
    Behavior on shown {
        NumberAnimation {
            duration: root.dragValue >= 0 ? 90 : root.holdValue >= 0 ? 220 : 300
            easing.type: root.dragValue >= 0 || root.holdValue >= 0 ? Easing.OutCubic : Easing.Linear
        }
    }
    readonly property real hx: shown * width

    property real waveScale: !playing ? 0 : mouse.pressed ? 0.45 : 1
    Behavior on waveScale {
        NumberAnimation {
            duration: Theme.anim.slow
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Theme.anim.emphasizedDecel
        }
    }
    readonly property real waveVis: Math.min(1, waveScale * 3)

    property real phase: 0
    NumberAnimation on phase {
        from: 0
        to: root.wl
        duration: 1400
        loops: Animation.Infinite
        running: root.playing && root.visible && root.width > 0
    }

    Item {
        width: Math.max(0, root.hx - root.gap)
        height: parent.height
        clip: true

        Rectangle {
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width
            height: root.stroke
            radius: height / 2
            color: root.played
            opacity: 1 - root.waveVis
            visible: opacity > 0.01
        }

        Shape {
            id: wave
            opacity: root.waveVis
            visible: opacity > 0.01
            x: -root.wl + root.phase
            y: (root.height - height) / 2
            width: root.width + root.wl * 2
            height: root.amp * 2 + root.stroke * 2
            preferredRendererType: Shape.CurveRenderer
            transform: Scale {
                origin.y: wave.height / 2
                yScale: Math.max(0.2, root.waveScale)
            }

            ShapePath {
                strokeColor: root.played
                strokeWidth: root.stroke
                fillColor: "transparent"
                capStyle: ShapePath.RoundCap
                PathSvg {
                    path: root.wavePath(wave.width, wave.height / 2)
                }
            }
        }
    }

    Rectangle {
        x: root.hx + root.gap
        anchors.verticalCenter: parent.verticalCenter
        width: Math.max(0, root.width - x)
        height: root.stroke
        radius: height / 2
        color: root.rest
    }
    Rectangle {
        anchors {
            right: parent.right
            verticalCenter: parent.verticalCenter
        }
        width: root.stroke
        height: width
        radius: width / 2
        color: root.played
        visible: root.hx < root.width - root.gap * 2
    }

    Rectangle {
        x: root.hx - width / 2
        anchors.verticalCenter: parent.verticalCenter
        width: mouse.pressed ? 8 : 6
        height: mouse.containsMouse || mouse.pressed ? root.height : root.height * 0.75
        radius: width / 2
        color: root.played
        Behavior on height {
            Anim {
                type: "fast"
            }
        }
        Behavior on width {
            Anim {
                type: "fast"
            }
        }
    }

    MouseArea {
        id: mouse
        anchors {
            fill: parent
            topMargin: -8
            bottomMargin: -8
        }
        enabled: root.interactive
        hoverEnabled: true
        preventStealing: true
        cursorShape: root.interactive ? Qt.PointingHandCursor : Qt.ArrowCursor
        function at(x) {
            return Math.max(0, Math.min(1, x / root.width));
        }
        onPressed: e => {
            holdTimer.stop();
            root.holdValue = -1;
            root.dragValue = at(e.x);
        }
        onPositionChanged: e => {
            if (pressed)
                root.dragValue = at(e.x);
        }
        onReleased: e => {
            const v = at(e.x);
            root.holdValue = v;
            root.dragValue = -1;
            holdTimer.restart();
            root.seek(v);
        }
        onCanceled: root.dragValue = -1
    }

    function wavePath(w, mid) {
        const q = wl / 4;
        let d = "M 0 " + mid;
        for (let x = 0; x < w; x += wl)
            d += " Q " + (x + q) + " " + (mid - amp * 2) + " " + (x + 2 * q) + " " + mid + " Q " + (x + 3 * q) + " " + (mid + amp * 2)
                    + " " + (x + wl) + " " + mid;
        return d;
    }
}
