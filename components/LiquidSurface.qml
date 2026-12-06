import QtQuick
import QtQuick.Effects
import "../theme"

Item {
    id: root

    property var shapes: []
    property real k: Theme.bar.flare
    property real frameRadius: Theme.frame.radius
    property vector4d frame: Qt.vector4d(0, 0, 0, 0)
    property color color: Colors.barPanel
    property bool shadow: true
    property vector4d attach: Qt.vector4d(0, 0, 0, 0)

    readonly property real margin: 50

    Item {
        anchors.fill: parent
        layer.enabled: root.shadow
        layer.effect: MultiEffect {
            shadowEnabled: true
            blurMax: 15
            shadowColor: Qt.rgba(0, 0, 0, 0.7)
        }

        ShaderEffect {
            id: fx
            anchors.fill: parent

            readonly property vector2d area: Qt.vector2d(width, height)
            readonly property real k: Math.max(1, root.k)
            readonly property real invRadius: root.frameRadius
            readonly property vector4d outer: Qt.vector4d(width / 2, height / 2, width / 2 + root.margin, height / 2 + root.margin)
            readonly property vector4d inner: {
                const f = root.frame;
                return Qt.vector4d((f.x + width - f.z) / 2, (f.y + height - f.w) / 2, Math.max(1, (width - f.x - f.z) / 2), Math.max(1, (
                                                                                                                                         height - f.y
                                                                                                                                         - f.w) / 2));
            }
            readonly property color color: root.color
            readonly property vector4d attach: root.attach

            function smoothstep(a, b, x) {
                const t = Math.max(0, Math.min(1, (x - a) / (b - a)));
                return t * t * (3 - 2 * t);
            }
            function sdBox(px, py, cx, cy, hw, hh) {
                const dx = Math.abs(px - cx) - hw, dy = Math.abs(py - cy) - hh;
                return Math.hypot(Math.max(dx, 0), Math.max(dy, 0)) + Math.min(Math.max(dx, dy), 0);
            }

            function data(i) {
                const o = root.shapes[i] ?? null;
                if (!o || o.w <= 0 || o.h <= 0)
                    return null;
                const m = o.m ?? [1, 0, 0, 1];
                const m00 = m[0], m01 = m[1], m10 = m[2], m11 = m[3];
                const cx = o.x + o.w / 2, cy = o.y + o.h / 2, hw = o.w / 2, hh = o.h / 2;
                const det = m00 * m11 - m01 * m10;
                const invDet = Math.abs(det) > 1e-6 ? 1 / det : 1;
                const halfTr = 0.5 * (m00 + m11), halfDiff = 0.5 * (m00 - m11);
                const minEig = halfTr - Math.sqrt(halfDiff * halfDiff + m01 * m01);

                const maxR = Math.min(o.w, o.h) / 2;
                const base = [o.tr ?? o.radius ?? 0, o.br ?? o.radius ?? 0, o.bl ?? o.radius ?? 0, o.tl ?? o.radius ?? 0];
                const corners = [[cx + hw, cy - hh], [cx + hw, cy + hh], [cx - hw, cy + hh], [cx - hw, cy - hh]];
                const fill = o.melt !== false;
                const r = base.map((b, j) => {
                    const sd = sdBox(corners[j][0], corners[j][1], inner.x, inner.y, inner.z, inner.w);
                    return Math.max(Math.min(b, maxR) * (fill ? smoothstep(0, k, -sd) : 1), 2);
                });
                return {
                    g: Qt.vector4d(cx, cy, hw, hh),
                    p: Qt.vector4d(o.melt === false ? 0 : o.melt === "full" ? 2 : 1, o.offX ?? 0, o.offY ?? 0, minEig),
                    i: Qt.vector4d(m11 * invDet, -m10 * invDet, -m01 * invDet, m00 * invDet),
                    s: Qt.vector4d(Math.abs(m00) * hw + Math.abs(m01) * hh, Math.abs(m10) * hw + Math.abs(m11) * hh, 0, 0),
                    r: Qt.vector4d(r[0], r[1], r[2], r[3])
                };
            }
            readonly property var d: [data(0), data(1), data(2), data(3), data(4), data(5), data(6), data(7)]
            readonly property vector4d none: Qt.vector4d(0, 0, 0, 0)

            readonly property vector4d g0: d[0]?.g ?? none
            readonly property vector4d p0: d[0]?.p ?? none
            readonly property vector4d i0: d[0]?.i ?? none
            readonly property vector4d s0: d[0]?.s ?? none
            readonly property vector4d r0: d[0]?.r ?? none
            readonly property vector4d g1: d[1]?.g ?? none
            readonly property vector4d p1: d[1]?.p ?? none
            readonly property vector4d i1: d[1]?.i ?? none
            readonly property vector4d s1: d[1]?.s ?? none
            readonly property vector4d r1: d[1]?.r ?? none
            readonly property vector4d g2: d[2]?.g ?? none
            readonly property vector4d p2: d[2]?.p ?? none
            readonly property vector4d i2: d[2]?.i ?? none
            readonly property vector4d s2: d[2]?.s ?? none
            readonly property vector4d r2: d[2]?.r ?? none
            readonly property vector4d g3: d[3]?.g ?? none
            readonly property vector4d p3: d[3]?.p ?? none
            readonly property vector4d i3: d[3]?.i ?? none
            readonly property vector4d s3: d[3]?.s ?? none
            readonly property vector4d r3: d[3]?.r ?? none
            readonly property vector4d g4: d[4]?.g ?? none
            readonly property vector4d p4: d[4]?.p ?? none
            readonly property vector4d i4: d[4]?.i ?? none
            readonly property vector4d s4: d[4]?.s ?? none
            readonly property vector4d r4: d[4]?.r ?? none
            readonly property vector4d g5: d[5]?.g ?? none
            readonly property vector4d p5: d[5]?.p ?? none
            readonly property vector4d i5: d[5]?.i ?? none
            readonly property vector4d s5: d[5]?.s ?? none
            readonly property vector4d r5: d[5]?.r ?? none
            readonly property vector4d g6: d[6]?.g ?? none
            readonly property vector4d p6: d[6]?.p ?? none
            readonly property vector4d i6: d[6]?.i ?? none
            readonly property vector4d s6: d[6]?.s ?? none
            readonly property vector4d r6: d[6]?.r ?? none
            readonly property vector4d g7: d[7]?.g ?? none
            readonly property vector4d p7: d[7]?.p ?? none
            readonly property vector4d i7: d[7]?.i ?? none
            readonly property vector4d s7: d[7]?.s ?? none
            readonly property vector4d r7: d[7]?.r ?? none

            fragmentShader: Qt.resolvedUrl("../shaders/surface.frag.qsb")
        }
    }
}
