import QtQuick
import "../components"
import "../services"
import "../theme"
import "launcher"

Item {
    id: root

    property bool demo: false

    PanelMachine {
        id: machine
        hoverOpens: Config.launcher.hoverOpen && !root.demo
        hoverDelay: Config.launcher.hoverDelay
        leaveDelay: 350
        hold: Launcher.query !== ""
        onMoved: (from, to) => {
            if (from === "hidden")
                Qt.callLater(() => root.content?.opened());
        }
    }
    readonly property bool shown: machine.shown
    readonly property bool pinned: machine.pinned
    readonly property bool engaged: pinned || Launcher.query !== ""

    readonly property var content: panelLoader.item

    readonly property Item edgeItem: edge
    readonly property Item panelItem: panel

    readonly property bool dockWalls: Launcher.wallMode && Config.launcher.wallStyle === "dock"
    property int w: dockWalls ? Math.min(root.width - 160, 1180) : Theme.launcher.width
    property int h: dockWalls ? 290 : Theme.launcher.height
    Behavior on w {
        Anim {
            type: "island"
        }
    }
    Behavior on h {
        Anim {
            type: "island"
        }
    }
    readonly property int inset: Theme.frame.size
    readonly property int dragThreshold: 50
    readonly property bool hovering: edgeHover.hovered || panelHover.hovered

    property real offsetScale: shown ? 0 : 1
    Behavior on offsetScale {
        NumberAnimation {
            duration: 500 * Theme.anim.k
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Theme.anim.expressiveSpatial
        }
    }

    readonly property var shape: panel.visible ? {
                                                     x: panel.x,
                                                     y: panel.y,
                                                     w: w,
                                                     h: h,
                                                     radius: Theme.launcher.radius,
                                                     m: jelly.m
                                                 } : null

    function open() {
        machine.send("hoverHeld");
    }
        function openPinned() {
            machine.send("pin");
        }
            function close() {
                machine.send("close");
            }
                function toggle() {
                    machine.send("toggle");
                }

                    Connections {
                        target: Launcher
                        function onLaunched() {
                            root.close();
                        }
                    }
                    Timer {
                        running: root.demo
                        interval: 1600
                        repeat: true
                        triggeredOnStart: true
                        onTriggered: root.shown ? root.close() : root.openPinned()
                    }
                    onDemoChanged: if (!demo)
                                       close()

                    JellyBody {
                        id: jelly
                        amount: 0.1
                        running: panel.visible
                        px: panel.x + panel.width / 2
                        py: panel.y + panel.height / 2
                    }

                    onHoveringChanged: if (!demo)
                                           machine.pointer(hovering)

                    Item {
                        id: edge
                        x: (root.width - root.w) / 2 - Theme.frame.radius
                        y: root.height - root.inset - 6
                        width: root.w + Theme.frame.radius * 2
                        height: root.inset + 6

                        HoverHandler {
                            id: edgeHover
                            cursorShape: Qt.PointingHandCursor
                        }
                        TapHandler {
                            onTapped: root.openPinned()
                        }
                        DragHandler {
                            target: null
                            xAxis.enabled: false
                            onActiveTranslationChanged: if (activeTranslation.y < -root.dragThreshold)
                                                            root.openPinned()
                        }

                        Rectangle {
                            anchors {
                                horizontalCenter: parent.horizontalCenter
                                bottom: parent.bottom
                                bottomMargin: root.inset + 1
                            }
                            width: edgeHover.hovered ? 96 : 56
                            height: edgeHover.hovered ? 5 : 3
                            radius: height / 2
                            color: Colors.primary
                            opacity: root.offsetScale * (edgeHover.hovered ? 0.9 : 0.35)
                            Behavior on width {
                                Anim {
                                    type: "island"
                                }
                            }
                            Behavior on height {
                                Anim {
                                    type: "island"
                                }
                            }
                        }
                    }

                    Item {
                        id: panel
                        x: (root.width - root.w) / 2
                        y: root.height - root.inset - root.h + (root.h + 5) * root.offsetScale
                        width: root.w
                        height: root.h
                        visible: root.offsetScale < 1

                        HoverHandler {
                            id: panelHover
                        }
                        DragHandler {
                            target: null
                            xAxis.enabled: false
                            onActiveTranslationChanged: if (activeTranslation.y > root.dragThreshold)
                                                            root.close()
                        }

                        Loader {
                            id: panelLoader
                            anchors.fill: parent
                            active: panel.visible || linger.running
                            opacity: 1 - root.offsetScale
                            transform: Matrix4x4 {
                                matrix: jelly.matrixAround(root.w / 2, root.h / 2)
                            }
                            sourceComponent: LauncherPanel {
                                active: root.shown
                                onCloseRequested: root.close()
                            }
                            onLoaded: if (root.shown)
                                          item.opened()
                        }

                        Timer {
                            id: linger
                            interval: 8000
                            running: !panel.visible
                        }
                    }
                }
