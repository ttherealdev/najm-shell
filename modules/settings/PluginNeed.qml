import QtQuick
import QtQuick.Layouts
import Quickshell
import "../../components"
import "../../services"
import "../../theme"

Rectangle {
    id: need
    property string bin
    property bool have
    property string why: ""
    implicitWidth: needRow.implicitWidth + 22
    implicitHeight: 32
    radius: 16
    color: have ? Qt.alpha(Colors.primary, 0.12) : why ? Colors.surfaceContainerHighest : Qt.alpha(Colors.error, 0.14)
    Row {
        id: needRow
        anchors.centerIn: parent
        spacing: 6
        Icon {
            anchors.verticalCenter: parent.verticalCenter
            name: need.have ? "check_circle" : need.why ? "radio_button_unchecked" : "cancel"
            fill: 1
            font.pixelSize: 16
            color: need.have ? Colors.primary : need.why ? Colors.textOnSurfaceVariant : Colors.error
        }
        Txt {
            anchors.verticalCenter: parent.verticalCenter
            text: need.bin + (need.why ? "  ·  " + need.why : "")
            font.pixelSize: Theme.font.small
            font.weight: Font.DemiBold
        }
    }
}
