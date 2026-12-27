import QtQuick
import QtQuick.Layouts
import Quickshell
import "../../components"
import "../../services"
import "../../theme"

Rectangle {
    id: btn
    property string text
    property string icon
    property bool strong: false
    property bool danger: false
    property bool busy: false
    signal clicked
    implicitWidth: btnRow.implicitWidth + 28
    implicitHeight: 38
    radius: 19
    opacity: enabled ? 1 : 0.5
    readonly property bool hot: btnMouse.containsMouse
    color: danger ? (hot ? Colors.error : Colors.errorContainer) : strong ? (hot ? Qt.lighter(Colors.primary, 1.1) : Colors.primary) : hot ? Colors.secondaryContainer :
                                                                                                                                 Colors.surfaceContainerHighest
    readonly property color ink: danger ? (hot ? Colors.surface : Colors.textOnErrorContainer) : strong ? Colors.textOnPrimary :
                                                                                                                       Colors.textOnSurface
    Behavior on color {
        ColorAnimation {
            duration: Theme.anim.fast
        }
    }
    Row {
        id: btnRow
        anchors.centerIn: parent
        spacing: 6
        Icon {
            id: btnIcon
            visible: name !== ""
            anchors.verticalCenter: parent.verticalCenter
            name: btn.busy ? "progress_activity" : btn.icon
            font.pixelSize: 18
            color: btn.ink
            RotationAnimation on rotation {
                running: btn.busy
                from: 0
                to: 360
                duration: 900
                loops: Animation.Infinite
                onStopped: btnIcon.rotation = 0
            }
        }
        Txt {
            anchors.verticalCenter: parent.verticalCenter
            text: btn.text
            font.weight: Font.DemiBold
            color: btn.ink
        }
    }
    MouseArea {
        id: btnMouse
        anchors.fill: parent
        hoverEnabled: true
        enabled: btn.enabled && !btn.busy
        cursorShape: Qt.PointingHandCursor
        onClicked: btn.clicked()
    }
}
