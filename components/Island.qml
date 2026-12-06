import QtQuick
import "../theme"

Item {
    id: root
    default property alias content: row.data
    property alias spacing: row.spacing
    property alias rowItem: row
    property bool flushLeft: false
    property bool flushRight: false

    property bool joinLeft: false
    property bool joinRight: false

    readonly property real padLeft: flushLeft ? Theme.bar.edgePadding : Theme.bar.islandPadding + 8
    readonly property real padRight: flushRight ? Theme.bar.edgePadding : Theme.bar.islandPadding + 8

    implicitHeight: Theme.bar.height
    implicitWidth: padLeft + row.implicitWidth + padRight
    width: implicitWidth
    height: implicitHeight
    clip: true

    Behavior on width {
        Anim {
            type: "emphasized"
        }
    }

    Row {
        id: row
        x: root.padLeft
        anchors.verticalCenter: parent.verticalCenter
        spacing: 2
    }
}
