import QtQuick
import QtQuick.Layouts
import "../../components"
import "../../theme"

ColumnLayout {
    id: root
    property string title: ""
    property string note: ""
    default property alias rows: list.data

    Layout.fillWidth: true
    spacing: Theme.spacing.sm

    RowLayout {
        visible: root.title !== ""
        Layout.fillWidth: true
        Layout.leftMargin: Theme.spacing.lg
        Layout.rightMargin: Theme.spacing.lg
        Txt {
            text: root.title
            font.pixelSize: Theme.font.normal
            font.weight: Font.DemiBold
            color: Colors.primary
        }
        Txt {
            visible: root.note !== ""
            Layout.fillWidth: true
            Layout.leftMargin: Theme.spacing.lg
            horizontalAlignment: Text.AlignRight
            wrapMode: Text.WordWrap
            text: root.note
            font.pixelSize: Theme.font.small
            color: Colors.textOnSurfaceVariant
        }
    }

    ColumnLayout {
        id: list
        Layout.fillWidth: true
        spacing: 3

        function position(item) {
            const shown = Array.from(visibleChildren);
            return {
                first: shown[0] === item,
                last: shown[shown.length - 1] === item
            };
        }
    }
}
