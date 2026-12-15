import QtQuick
import QtQuick.Layouts
import Quickshell
import "../../components"
import "../../services"
import "../../theme"

Txt {
    property string title
    text: title
    font.pixelSize: Theme.font.small
    font.weight: Font.Bold
    color: Colors.primary
}
