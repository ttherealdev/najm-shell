import QtQuick
import M3Shapes
import Quickshell
import Quickshell.Widgets
import "../../components"
import "../../components/Wheel.js" as W
import "../../theme"

Item {
    id: root
    required property var modelData
    required property int index
    property bool selected: false
    property bool armed: false
    property bool launching: false
    property bool stagger: false
    property bool animate: true
    property real spin: 0
    signal hovered(real gx, real gy)
    signal activated
    signal wheeled(real angle, real pixels)

    function seed(text) {
        let h = 7;
        for (const ch of (text ?? ""))
            h = (h * 31 + ch.charCodeAt(0)) % 1000003;
        return h;
    }
    readonly property int hash: seed(modelData.id || modelData.name)
    readonly property var scatter: [MaterialShape.Cookie4Sided, MaterialShape.Cookie6Sided, MaterialShape.Cookie7Sided, MaterialShape.Cookie9Sided,
        MaterialShape.Clover4Leaf, MaterialShape.Pentagon, MaterialShape.Gem, MaterialShape.Puffy, MaterialShape.Flower,
        MaterialShape.Circle, MaterialShape.Square, MaterialShape.Arch, MaterialShape.Ghostish, MaterialShape.Diamond]
    readonly property var stars: [MaterialShape.SoftBurst, MaterialShape.Sunny, MaterialShape.Flower, MaterialShape.Clover4Leaf,
        MaterialShape.Cookie9Sided, MaterialShape.Puffy, MaterialShape.Gem, MaterialShape.Ghostish, MaterialShape.Heart]
    readonly property var tones: [Colors.primaryContainer, Colors.secondaryContainer, Colors.tertiaryContainer,
        Colors.surfaceContainerHighest]

    property real pop: animate ? 0 : 1
    Component.onCompleted: if (animate)
                               popIn.start()
    SequentialAnimation {
        id: popIn
        PauseAnimation {
            duration: root.stagger ? Math.min(root.index, 30) * Theme.launcher.stagger : 0
        }
        NumberAnimation {
            target: root
            property: "pop"
            to: 1
            duration: root.stagger ? Theme.anim.island : Theme.anim.medium
            easing.type: Easing.OutBack
            easing.overshoot: 1.6
        }
    }

    MaterialShape {
        id: star
        anchors.horizontalCenter: parent.horizontalCenter
        y: 10
        width: Theme.launcher.tileShape
        height: width
        implicitSize: width
        shape: root.launching ? MaterialShape.SoftBurst : root.armed ? MaterialShape.Burst : root.selected ? root.stars[root.hash
                                                                                                                        % root.stars.length] :
                                                                                                             root.scatter[root.hash
                                                                                                                          % root.scatter.length]
        rotation: root.launching ? 140 : root.selected || root.armed ? root.spin * 1.5 : (root.hash % 4) * 22
        color: root.armed ? Colors.error : root.selected || root.launching ? Colors.primary : root.tones[root.hash % root.tones.length]
        scale: root.pop * (root.launching ? 1.4 : mouse.pressed ? 0.86 : root.selected ? 1.14 : 1)
        animationDuration: Theme.anim.island
        animationEasing.type: Easing.OutBack
        animationEasing.overshoot: Theme.anim.overshoot
        Behavior on color {
            ColorAnimation {
                duration: Theme.anim.medium
            }
        }
        Behavior on scale {
            enabled: root.pop >= 1
            Anim {
                type: "island"
            }
        }
        Behavior on rotation {
            enabled: root.launching
            Anim {
                type: "island"
            }
        }
    }
    IconImage {
        visible: root.modelData.image !== ""
        anchors.centerIn: star
        implicitSize: Theme.launcher.tileIcon
        source: visible ? Quickshell.iconPath(root.modelData.image, "application-x-executable") : ""
        asynchronous: true
        scale: star.scale
    }
    Icon {
        visible: root.modelData.image === ""
        anchors.centerIn: star
        name: root.modelData.icon
        fill: root.selected ? 1 : 0
        font.pixelSize: 28
        scale: star.scale
        color: root.armed ? Colors.surface : root.selected ? Colors.textOnPrimary : Colors.textOnSurface
    }
    Txt {
        anchors {
            top: star.bottom
            topMargin: 10
            horizontalCenter: parent.horizontalCenter
        }
        width: parent.width - 8
        horizontalAlignment: Text.AlignHCenter
        text: root.armed ? "Again to confirm" : root.modelData.name
        elide: Text.ElideRight
        font.pixelSize: Theme.font.small + 1
        font.weight: root.selected ? Font.DemiBold : Font.Normal
        color: root.armed ? Colors.error : root.selected ? Colors.textOnSecondaryContainer : Colors.textOnSurface
        opacity: root.pop
    }

    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor

        onPositionChanged: m => {
            const p = mapToGlobal(m.x, m.y);
            root.hovered(p.x, p.y);
        }
        onClicked: root.activated()
        onWheel: w => root.wheeled(w.angleDelta.y, W.touch(w) ? w.pixelDelta.y : 0)
    }
}
