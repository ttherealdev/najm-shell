import QtQuick
import QtQuick.Layouts
import M3Shapes
import "../../components"
import "../../theme"

Rectangle {
    id: root
    property string icon
    property string title
    property string subtitle
    property string part: ""
    property bool clickable: false
    default property alias control: slot.data
    property alias extra: below.data
    signal clicked

    readonly property bool hovered: hover.hovered
    readonly property var place: parent && parent.position ? parent.position(root) : ({
                                                                                          first: true,
                                                                                          last: true
                                                                                      })

    Layout.fillWidth: true
    implicitHeight: content.implicitHeight + Theme.spacing.lg * 2
    topLeftRadius: place.first ? Theme.radius.large : 6
    topRightRadius: topLeftRadius
    bottomLeftRadius: place.last ? Theme.radius.large : 6
    bottomRightRadius: bottomLeftRadius
    color: hover.hovered ? Colors.surfaceContainerHighest : Colors.surfaceContainerHigh
    opacity: enabled ? 1 : 0.5
    Behavior on color {
        ColorAnimation {
            duration: Theme.anim.fast
        }
    }
    Behavior on opacity {
        Anim {
            type: "fast"
        }
    }

    HoverHandler {
        id: hover
        cursorShape: root.clickable ? Qt.PointingHandCursor : Qt.ArrowCursor
    }
    TapHandler {
        id: tap
        enabled: root.clickable
        onTapped: root.clicked()
    }

    scale: tap.pressed ? 0.985 : 1
    Behavior on scale {
        Anim {
            type: "fast"
        }
    }

    Rectangle {
        x: 5
        anchors.verticalCenter: parent.verticalCenter
        width: 4
        height: root.hovered ? Math.min(parent.height * 0.55, 36) : 0
        radius: 2
        color: Colors.primary
        opacity: root.hovered ? 1 : 0
        Behavior on height {
            Anim {
                type: "island"
            }
        }
        Behavior on opacity {
            Anim {
                type: "fast"
            }
        }
    }

    readonly property var shapes: [MaterialShape.Cookie9Sided, MaterialShape.Sunny, MaterialShape.Clover4Leaf, MaterialShape.Flower,
        MaterialShape.SoftBurst, MaterialShape.Puffy, MaterialShape.Gem, MaterialShape.Cookie6Sided]
    property int hoverShape: MaterialShape.Sunny
    onHoveredChanged: if (hovered)
                          hoverShape = shapes[Math.floor(Math.random() * shapes.length)]

    ColumnLayout {
        id: content
        x: Theme.spacing.lg
        y: Theme.spacing.lg
        width: parent.width - Theme.spacing.lg * 2
        spacing: Theme.spacing.md

        RowLayout {
            Layout.fillWidth: true
            spacing: Theme.spacing.lg

            MaterialShape {
                Layout.preferredWidth: 40
                Layout.preferredHeight: 40
                implicitSize: 40
                shape: root.hovered ? root.hoverShape : MaterialShape.Circle
                color: root.hovered ? Colors.primaryContainer : Colors.surfaceContainerHighest

                rotation: root.hovered ? 35 : 0
                scale: root.hovered ? 1.1 : 1
                Behavior on rotation {
                    Anim {
                        type: "island"
                    }
                }
                Behavior on scale {
                    Anim {
                        type: "island"
                    }
                }
                animationDuration: Theme.anim.island
                animationEasing.type: Easing.OutBack
                animationEasing.overshoot: Theme.anim.overshoot
                Behavior on color {
                    ColorAnimation {
                        duration: Theme.anim.medium
                    }
                }
                Icon {
                    anchors.centerIn: parent
                    rotation: -parent.rotation
                    name: root.icon
                    fill: 1
                    font.pixelSize: 20
                    color: root.hovered ? Colors.textOnPrimaryContainer : Colors.textOnSurfaceVariant
                    Behavior on color {
                        ColorAnimation {
                            duration: Theme.anim.medium
                        }
                    }
                }
            }
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 2
                Txt {
                    Layout.fillWidth: true
                    text: root.title
                    elide: Text.ElideRight

                    leftPadding: root.hovered ? 4 : 0
                    Behavior on leftPadding {
                        Anim {
                            type: "island"
                        }
                    }
                    font.pixelSize: Theme.font.large
                    font.weight: Font.Medium
                }
                Txt {
                    Layout.fillWidth: true
                    visible: root.subtitle !== ""
                    text: root.subtitle
                    wrapMode: Text.Wrap
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                }
            }
            Row {
                id: slot
                Layout.alignment: Qt.AlignVCenter
                spacing: Theme.spacing.sm
            }

            Icon {
                visible: root.clickable && slot.children.length === 0
                Layout.alignment: Qt.AlignVCenter
                name: "chevron_right"
                font.pixelSize: 22
                color: root.hovered ? Colors.primary : Colors.textOnSurfaceVariant
                Behavior on color {
                    ColorAnimation {
                        duration: Theme.anim.fast
                    }
                }
                opacity: root.hovered ? 1 : 0.5
                Layout.rightMargin: root.hovered ? 0 : 6
                Behavior on Layout.rightMargin {
                    Anim {
                        type: "island"
                    }
                }
                Behavior on opacity {
                    Anim {
                        type: "fast"
                    }
                }
            }
        }
        Item {
            id: below
            visible: children.length > 0
            Layout.fillWidth: true
            Layout.leftMargin: 40 + Theme.spacing.lg
            implicitHeight: childrenRect.height
        }
    }
}
