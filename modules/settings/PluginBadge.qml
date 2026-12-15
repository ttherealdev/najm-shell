import QtQuick
import QtQuick.Layouts
import Quickshell
import "../../components"
import "../../services"
import "../../theme"

Rectangle {
    id: badge
    property string text
    property bool strong: false
    property bool big: false
    implicitWidth: bt.implicitWidth + (big ? 20 : 14)
    implicitHeight: big ? 28 : 20
    radius: height / 2
    color: strong ? Colors.tertiaryContainer : Colors.surfaceContainerHighest
    Txt {
        id: bt
        anchors.centerIn: parent
        text: badge.text
        font.pixelSize: badge.big ? Theme.font.small : Theme.font.small - 1
        font.weight: Font.DemiBold
        color: badge.strong ? Colors.textOnTertiaryContainer : Colors.textOnSurfaceVariant
    }
}
