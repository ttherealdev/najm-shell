import QtQuick
import "../../theme"

Canvas {
    id: g
    property var values: []
    property var values2: []
    property real max: 100
    property color color: Colors.primary
    property color color2: Colors.tertiary
    property int slots: 120
    property bool grid: true
    readonly property real ceil: max > 0 ? max : Math.max(1, ...values, ...values2) * 1.15

    onValuesChanged: requestPaint()
    onValues2Changed: requestPaint()
    onWidthChanged: requestPaint()
    onColorChanged: requestPaint()

    function path(ctx, vals) {
        const step = width / Math.max(1, slots - 1);
        const x0 = width - (vals.length - 1) * step;
        ctx.beginPath();
        vals.forEach((v, i) => {
            const x = x0 + i * step, y = height - Math.min(1, v / g.ceil) * (height - 2) - 1;
            i === 0 ? ctx.moveTo(x, y) : ctx.lineTo(x, y);
        });
        return x0;
    }
    onPaint: {
        const ctx = getContext("2d");
        ctx.reset();
        if (grid) {
            ctx.strokeStyle = Qt.alpha(Colors.outlineVariant, 0.35);
            ctx.lineWidth = 1;
            for (let i = 1; i < 4; i++) {
                const y = Math.round(height * i / 4) + 0.5;
                ctx.beginPath();
                ctx.moveTo(0, y);
                ctx.lineTo(width, y);
                ctx.stroke();
            }
        }
        if (values.length > 1) {
            const x0 = path(ctx, values);
            ctx.lineTo(width, height);
            ctx.lineTo(x0, height);
            ctx.closePath();
            const grad = ctx.createLinearGradient(0, 0, 0, height);
            grad.addColorStop(0, Qt.alpha(color, 0.45));
            grad.addColorStop(1, Qt.alpha(color, 0.03));
            ctx.fillStyle = grad;
            ctx.fill();
            path(ctx, values);
            ctx.strokeStyle = color;
            ctx.lineWidth = 2;
            ctx.lineJoin = "round";
            ctx.stroke();
        }
        if (values2.length > 1) {
            path(ctx, values2);
            ctx.strokeStyle = color2;
            ctx.lineWidth = 2;
            ctx.lineJoin = "round";
            ctx.stroke();
        }
    }
}
