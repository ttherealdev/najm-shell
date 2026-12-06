import QtQuick
import QtQuick.Layouts
import "../../components"
import "../../theme"

Rectangle {
    id: root
    property string icon
    property string title
    property string subtitle
    property bool active: false
    property bool busy: false
    property string trailing
    signal clicked

    Layout.fillWidth: true
    implicitHeight: 48
    radius: 16
    color: active ? Qt.alpha(Colors.primary, 0.16) : ma.containsMouse ? Colors.surfaceContainerHigh : "transparent"
    Behavior on color {
        ColorAnimation {
            duration: Theme.anim.fast
        }
    }

    RowLayout {
        anchors {
            fill: parent
            leftMargin: 12
            rightMargin: 12
        }
        spacing: 12
        Icon {
            name: root.icon
            fill: root.active ? 1 : 0
            font.pixelSize: 20
            color: root.active ? Colors.primary : Colors.textOnSurfaceVariant
        }
        Column {
            Layout.fillWidth: true
            Txt {
                width: parent.width
                text: root.title
                font.weight: root.active ? Font.Bold : Font.Normal
                elide: Text.ElideRight
            }
            Txt {
                width: parent.width
                visible: text !== ""
                text: root.subtitle
                font.pixelSize: Theme.font.small
                color: Colors.textOnSurfaceVariant
                elide: Text.ElideRight
            }
        }
        Txt {
            visible: text !== "" && !root.busy
            text: root.trailing
            font.pixelSize: Theme.font.small
            color: root.active ? Colors.primary : Colors.textOnSurfaceVariant
        }
        Icon {
            visible: root.busy
            name: "progress_activity"
            font.pixelSize: 18
            color: Colors.primary
            RotationAnimation on rotation {
                running: root.busy
                from: 0
                to: 360
                duration: 900
                loops: Animation.Infinite
            }
        }
    }
    MouseArea {
        id: ma
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: root.clicked()
    }
}
