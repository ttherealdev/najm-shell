import QtQuick
import "../services"
import "../theme"

Item {
    id: root
    property bool running: true
    property int count: 40
    property color color: Colors.primary
    property real smooth: 0.55
    property real gain: 1.0
    readonly property real bass: {
        let s = 0;
        for (let i = 0; i < 4; i++)
            s += lv[Math.floor(count / 2) + i - 2] ?? 0;
        return s / 4;
    }

    property bool counted: false
    onRunningChanged: sync()
    Component.onCompleted: {
        lv = new Array(count).fill(0);
        sync();
    }
    Component.onDestruction: if (counted)
                                 Cava.wanted -= 1
    function sync() {
        if (running && !counted) {
            Cava.wanted += 1;
            counted = true;
        } else if (!running && counted) {
            Cava.wanted -= 1;
            counted = false;
        }
    }

    property var lv: []
    function step(src) {
        const n = count, m = src.length, sm = Math.max(0, Math.min(0.95, smooth));
        const out = new Array(n);
        for (let i = 0; i < n; i++) {
            const pos = Math.abs(i - (n - 1) / 2) / ((n - 1) / 2);
            const t = pos * (m - 1);
            const a = Math.floor(t), f = t - a;
            const v = Math.min(1, ((src[a] ?? 0) * (1 - f) + (src[a + 1] ?? src[a] ?? 0) * f) * gain);
            const p = lv[i] ?? 0;
            out[i] = v > p ? p + (v - p) * (1 - sm * 0.45) : p + (v - p) * (1 - sm);
        }
        lv = out;
    }
    Connections {
        target: Cava
        function onValuesChanged() {
            root.step(Cava.values);
        }
    }

    Row {
        anchors.bottom: parent.bottom
        anchors.horizontalCenter: parent.horizontalCenter
        readonly property real slot: root.width / root.count
        spacing: slot * 0.35
        Repeater {
            model: root.count
            Rectangle {
                required property int index
                anchors.bottom: parent.bottom
                width: parent.slot * 0.65
                height: Math.max(width, root.height * (root.lv[index] ?? 0))
                radius: width / 2
                color: root.color
                opacity: 0.35 + 0.65 * Math.min(1, (root.lv[index] ?? 0) * 1.6)
            }
        }
    }
}
