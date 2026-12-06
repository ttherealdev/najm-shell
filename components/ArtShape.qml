import QtQuick
import QtQuick.Effects
import M3Shapes
import "../theme"

Item {
    id: root
    property string source
    property int shape: MaterialShape.Cookie9Sided
    property color fill: Colors.primaryContainer
    property color ink: Colors.textOnPrimaryContainer
    readonly property bool hasArt: img.status === Image.Ready

    MaterialShape {
        id: mask
        anchors.fill: parent
        implicitSize: width
        shape: root.shape
        color: root.fill
        animationDuration: Theme.anim.island * 1.4
        animationEasing.type: Easing.OutBack
        animationEasing.overshoot: Theme.anim.overshoot
        layer.enabled: true
        layer.smooth: true
        layer.samples: 4
        Behavior on color {
            ColorAnimation {
                duration: Theme.anim.slow
            }
        }

        Icon {
            anchors.centerIn: parent
            visible: !root.hasArt
            name: "music_note"
            fill: 1
            font.pixelSize: parent.width * 0.32
            color: root.ink
        }
    }

    Image {
        id: img
        anchors.fill: parent
        visible: false
        source: root.source
        asynchronous: true
        cache: false
        retainWhileLoading: true
        fillMode: Image.PreserveAspectCrop
        sourceSize.width: width
        sourceSize.height: height
    }

    MultiEffect {
        anchors.fill: parent
        source: img
        visible: root.hasArt
        maskEnabled: true
        maskSource: mask
        maskThresholdMin: 0.5
        maskSpreadAtMin: 1
    }
}
