import QtQuick
import M3Shapes
import "../../components"
import "../../theme"

Row {
    id: root
    property string value: "islands"
    signal picked(string style)
    spacing: Theme.spacing.md

    readonly property var styles: [
        {
            key: "islands",
            name: "Islands",
            sub: "Melt out of the frame"
        },
        {
            key: "band",
            name: "Band",
            sub: "The frame's top is the bar"
        },
        {
            key: "pills",
            name: "Pills",
            sub: "Float off the frame"
        }
    ]

    Repeater {
        model: root.styles
        Rectangle {
            id: card
            required property var modelData
            readonly property bool on: root.value === modelData.key
            width: (root.width - root.spacing * 2) / 3
            height: width * 0.62 + 56
            radius: Theme.radius.large
            color: on ? Colors.secondaryContainer : mouse.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainer
            border.width: on ? 2 : 0
            border.color: Colors.primary
            scale: mouse.pressed ? 0.96 : 1
            Behavior on color {
                ColorAnimation {
                    duration: Theme.anim.fast
                }
            }
            Behavior on scale {
                Anim {
                    type: "island"
                }
            }

            Rectangle {
                id: screen
                x: 10
                y: 10
                width: parent.width - 20
                height: width * 0.62
                radius: Theme.radius.medium
                clip: true
                gradient: Gradient {
                    orientation: Gradient.Horizontal
                    GradientStop {
                        position: 0
                        color: Colors.primaryContainer
                    }
                    GradientStop {
                        position: 1
                        color: Colors.tertiaryContainer
                    }
                }
                readonly property real t: 5
                readonly property real bh: 15
                readonly property string s: card.modelData.key
                function piece(x, w, side) {
                    if (s === "band")
                        return null;
                    if (s === "pills")
                        return {
                            x: x,
                            y: t + 3,
                            w: w,
                            h: bh,
                            tl: bh / 2,
                            tr: bh / 2,
                            br: bh / 2,
                            bl: bh / 2,
                            melt: false,
                            color: Colors.surface
                        };
                    return {
                        x: x,
                        y: t - 8,
                        w: w,
                        h: bh + 8,
                        br: side === "r" ? 0 : 7,
                        bl: side === "l" ? 0 : 7,
                        color: Colors.surface
                    };
                }
                LiquidSurface {
                    shadow: false
                    anchors.fill: parent
                    k: 7
                    frameRadius: 7
                    color: Colors.surface
                    frame: Qt.vector4d(screen.t, screen.s === "band" ? screen.t + screen.bh : screen.t, screen.t, screen.t)
                    shapes: [screen.piece(screen.s === "pills" ? screen.t + 3 : screen.t, screen.width * 0.26, "l"), screen.piece(
                            screen.width * 0.39, screen.width * 0.22, ""), screen.piece(screen.width * (screen.s === "pills" ? 0.70 : 0.72)
                                                                                        - (screen.s === "pills" ? 3 : 0), screen.width * 0.28
                                                                                        - screen.t, "r")]
                }
            }

            Column {
                anchors {
                    left: parent.left
                    leftMargin: 14
                    top: screen.bottom
                    topMargin: 10
                }
                spacing: 1
                Txt {
                    text: card.modelData.name
                    font.weight: Font.DemiBold
                    color: card.on ? Colors.textOnSecondaryContainer : Colors.textOnSurface
                }
                Txt {
                    text: card.modelData.sub
                    font.pixelSize: Theme.font.small
                    color: card.on ? Colors.textOnSecondaryContainer : Colors.textOnSurfaceVariant
                }
            }
            MaterialShape {
                anchors {
                    right: parent.right
                    rightMargin: 12
                    bottom: parent.bottom
                    bottomMargin: 14
                }
                width: 26
                height: 26
                implicitSize: 26
                shape: MaterialShape.Cookie9Sided
                color: Colors.primary
                scale: card.on ? 1 : 0
                rotation: card.on ? 0 : -90
                Behavior on scale {
                    Anim {
                        type: "island"
                    }
                }
                Behavior on rotation {
                    Anim {
                        type: "island"
                    }
                }
                Icon {
                    anchors.centerIn: parent
                    name: "check"
                    fill: 1
                    font.pixelSize: 16
                    color: Colors.textOnPrimary
                }
            }
            MouseArea {
                id: mouse
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: root.picked(card.modelData.key)
            }
        }
    }
}
