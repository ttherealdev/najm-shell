import QtQuick
import QtQuick.Layouts
import Quickshell
import "../../components"
import "../../services"
import "../../theme"

RowLayout {
    property string icon
    property string text
    Layout.fillWidth: true
    spacing: 10
    Icon {
        name: parent.icon
        font.pixelSize: 18
        color: Colors.textOnSurfaceVariant
    }
    Txt {
        Layout.fillWidth: true
        text: parent.text
        wrapMode: Text.WordWrap
        font.pixelSize: Theme.font.small
        color: Colors.textOnSurfaceVariant
    }
}
