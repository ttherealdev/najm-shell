import QtQuick
import QtQuick.Layouts
import Quickshell
import ".."
import "../../../components"
import "../../../theme"

ColumnLayout {
    property var host
    spacing: Theme.spacing.xl

    Group {
        title: "Your settings"
        SettingRow {
            icon: "description"
            title: "Config file"
            subtitle: "Everything here is saved there; edits to the file apply live too"
            clickable: true
            onClicked: Quickshell.execDetached(["xdg-open", Config.path])
            IconButton {
                icon: "content_copy"
                size: 36
                iconSize: 18
                onClicked: Quickshell.execDetached(["wl-copy", Config.path])
            }
            IconButton {
                icon: "open_in_new"
                size: 36
                iconSize: 18
                kind: "tonal"
                onClicked: Quickshell.execDetached(["xdg-open", Config.path])
            }
            extra: Txt {
                width: parent ? parent.width : 300
                text: Config.path
                font.family: "monospace"
                font.pixelSize: Theme.font.small
                color: Colors.textOnSurfaceVariant
                elide: Text.ElideMiddle
            }
        }
        SettingRow {
            id: reset
            property bool armed: false
            icon: "restart_alt"
            title: "Reset to defaults"
            subtitle: armed ? "Click again to reset everything" : "Every setting back to how it shipped"
            clickable: true
            onClicked: {
                if (armed) {
                    Config.reset();
                    armed = false;
                } else {
                    armed = true;
                    disarm.restart();
                }
            }
            Timer {
                id: disarm
                interval: 3000
                onTriggered: reset.armed = false
            }
            Rectangle {
                width: resetTxt.implicitWidth + 24
                height: 32
                radius: reset.armed ? 10 : 16
                color: reset.armed ? Colors.error : Colors.errorContainer
                Behavior on radius {
                    Anim {
                        type: "island"
                    }
                }
                Behavior on color {
                    ColorAnimation {
                        duration: Theme.anim.fast
                    }
                }
                Txt {
                    id: resetTxt
                    anchors.centerIn: parent
                    text: reset.armed ? "Sure?" : "Reset"
                    font.weight: Font.DemiBold
                    color: reset.armed ? Colors.surface : Colors.textOnErrorContainer
                }
            }
        }
    }
    Group {
        title: "How it draws"
        SettingRow {
            icon: "water_drop"
            title: "Liquid surface"
            subtitle: "Frame, bar and player are one shader pass: signed distance fields with a smooth union, so they melt together"
        }
        SettingRow {
            icon: "palette"
            title: "Colours"
            subtitle: "Our own engine (bar scheme, Rust): Material 3 schemes from the wallpaper; the player takes its colours from the album cover"
        }
    }
}
