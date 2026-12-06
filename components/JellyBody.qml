import QtQuick
import "../theme"

Item {
    id: root

    property real px: 0
    property real py: 0
    property real amount: 0.15
    property bool running: true
    property real stiffness: 200
    property real damping: 16
    readonly property real deformScale: amount * Math.max(0, Config.motion.deform) / 10000
    readonly property real maxStretch: 0.35

    property real m00: 1
    property real m01: 0
    property real m11: 1
    property real v00: 0
    property real v01: 0
    property real v11: 0
    readonly property var m: [m00, m01, m01, m11]

    property real lastX: 0
    property real lastY: 0
    property bool hasPrev: false
    property bool active: false

    function matrixAround(cx, cy) {
        return Qt.matrix4x4(m00, m01, 0, cx - m00 * cx - m01 * cy, m01, m11, 0, cy - m01 * cx - m11 * cy, 0, 0, 1, 0, 0, 0, 0, 1);
    }

    function rest() {
        m00 = 1;
        m01 = 0;
        m11 = 1;
        v00 = 0;
        v01 = 0;
        v11 = 0;
        active = false;
    }

    FrameAnimation {
        running: root.running && root.deformScale > 0
        onRunningChanged: {
            root.hasPrev = false;
            if (!running)
                root.rest();
        }
        onTriggered: {
            if (!root.hasPrev) {
                root.lastX = root.px;
                root.lastY = root.py;
                root.hasPrev = true;
                return;
            }
            const dt = frameTime;
            if (dt > 0.1 || dt < 0.001) {
                root.lastX = root.px;
                root.lastY = root.py;
                return;
            }

            const velX = (root.px - root.lastX) / dt;
            const velY = (root.py - root.lastY) / dt;
            root.lastX = root.px;
            root.lastY = root.py;
            const speed = Math.sqrt(velX * velX + velY * velY);

            if (!root.active) {
                if (speed < 5)
                    return;
                root.active = true;
            }

            let t00 = 1, t01 = 0, t11 = 1;
            if (speed > 5) {
                const stretch = 1 + Math.min(speed * root.deformScale, root.maxStretch);
                const compress = 1 / stretch;
                const c = velX / speed, s = velY / speed;
                t00 = stretch * c * c + compress * s * s;
                t01 = (stretch - compress) * c * s;
                t11 = stretch * s * s + compress * c * c;
            }

            const inv = 1 / (1 + root.damping * dt);
            root.v00 = (root.v00 - root.stiffness * (root.m00 - t00) * dt) * inv;
            root.m00 += root.v00 * dt;
            root.v01 = (root.v01 - root.stiffness * (root.m01 - t01) * dt) * inv;
            root.m01 += root.v01 * dt;
            root.v11 = (root.v11 - root.stiffness * (root.m11 - t11) * dt) * inv;
            root.m11 += root.v11 * dt;

            const delta = Math.abs(root.m00 - 1) + Math.abs(root.m01) + Math.abs(root.m11 - 1);
            const vel = Math.abs(root.v00) + Math.abs(root.v01) + Math.abs(root.v11);
            if (delta < 0.004 && vel < 0.05 && speed < 5)
                root.rest();
        }
    }
}
