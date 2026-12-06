import QtQuick
import M3Shapes
import "../components"
import "../theme"

Rectangle {
    id: root

    property int count: 5
    property int focused: 1
    property var occupiedIds: []
    property var urgentIds: []
    property bool scrolls: true
    property bool jelly: true
    signal activated(int id)

    readonly property int slot: Theme.workspaces.slot
    readonly property int pad: Theme.workspaces.trackPadding
    function occupied(id) {
        return occupiedIds.indexOf(id) >= 0;
    }
    function urgent(id) {
        return urgentIds.indexOf(id) >= 0;
    }

    implicitWidth: count * slot + pad * 2
    implicitHeight: slot + pad * 2
    radius: height / 2
    color: Colors.surfaceContainer
    Behavior on implicitWidth {
        Anim {
            type: "emphasized"
        }
    }

    WheelHandler {
        enabled: root.scrolls
        property real acc: 0
        acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
        onWheel: e => {
            acc += e.angleDelta.y;
            if (Math.abs(acc) < 120)
                return;
            root.activated(Math.max(1, Math.min(root.count, root.focused + (acc < 0 ? 1 : -1))));
            acc = 0;
        }
    }

    Repeater {
        model: root.count
        Rectangle {
            required property int index
            readonly property int wsId: index + 1
            readonly property bool on: root.occupied(wsId)
            readonly property bool joinL: on && wsId > 1 && root.occupied(wsId - 1)
            readonly property bool joinR: on && root.occupied(wsId + 1) && wsId < root.count
            x: root.pad + index * root.slot - (joinL ? root.slot / 2 : 0)
            y: root.pad
            width: root.slot + (joinL ? root.slot / 2 : 0) + (joinR ? root.slot / 2 : 0)
            height: root.slot
            color: Colors.surfaceContainerHighest
            topLeftRadius: joinL ? 0 : height / 2
            bottomLeftRadius: topLeftRadius
            topRightRadius: joinR ? 0 : height / 2
            bottomRightRadius: topRightRadius
            opacity: on ? 1 : 0
            Behavior on opacity {
                Anim {
                    type: "fast"
                }
            }
            Behavior on topLeftRadius {
                Anim {
                    type: "fast"
                }
            }
            Behavior on topRightRadius {
                Anim {
                    type: "fast"
                }
            }
        }
    }

    Rectangle {
        id: indicator

        property real start: 0
        property real end: 0
        x: start
        width: end - start

        readonly property real stretch: Math.max(1, width / root.slot)
        height: root.jelly ? root.slot / Math.pow(stretch, 0.35) : root.slot
        y: root.pad + (root.slot - height) / 2
        radius: height / 2
        color: Colors.primary

        function move() {
            const s = root.pad + (root.focused - 1) * root.slot;
            const forward = s > start;
            const lead = Theme.anim.spatial, trail = lead * Theme.workspaces.trailFactor;
            startAnim.stop();
            endAnim.stop();
            startAnim.to = s;
            endAnim.to = s + root.slot;
            startAnim.duration = forward ? trail : lead;
            endAnim.duration = forward ? lead : trail;
            startAnim.start();
            endAnim.start();
        }
        NumberAnimation {
            id: startAnim
            target: indicator
            property: "start"
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Theme.anim.expressiveSpatial
        }
        NumberAnimation {
            id: endAnim
            target: indicator
            property: "end"
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Theme.anim.expressiveSpatial
        }
        Connections {
            target: root
            function onFocusedChanged() {
                indicator.move();
            }
        }
        Component.onCompleted: {
            start = root.pad + (root.focused - 1) * root.slot;
            end = start + root.slot;
        }
    }

    Repeater {
        model: root.count
        Item {
            id: cell
            required property int index
            readonly property int wsId: index + 1
            readonly property bool active: root.focused === wsId
            readonly property bool occ: root.occupied(wsId)
            readonly property bool alert: root.urgent(wsId) && !active
            property real spin: 0
            property int focusShape: MaterialShape.Cookie9Sided

            readonly property var focusShapes: [MaterialShape.Slanted, MaterialShape.Oval, MaterialShape.Pill, MaterialShape.Triangle,
                MaterialShape.Diamond, MaterialShape.Pentagon, MaterialShape.Gem, MaterialShape.VerySunny, MaterialShape.Sunny,
                MaterialShape.Cookie4Sided, MaterialShape.Cookie6Sided, MaterialShape.Cookie9Sided, MaterialShape.Cookie12Sided,
                MaterialShape.Clover4Leaf, MaterialShape.SoftBurst, MaterialShape.Ghostish]
            function pick() {
                focusShape = focusShapes[Math.floor(Math.random() * focusShapes.length)];
            }
            onActiveChanged: if (active)
                                 pick()
            Component.onCompleted: if (active)
                                       pick()

            x: root.pad + index * root.slot
            y: root.pad
            width: root.slot
            height: root.slot

            Rectangle {
                anchors.fill: parent
                radius: height / 2
                color: Colors.textOnSurface
                opacity: mouse.containsMouse && !cell.active ? 0.08 : 0
                Behavior on opacity {
                    Anim {
                        type: "fast"
                    }
                }
            }

            MaterialShape {
                anchors.centerIn: parent
                implicitSize: root.slot - 6
                width: implicitSize
                height: implicitSize
                shape: cell.alert ? MaterialShape.SoftBoom : cell.active ? cell.focusShape : cell.occ ? MaterialShape.Square :
                                                                                                        MaterialShape.Circle

                scale: cell.alert ? 0.7 : cell.active ? 2 / 3 : cell.occ ? 0.4 : 0.26
                rotation: cell.spin
                color: cell.alert ? Colors.tertiary : cell.active ? Colors.textOnPrimary : cell.occ ? Colors.textOnSurface : Colors.outline
                animationDuration: Theme.anim.spatial
                animationEasing.type: Easing.BezierSpline
                animationEasing.bezierCurve: Theme.anim.expressiveSpatial
                Behavior on scale {
                    Anim {
                        type: "island"
                    }
                }
                Behavior on color {
                    ColorAnimation {
                        duration: Theme.anim.medium
                    }
                }
            }

            NumberAnimation on spin {
                running: cell.alert
                from: 0
                to: 360
                duration: 2400
                loops: Animation.Infinite
                onStopped: cell.spin = 0
            }

            MouseArea {
                id: mouse
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: root.activated(cell.wsId)
            }
        }
    }
}
