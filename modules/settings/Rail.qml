import QtQuick
import M3Shapes
import "../../components"
import "../../theme"

Item {
    id: root
    property var pages: []
    property int current: 0
    property bool searchOpen: false

    property var subPages: []
    property int currentPage: -1
    signal selected(int index)
    signal subSelected(int page)
    signal searchRequested
    readonly property alias pill: brand

    readonly property var entries: {
        const out = [];
        let last = null;
        pages.forEach((p, i) => {
            if (p.group !== last) {
                out.push({
                             label: p.group
                         });
                last = p.group;
            }
            const same = pages.filter(q => q.group === p.group);
            out.push({
                         page: i,
                         first: same[0] === p,
                         last: same[same.length - 1] === p
                     });
        });
        return out;
    }

    function revealCurrent() {
        const i = entries.findIndex(e => e.page === current);
        const item = rows.itemAt(i);
        if (!item)
            return;
        if (item.y < nav.contentY + 6)
            nav.scrollTo(item.y - 6);
        else if (item.y + item.height > nav.contentY + nav.height - 6)
            nav.scrollTo(item.y + item.height - nav.height + 6);
    }
    onCurrentChanged: Qt.callLater(revealCurrent)

    Rectangle {
        id: brand
        width: parent.width
        height: 56
        radius: height / 2
        color: pillMouse.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainerHigh
        opacity: root.searchOpen ? 0 : 1
        scale: pillMouse.pressed ? 0.96 : 1
        Behavior on color {
            ColorAnimation {
                duration: Theme.anim.fast
            }
        }
        Behavior on opacity {
            NumberAnimation {
                duration: root.searchOpen ? 60 : 260
            }
        }
        Behavior on scale {
            Anim {
                type: "fast"
            }
        }

        MaterialShape {
            id: star
            x: 6
            anchors.verticalCenter: parent.verticalCenter
            width: 44
            height: 44
            implicitSize: 44
            shape: pillMouse.containsMouse ? MaterialShape.Cookie9Sided : MaterialShape.SoftBurst
            color: Colors.primary
            animationDuration: Theme.anim.island
            animationEasing.type: Easing.OutBack
            NumberAnimation on rotation {
                from: 0
                to: 360
                duration: 24000
                loops: Animation.Infinite
                running: root.visible
            }
            Icon {
                anchors.centerIn: parent
                rotation: -parent.rotation
                name: pillMouse.containsMouse ? "search" : "tune"
                fill: 1
                color: Colors.textOnPrimary
                font.pixelSize: 22
            }
        }
        Column {
            anchors {
                left: star.right
                leftMargin: 12
                verticalCenter: parent.verticalCenter
            }
            Txt {
                text: "Your shell"
                font.pixelSize: 17
                font.weight: Font.Bold
            }
            Txt {
                text: "Search settings"
                font.pixelSize: Theme.font.small
                color: Colors.textOnSurfaceVariant
            }
        }
        Rectangle {
            anchors {
                right: parent.right
                rightMargin: 14
                verticalCenter: parent.verticalCenter
            }
            width: 26
            height: 26
            radius: 8
            color: Colors.surfaceContainer
            Txt {
                anchors.centerIn: parent
                text: "/"
                font.weight: Font.Bold
                color: Colors.textOnSurfaceVariant
            }
        }
        MouseArea {
            id: pillMouse
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: root.searchRequested()
        }
    }

    SmoothFlickable {
        id: nav
        anchors {
            top: brand.bottom
            topMargin: Theme.spacing.md
            bottom: parent.bottom
            left: parent.left
            right: parent.right
        }
        contentHeight: navigation.implicitHeight + Theme.spacing.sm

        Column {
            id: navigation
            width: nav.width - (nav.limit > 0 ? 12 : 0)
            spacing: Theme.settings.rowGap

            Repeater {
                id: rows
                model: root.entries
                Item {
                    id: entry
                    required property var modelData
                    readonly property bool isLabel: modelData.label !== undefined
                    readonly property bool isSub: modelData.sub !== undefined
                    readonly property int pageIndex: modelData.page ?? -1
                    readonly property bool active: pageIndex === root.current
                    readonly property var page: isLabel ? null : root.pages[pageIndex]
                    property real squish: mouse.pressed ? 0.45 : 1
                    Behavior on squish {
                        Anim {
                            type: "fast"
                        }
                    }

                    width: parent.width
                    height: isLabel ? Theme.settings.railLabelHeight : isSub ? 46 + (modelData.lastSub ? 6 : 0) :
                                                                               Theme.settings.railRowHeight

                    Rectangle {
                        id: tray
                        visible: entry.isSub
                        readonly property bool on: entry.modelData.sub === root.currentPage
                        anchors.fill: parent
                        anchors.topMargin: -Theme.settings.rowGap
                        color: Colors.surfaceContainer
                        bottomLeftRadius: entry.modelData.lastSub ? Theme.radius.large - Theme.spacing.xs : 0
                        bottomRightRadius: bottomLeftRadius
                        Rectangle {
                            anchors {
                                fill: parent
                                leftMargin: 10
                                rightMargin: 10
                                topMargin: Theme.settings.rowGap + 2
                                bottomMargin: entry.modelData.lastSub ? 8 : 2
                            }
                            radius: height / 2
                            color: tray.on ? Colors.primary : subMouse.containsMouse ? Colors.surfaceContainerHighest : "transparent"
                            Behavior on color {
                                ColorAnimation {
                                    duration: Theme.anim.fast
                                }
                            }
                            Row {
                                anchors {
                                    left: parent.left
                                    leftMargin: 10
                                    verticalCenter: parent.verticalCenter
                                }
                                spacing: 12
                                MaterialShape {
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: 28
                                    height: 28
                                    implicitSize: 28
                                    shape: tray.on ? MaterialShape.Cookie6Sided : MaterialShape.Circle
                                    color: tray.on ? Colors.textOnPrimary : Colors.surfaceContainerHigh
                                    animationDuration: Theme.anim.island
                                    animationEasing.type: Easing.OutBack
                                    Icon {
                                        anchors.centerIn: parent
                                        name: entry.modelData.icon ?? ""
                                        fill: tray.on ? 1 : 0
                                        font.pixelSize: 16
                                        color: tray.on ? Colors.primary : Colors.textOnSurfaceVariant
                                    }
                                }
                                Txt {
                                    text: entry.modelData.title ?? ""
                                    anchors.verticalCenter: parent.verticalCenter
                                    font.weight: tray.on ? Font.Bold : Font.Medium
                                    color: tray.on ? Colors.textOnPrimary : Colors.textOnSurface
                                }
                            }
                            MouseArea {
                                id: subMouse
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: root.subSelected(entry.modelData.sub)
                            }
                        }
                    }
                    Txt {
                        visible: entry.isLabel
                        anchors {
                            bottom: parent.bottom
                            bottomMargin: Theme.spacing.xs
                        }
                        x: Theme.spacing.sm
                        text: entry.modelData.label ?? ""
                        font.pixelSize: Theme.font.small
                        color: Colors.textOnSurfaceVariant
                    }

                    Rectangle {
                        visible: !entry.isLabel && !entry.isSub
                        readonly property real round: height / 2
                        readonly property real openTop: entry.active ? round : entry.modelData.first ? Theme.radius.large - Theme.spacing.xs :
                                                                                                       Theme.settings.railRowRadius
                        readonly property real openBottom: entry.active ? round : entry.modelData.last ? Theme.radius.large
                                                                                                         - Theme.spacing.xs :
                                                                                                         Theme.settings.railRowRadius
                        anchors.fill: parent
                        color: entry.active ? Colors.secondaryContainer : Colors.surfaceContainer
                        topLeftRadius: openTop * entry.squish
                        topRightRadius: topLeftRadius
                        bottomLeftRadius: openBottom * entry.squish
                        bottomRightRadius: bottomLeftRadius
                        Behavior on color {
                            ColorAnimation {
                                duration: Theme.anim.fast
                            }
                        }
                        Behavior on topLeftRadius {
                            Anim {
                                type: "standard"
                            }
                        }
                        Behavior on bottomLeftRadius {
                            Anim {
                                type: "standard"
                            }
                        }

                        Rectangle {
                            anchors.fill: parent
                            topLeftRadius: parent.topLeftRadius
                            topRightRadius: parent.topRightRadius
                            bottomLeftRadius: parent.bottomLeftRadius
                            bottomRightRadius: parent.bottomRightRadius
                            color: Colors.textOnSurface
                            opacity: mouse.containsMouse && !entry.active ? 0.06 : 0
                            Behavior on opacity {
                                Anim {
                                    type: "fast"
                                }
                            }
                        }
                        MaterialShape {
                            id: shape

                            x: Theme.spacing.sm + (mouse.containsMouse && !entry.active ? 4 : 0)
                            scale: mouse.containsMouse && !entry.active ? 1.08 : 1
                            Behavior on x {
                                Anim {
                                    type: "island"
                                }
                            }
                            Behavior on scale {
                                Anim {
                                    type: "island"
                                }
                            }
                            anchors.verticalCenter: parent.verticalCenter
                            width: Theme.settings.railShapeSize
                            height: width
                            implicitSize: width
                            shape: entry.active ? entry.page?.shape ?? MaterialShape.Circle : MaterialShape.Circle
                            color: entry.active ? Colors.primaryContainer : Colors.surfaceContainerHigh
                            animationDuration: Theme.anim.island
                            animationEasing.type: Easing.OutBack
                            animationEasing.overshoot: Theme.anim.overshoot
                        }
                        Icon {
                            anchors.centerIn: shape
                            name: entry.page?.icon ?? ""
                            fill: entry.active ? 1 : 0
                            font.pixelSize: 22
                            color: entry.active ? Colors.textOnPrimaryContainer : Colors.primary
                        }
                        Column {
                            x: shape.x + shape.width + Theme.spacing.md
                            anchors.verticalCenter: parent.verticalCenter
                            width: parent.width - x - Theme.spacing.sm
                            Txt {
                                width: parent.width
                                text: entry.page?.title ?? ""
                                elide: Text.ElideRight
                                font.pixelSize: Theme.font.large - 1
                                font.weight: entry.active ? Font.DemiBold : Font.Medium
                                color: entry.active ? Colors.textOnSecondaryContainer : Colors.textOnSurface
                            }
                            Txt {
                                width: parent.width
                                text: entry.page?.subtitle ?? ""
                                elide: Text.ElideRight
                                font.pixelSize: Theme.font.small
                                color: entry.active ? Colors.textOnSecondaryContainer : Colors.textOnSurfaceVariant
                            }
                        }
                        MouseArea {
                            id: mouse
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.selected(entry.pageIndex)
                        }
                    }
                }
            }
        }
    }
}
