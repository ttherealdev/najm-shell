import QtQuick
import "../../components"
import "../../services"
import "../../theme"

Item {
    id: root

    property Item leftIsland
    property Item centerIsland
    property Item rightIsland
    property bool blocked: false

    readonly property Item island: Config.notifs.popupAt === "left" ? leftIsland : Config.notifs.popupAt === "right" ? rightIsland :
                                                                                                                       centerIsland

    readonly property var entries: Notifs.popups.map(k => Notifs.find(k)).filter(e => e)
    readonly property bool shown: entries.length > 0 && !blocked

    // Growing out of an island, the surface is as wide as that island (a long window title makes it wide):
    // the cards have to fill it, not stop at their usual width
    readonly property real w: cut && island ? Math.max(400, Math.min(island.width, width - Theme.frame.size * 2)) : 400
    property int h: Math.max(60, stack.implicitHeight + 12)
    Behavior on h {
        enabled: panel.visible
        Anim {
            type: "island"
        }
    }

    readonly property bool band: Theme.bar.style === "band"
    readonly property bool cut: Config.bar.panels === "morph" && Theme.bar.style !== "band"
    readonly property var shape: !panel.visible ? null : {
                                                      x: panel.x,
                                                      y: panel.y + slide.y,
                                                      w: w,
                                                      h: h,
                                                      radius: 26,
                                                      m: jelly.m,
                                                      melt: band ? "full" : Theme.bar.style === "islands"
                                                  }

    property real offsetScale: shown ? 0 : 1
    Behavior on offsetScale {
        NumberAnimation {
            duration: 520 * Theme.anim.k
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Theme.anim.expressiveSpatial
        }
    }
    JellyBody {
        id: jelly
        amount: 0.14
        running: panel.visible
        px: panel.x + panel.width / 2
        py: panel.y + slide.y + panel.height / 2
    }

    Connections {
        target: Notifs
        function onPopped() {
            jelly.poke?.();
        }
    }

    readonly property Item panelItem: panel
    Item {
        id: panel
        x: !root.island ? 0 : root.cut ? Math.max(Theme.frame.size, Math.min(root.width - Theme.frame.size - root.w, Config.notifs.popupAt
                                                                             === "left" ? root.island.x : Config.notifs.popupAt === "right"
                                                                                          ? root.island.x + root.island.width - root.w :
                                                                                            root.island.x + root.island.width / 2 - root.w
                                                                                            / 2)) : Config.notifs.popupAt === "left"
                                         ? Theme.hangX(root.island.x, root.island.width, root.w, true, Theme.frame.size, root.width
                                                       - Theme.frame.size) : Config.notifs.popupAt === "right" ? Theme.hangX(root.island.x,
                                                                                                                             root.island.width,
                                                                                                                             root.w, false,
                                                                                                                             Theme.frame.size,
                                                                                                                             root.width
                                                                                                                             - Theme.frame.size) :
                                                                                                                 Math.max(Theme.frame.size,
                                                                                                                          Math.min(root.width
                                                                                                                                   - Theme.frame.size
                                                                                                                                   - root.w, root.island.x
                                                                                                                                   + root.island.width
                                                                                                                                   / 2 - root.w
                                                                                                                                   / 2))
        y: (root.island ? root.island.y + root.island.height : 0) - (root.cut ? 0 : (root.h + 8) * root.offsetScale)
        width: root.w
        height: root.h
        visible: root.offsetScale < 1
        clip: root.cut

        Item {
            id: slide
            width: parent.width
            height: parent.height
            y: root.cut ? -(root.h + 8) * root.offsetScale : 0

            Column {
                id: stack
                anchors {
                    left: parent.left
                    right: parent.right
                    top: parent.top
                    margins: 6
                }
                spacing: 0
                opacity: 1 - root.offsetScale
                transform: Matrix4x4 {
                    matrix: jelly.matrixAround(root.w / 2, root.h / 2)
                }
                Repeater {
                    model: root.entries
                    delegate: Column {
                        id: slot
                        required property var modelData
                        required property int index
                        width: stack.width
                        Rectangle {
                            visible: slot.index > 0
                            width: parent.width - 32
                            height: 1
                            x: 16
                            color: Colors.outlineVariant
                            opacity: 0.5
                        }
                        NotifCard {
                            width: parent.width
                            entry: slot.modelData
                            popup: true
                            onTimedOut: Notifs.unpop(slot.modelData.key)
                        }
                    }
                }
            }
        }
    }
}
