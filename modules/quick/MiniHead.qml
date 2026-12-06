import QtQuick
import QtQuick.Layouts
import "../../components"
import "../settings"
import "../../theme"

RowLayout {
    id: root
    property string icon
    property string title
    property string subtitle
    property bool toggle: false
    property bool checked: false
    property bool compact: false
    signal toggled
    signal more

    Layout.fillWidth: true
    visible: !compact
    spacing: 12

    Rectangle {
        visible: !root.compact
        implicitWidth: 40
        implicitHeight: 40
        radius: 14
        color: root.checked || !root.toggle ? Colors.primaryContainer : Colors.surfaceContainerHigh
        Behavior on color {
            ColorAnimation {
                duration: Theme.anim.fast
            }
        }
        Icon {
            anchors.centerIn: parent
            name: root.icon
            fill: 1
            font.pixelSize: 22
            color: root.checked || !root.toggle ? Colors.textOnPrimaryContainer : Colors.textOnSurfaceVariant
        }
    }
    Column {
        Layout.fillWidth: true
        spacing: 1
        Txt {
            width: parent.width
            visible: !root.compact
            text: root.title
            font.weight: Font.Bold
            font.pixelSize: Theme.font.large
            elide: Text.ElideRight
        }
        Txt {
            width: parent.width
            visible: text !== ""
            text: root.compact ? root.title + "  ·  " + root.subtitle : root.subtitle
            leftPadding: root.compact ? 4 : 0
            font.pixelSize: root.compact ? Theme.font.normal : Theme.font.small
            color: Colors.textOnSurfaceVariant
            elide: Text.ElideRight
        }
    }
    Switch {
        visible: root.toggle
        checked: root.checked
        onToggled: root.toggled()
    }
    IconButton {
        visible: !root.compact
        icon: "open_in_new"
        onClicked: root.more()
    }
}
