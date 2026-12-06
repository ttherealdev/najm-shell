import QtQuick
import QtQuick.Effects
import "../../components"
import "../../services"
import "../../theme"

ListView {
    id: view

    property int itemW: 168
    property int itemH: 96
    property bool dock: false
    readonly property real swell: dock ? 0.45 : 0.12

    orientation: ListView.Horizontal
    spacing: dock ? 8 : 12
    clip: false
    model: Launcher.wallResults
    boundsBehavior: Flickable.StopAtBounds
    highlightMoveDuration: Theme.anim.medium
    highlightRangeMode: ListView.ApplyRange
    preferredHighlightBegin: width / 2 - itemW / 2
    preferredHighlightEnd: width / 2 + itemW / 2
    currentIndex: Launcher.wallIndex
    Connections {
        target: Launcher
        function onWallIndexChanged() {
            if (view.currentIndex !== Launcher.wallIndex)
                view.currentIndex = Launcher.wallIndex;
        }
    }

    function centre() {
        currentIndex = Launcher.wallIndex;
        positionViewAtIndex(currentIndex, ListView.Center);
    }
    Component.onCompleted: Qt.callLater(centre)
    onCountChanged: Qt.callLater(centre)
    onVisibleChanged: if (visible)
                          Qt.callLater(centre)

    WheelHandler {
        property real acc: 0
        onWheel: e => {
            acc += e.angleDelta.y + e.angleDelta.x;
            if (Math.abs(acc) < 120)
                return;
            Launcher.wallMove(acc < 0 ? 1 : -1);
            acc = 0;
        }
    }
    HoverHandler {
        id: strip
    }

    delegate: Item {
        id: card
        required property var modelData
        required property int index
        readonly property bool focused: ListView.isCurrentItem
        readonly property bool current: modelData.current
        width: view.itemW
        height: view.itemH
        y: view.height - height - 4

        readonly property real near: {
            if (!view.dock || !strip.hovered)
                return focused ? 1 : 0;
            const p = strip.point.position.x + view.contentX - view.originX;
            return Math.max(0, 1 - Math.abs(p - (x + width / 2)) / (view.itemW * 1.6));
        }
        scale: 1 + view.swell * near
        transformOrigin: view.dock ? Item.Bottom : Item.Center
        z: near
        Behavior on scale {
            Anim {
                type: "fast"
            }
        }

        Rectangle {
            id: frame
            anchors.fill: parent
            radius: view.dock ? 14 : 18
            color: Colors.surfaceContainerHighest
            border.width: card.focused ? 3 : 0
            border.color: Colors.primary
            Behavior on border.width {
                Anim {
                    type: "fast"
                }
            }

            Image {
                id: pic
                anchors {
                    fill: parent
                    margins: card.focused ? 3 : 0
                }
                source: card.modelData.thumb ? "file://" + card.modelData.thumb : ""
                sourceSize: Qt.size(view.itemW * 1.5, view.itemH * 1.5)
                fillMode: Image.PreserveAspectCrop
                asynchronous: true
                cache: false
                visible: false
            }
            Rectangle {
                id: picMask
                anchors.fill: pic
                radius: frame.radius - (card.focused ? 3 : 0)
                visible: false
                layer.enabled: true
            }
            MultiEffect {
                anchors.fill: pic
                source: pic
                maskEnabled: true
                maskSource: picMask
                opacity: pic.status === Image.Ready ? 1 : 0
                Behavior on opacity {
                    Anim {
                        type: "fast"
                    }
                }
            }

            Row {
                anchors {
                    left: parent.left
                    bottom: parent.bottom
                    margins: 7
                }
                spacing: 4
                Rectangle {
                    visible: card.modelData.kind === "video"
                    width: 22
                    height: 22
                    radius: 11
                    color: Qt.alpha(Colors.surface, 0.85)
                    Icon {
                        anchors.centerIn: parent
                        name: "play_arrow"
                        fill: 1
                        font.pixelSize: 15
                        color: Colors.textOnSurface
                    }
                }
                Rectangle {
                    visible: card.current
                    width: 22
                    height: 22
                    radius: 11
                    color: Colors.primary
                    Icon {
                        anchors.centerIn: parent
                        name: "check"
                        font.pixelSize: 15
                        color: Colors.textOnPrimary
                    }
                }
            }
        }

        HoverHandler {
            id: hov
            cursorShape: Qt.PointingHandCursor
        }
        Timer {
            interval: 180
            running: hov.hovered && !card.focused
            onTriggered: Launcher.wallJump(card.index)
        }
        TapHandler {
            onTapped: {
                Launcher.wallJump(card.index);
                Launcher.wallApply();
            }
        }
    }
}
