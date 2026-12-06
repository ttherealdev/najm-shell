import QtQuick
import Quickshell
import Quickshell.Widgets
import Quickshell.Services.SystemTray
import "../components"
import "../theme"

Row {
    id: root
    spacing: 2
    visible: Config.bar.tray && items.length > 0

    readonly property var items: SystemTray.items.values.filter(i => i.status !== Status.Passive || Config.bar.trayPassive)
    readonly property int max: Math.max(1, Config.bar.trayMax)
    property bool expanded: false
    readonly property var shownItems: expanded || items.length <= max ? items : items.slice(0, max)

    Repeater {
        model: root.shownItems
        delegate: Rectangle {
            id: cell
            required property var modelData
            width: Theme.bar.height - 12
            height: width
            radius: width / 2
            color: ma.containsMouse ? Qt.alpha(Colors.textOnSurface, 0.10) : "transparent"
            scale: ma.pressed ? 0.88 : 1
            Behavior on color {
                ColorAnimation {
                    duration: Theme.anim.fast
                }
            }
            Behavior on scale {
                Anim {
                    type: "fast"
                }
            }

            opacity: 0
            Component.onCompleted: opacity = 1
            Behavior on opacity {
                Anim {
                    type: "island"
                }
            }

            IconImage {
                anchors.centerIn: parent
                implicitSize: 18
                source: cell.modelData.icon

                SequentialAnimation on opacity {
                    running: cell.modelData.status === Status.NeedsAttention
                    loops: Animation.Infinite
                    NumberAnimation {
                        to: 0.3
                        duration: 500
                    }
                    NumberAnimation {
                        to: 1
                        duration: 500
                    }
                }
            }
            MouseArea {
                id: ma
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
                onClicked: m => {
                    const it = cell.modelData;
                    if (m.button === Qt.MiddleButton)
                        it.secondaryActivate();
                    else if (m.button === Qt.RightButton || it.onlyMenu) {
                        if (it.hasMenu) {
                            const p = cell.mapToItem(null, 0, cell.height + 6);
                            it.display(QsWindow.window, p.x, p.y);
                        }
                    } else
                        it.activate();
                }
                onWheel: w => cell.modelData.scroll(w.angleDelta.y, false)
            }

            ToolTipLike {
                visible: ma.containsMouse && text !== ""
                text: cell.modelData.tooltipTitle || cell.modelData.title || cell.modelData.id
            }
        }
    }

    Rectangle {
        visible: root.items.length > root.max
        width: Theme.bar.height - 12
        height: width
        radius: width / 2
        color: em.containsMouse ? Qt.alpha(Colors.textOnSurface, 0.10) : "transparent"
        Behavior on color {
            ColorAnimation {
                duration: Theme.anim.fast
            }
        }
        Icon {
            anchors.centerIn: parent
            name: "chevron_left"
            font.pixelSize: 18
            rotation: root.expanded ? 180 : 0
            Behavior on rotation {
                Anim {
                    type: "island"
                }
            }
            color: Colors.textOnSurfaceVariant
        }
        Txt {
            visible: !root.expanded
            anchors {
                right: parent.right
                top: parent.top
                rightMargin: 1
            }
            text: root.items.length - root.max
            font.pixelSize: 9
            font.weight: Font.Bold
            color: Colors.primary
        }
        MouseArea {
            id: em
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: root.expanded = !root.expanded
        }
    }

    component ToolTipLike: Rectangle {
        property string text
        y: parent.height + 8
        x: (parent.width - width) / 2
        width: tl.implicitWidth + 16
        height: 24
        radius: 12
        color: Colors.surfaceContainerHighest
        z: 100
        Txt {
            id: tl
            anchors.centerIn: parent
            text: parent.text
            font.pixelSize: Theme.font.small
        }
    }
}
