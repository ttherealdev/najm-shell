import QtQuick
import "../../components"
import "../../theme"

SettingRow {
    id: row
    property string text: ""
    property string placeholder: ""
    signal edited(string text)
    Rectangle {
        width: 220
        height: 40
        radius: 20
        color: Colors.surfaceContainerHighest
        border.width: field.activeFocus ? 2 : 0
        border.color: Colors.primary
        TextInput {
            id: field
            anchors {
                fill: parent
                leftMargin: 16
                rightMargin: 16
            }
            verticalAlignment: TextInput.AlignVCenter
            clip: true
            text: row.text
            color: Colors.textOnSurface
            font.pixelSize: Theme.font.normal
            selectByMouse: true
            onEditingFinished: if (text !== row.text)
                                   row.edited(text)
            Txt {
                anchors.verticalCenter: parent.verticalCenter
                visible: !field.text && !field.activeFocus
                text: row.placeholder
                color: Colors.textOnSurfaceVariant
            }
        }
    }
}
