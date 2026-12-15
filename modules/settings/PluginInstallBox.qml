import QtQuick
import QtQuick.Layouts
import Quickshell
import "../../components"
import "../../services"
import "../../theme"

Rectangle {
    id: box
    property var p
    readonly property string cmd: p?.install ?? ""
    readonly property bool nix: cmd.includes("environment.") || cmd.startsWith("services.")
    visible: cmd !== "" && ((p?.missing ?? []).length > 0 || (p?.optional ?? []).some(o => !o.have))
    Layout.fillWidth: true
    implicitHeight: boxCol.implicitHeight + 24
    radius: 16
    color: Colors.surface
    ColumnLayout {
        id: boxCol
        anchors {
            left: parent.left
            right: parent.right
            top: parent.top
            margins: 12
        }
        spacing: 10
        Txt {
            Layout.fillWidth: true
            text: box.cmd
            wrapMode: Text.WrapAnywhere
            font.family: "JetBrainsMono Nerd Font"
            font.pixelSize: Theme.font.small
        }
        Row {
            spacing: 8
            PluginBtn {
                icon: "content_copy"
                text: "Copy"
                onClicked: Quickshell.execDetached(["wl-copy", "--", box.cmd])
            }
            PluginBtn {
                visible: !box.nix
                icon: "terminal"
                text: "Run in a terminal"
                onClicked: Plugins.runInTerminal(box.cmd)
            }
            Txt {
                anchors.verticalCenter: parent.verticalCenter
                visible: box.nix
                text: "Add it to your NixOS config and rebuild"
                font.pixelSize: Theme.font.small
                color: Colors.textOnSurfaceVariant
            }
        }
    }
}
