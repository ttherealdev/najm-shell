import QtQuick
import QtQuick.Layouts
import Quickshell
import "../../components"
import "../../services"
import "../../theme"

Rectangle {
    id: chip
    property string text
    property string icon
    property bool on: false
    signal clicked
    width: chipRow.implicitWidth + 24
    height: 36
    radius: on ? 12 : 18
    color: on ? Colors.primary : chipMouse.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainerHigh
    Behavior on radius {
        Anim {
            type: "island"
        }
    }
    Row {
        id: chipRow
        anchors.centerIn: parent
        spacing: 6
        Icon {
            anchors.verticalCenter: parent.verticalCenter
            name: chip.icon
            fill: chip.on ? 1 : 0
            font.pixelSize: 16
            color: chip.on ? Colors.textOnPrimary : Colors.textOnSurfaceVariant
        }
        Txt {
            anchors.verticalCenter: parent.verticalCenter
            text: chip.text
            font.weight: Font.DemiBold
            color: chip.on ? Colors.textOnPrimary : Colors.textOnSurface
        }
    }
    MouseArea {
        id: chipMouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: chip.clicked()
    }
}
