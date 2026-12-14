import QtQuick
import "Wheel.js" as W

WheelHandler {
    id: w
    property var flick: {
        let p = parent;
        while (p && p.flickableDirection === undefined)
            p = p.parent;
        return p;
    }
    property bool horizontal: false
    property real step: 100
    property bool takeOver: true
    readonly property bool running: glide.running

    target: null
    acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad

    readonly property real lo: !flick ? 0 : horizontal ? flick.originX : flick.originY
    readonly property real hi: !flick ? 0 : lo + Math.max(0, horizontal ? flick.contentWidth - flick.width : flick.contentHeight - flick.height)
    function clamp(v) {
        return Math.max(lo, Math.min(hi, v));
    }
    function pos() {
        return horizontal ? flick.contentX : flick.contentY;
    }
    function put(v) {
        if (horizontal)
            flick.contentX = v;
        else
            flick.contentY = v;
    }

    Component.onCompleted: if (takeOver && flick)
                               flick.interactive = false

    property NumberAnimation glide: NumberAnimation {
        target: w.flick
        property: w.horizontal ? "contentX" : "contentY"
        duration: 300
        easing.type: Easing.OutCubic
    }

    onWheel: e => {
        if (!w.flick)
            return;
        const d = W.delta(e, w.horizontal);
        if (W.touch(e) && d.pixel !== 0) {
            w.glide.stop();
            w.put(w.clamp(w.pos() - d.pixel));
        } else if (d.angle !== 0) {
            const base = w.glide.running ? w.glide.to : w.pos();
            w.glide.stop();
            w.glide.from = w.pos();
            w.glide.to = w.clamp(base - d.angle / 120 * w.step);
            w.glide.start();
        }
        e.accepted = true;
    }
}
