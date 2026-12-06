import QtQuick
import "../components"
import "../services"
import "../theme"
import "player"

Item {
    id: root

    property bool demo: false

    PanelMachine {
        id: machine
        hoverOpens: Config.player.hoverOpen && !root.demo
        hoverDelay: Config.player.hoverDelay
        leaveDelay: 300
        hold: root.content?.busy ?? false
    }
    readonly property bool shown: machine.shown
    readonly property bool pinned: machine.pinned
    property bool lyricsWanted: true

    readonly property Item edgeItem: edge
    readonly property Item cardItem: card
    readonly property bool lyrics: lyricsWanted

    readonly property var content: cardLoader.item

    readonly property int cardW: Theme.player.width
    readonly property int cardH: Theme.player.height
    readonly property int inset: Theme.frame.size
    readonly property int dragThreshold: 50
    readonly property bool hovering: edgeHover.hovered || cardHover.hovered

    property real offsetScale: shown ? 0 : 1
    Behavior on offsetScale {
        NumberAnimation {
            duration: 500 * Theme.anim.k
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Theme.anim.expressiveSpatial
        }
    }

    implicitWidth: inset + cardW * 1.5
    implicitHeight: cardH * 1.4

    readonly property var shape: card.visible ? {
                                                    x: card.x,
                                                    y: card.y,
                                                    w: cardW,
                                                    h: cardH,
                                                    radius: Theme.player.radius,
                                                    m: jelly.m
                                                } : null

    function peek() {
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
                    function toggleLyrics() {
                        lyricsWanted = !lyricsWanted;
                        machine.send("pin");
                    }

                        JellyBody {
                            id: jelly
                            amount: 0.2
                            running: card.visible
                            px: card.x + card.width / 2
                            py: card.y + card.height / 2
                        }

                        Timer {
                            running: root.demo
                            interval: 1500
                            repeat: true
                            triggeredOnStart: true
                            onTriggered: root.shown ? root.close() : root.openPinned()
                        }
                        onDemoChanged: if (!demo)
                                           close()

                        onHoveringChanged: if (!demo)
                                               machine.pointer(hovering)

                        Item {
                            id: edge
                            x: 0
                            y: card.y - Theme.frame.radius
                            width: root.inset + 6
                            height: root.cardH + Theme.frame.radius * 2

                            HoverHandler {
                                id: edgeHover
                                cursorShape: Qt.PointingHandCursor
                            }
                            TapHandler {
                                onTapped: machine.send("pin")
                            }
                            WheelHandler {
                                onWheel: event => Media.stepVolume(event.angleDelta.y > 0 ? 1 : -1)
                            }
                            DragHandler {
                                target: null
                                yAxis.enabled: false
                                onActiveTranslationChanged: {
                                    if (activeTranslation.x > root.dragThreshold)
                                        machine.send("pin");
                                    else if (activeTranslation.x < -root.dragThreshold)
                                        machine.send("close");
                                }
                            }

                            Rectangle {
                                anchors {
                                    left: parent.left
                                    leftMargin: root.inset + 1
                                    verticalCenter: parent.verticalCenter
                                }
                                width: edgeHover.hovered ? 5 : 3
                                height: edgeHover.hovered ? 72 : 44
                                radius: width / 2
                                color: Media.tone("primary")
                                opacity: root.offsetScale * (edgeHover.hovered ? 0.9 : Media.playing ? 0.5 : 0.3)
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
                            id: card
                            x: root.inset - (root.cardW + 5) * root.offsetScale
                            width: root.cardW
                            height: root.cardH
                            anchors.verticalCenter: parent.verticalCenter
                            visible: root.offsetScale < 1

                            HoverHandler {
                                id: cardHover
                            }
                            DragHandler {
                                target: null
                                yAxis.enabled: false
                                onActiveTranslationChanged: if (activeTranslation.x < -root.dragThreshold)
                                                                root.close()
                            }

                            Loader {
                                id: cardLoader
                                anchors.fill: parent
                                active: card.visible || linger.running
                                opacity: 1 - root.offsetScale
                                transform: Matrix4x4 {
                                    matrix: jelly.matrixAround(root.cardW / 2, root.cardH / 2)
                                }
                                sourceComponent: PlayerCard {
                                    active: root.offsetScale < 0.5
                                    pinned: root.pinned
                                    lyrics: root.lyricsWanted
                                    onLyricsChanged: root.lyricsWanted = lyrics
                                    onPinToggled: machine.send(root.pinned ? "unpin" : "pin")
                                    onCloseRequested: root.close()
                                }
                            }

                            Timer {
                                id: linger
                                interval: 5000
                                running: !card.visible
                            }
                        }
                    }
