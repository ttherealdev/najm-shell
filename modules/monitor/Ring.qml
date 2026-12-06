import QtQuick
import "../../components"
import "../../theme"

Item {
    id: r
    property real value: 0
    property string text: Math.round(value) + "%"
    property string label: ""
    property color color: Colors.primary
    property int thickness: 12
    implicitWidth: 132
    implicitHeight: 132

    property real shown: value
    Behavior on shown {
        NumberAnimation {
            duration: 600
            easing.type: Easing.OutCubic
        }
    }
    onShownChanged: arc.requestPaint()

    Canvas {
        id: arc
        anchors.fill: parent
        onPaint: {
            const ctx = getContext("2d");
            ctx.reset();
            const c = width / 2, rad = c - r.thickness / 2, a0 = Math.PI * 0.75, span = Math.PI * 1.5;
            ctx.lineCap = "round";
            ctx.lineWidth = r.thickness;
            ctx.strokeStyle = Colors.surfaceContainerHighest;
            ctx.beginPath();
            ctx.arc(c, c, rad, a0, a0 + span);
            ctx.stroke();
            ctx.strokeStyle = r.color;
            ctx.beginPath();
            ctx.arc(c, c, rad, a0, a0 + span * Math.max(0.005, Math.min(1, r.shown / 100)));
            ctx.stroke();
        }
    }
    Column {
        anchors.centerIn: parent
        Txt {
            anchors.horizontalCenter: parent.horizontalCenter
            text: r.text
            font.pixelSize: 28
            font.weight: Font.Bold
            font.features: {
                "tnum": 1
            }
        }
        Txt {
            anchors.horizontalCenter: parent.horizontalCenter
            text: r.label
            font.pixelSize: Theme.font.small
            color: Colors.textOnSurfaceVariant
        }
    }
}
