import QtQuick
import QtQuick.Layouts
import ".."
import "../../../components"
import "../../../services"
import "../../../theme"

ColumnLayout {
    id: page
    property var host
    spacing: Theme.spacing.xl

    Component.onCompleted: AppTheme.wanted += 1
    Component.onDestruction: AppTheme.wanted -= 1

    readonly property var installed: AppTheme.apps.filter(a => a.installed)
    readonly property var missing: AppTheme.apps.filter(a => !a.installed)
    readonly property int onCount: installed.filter(a => AppTheme.isOn(a.key)).length

    Group {
        title: "Your apps follow the colours"
        ToggleRow {
            icon: "palette"
            title: "Theme apps"
            subtitle: Config.colors.apps ? page.onCount + " of " + page.installed.length
                                           + " apps get your colours on every wallpaper or scheme change" :
                                           "Off: apps keep whatever najm last wrote; switch an app off below to undo it"
            checked: Config.colors.apps
            onToggled: Config.colors.apps = !Config.colors.apps
        }
        SettingRow {
            enabled: Config.colors.apps
            icon: AppTheme.busy ? "hourglass_top" : "sync"
            title: "Apply now"
            subtitle: AppTheme.busy ? "Writing…" : "Write the current colours to every app that's on"
            clickable: !AppTheme.busy
            onClicked: AppTheme.applyAll()
        }
    }

    Group {
        title: "Apps"
        note: "Off takes najm's colours out of the app again"
        GridLayout {
            Layout.fillWidth: true
            columns: width > 760 ? 2 : 1
            columnSpacing: 8
            rowSpacing: 8
            Repeater {
                model: page.installed
                Rectangle {
                    id: card
                    required property var modelData
                    readonly property bool on: AppTheme.isOn(modelData.key)
                    readonly property var meta: AppTheme.info[modelData.key] ?? ({})
                    Layout.fillWidth: true
                    implicitHeight: 96
                    radius: Theme.radius.large
                    color: cardMouse.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainerHigh
                    opacity: Config.colors.apps ? 1 : 0.55
                    Behavior on color {
                        ColorAnimation {
                            duration: Theme.anim.fast
                        }
                    }
                    MouseArea {
                        id: cardMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        enabled: Config.colors.apps
                        onClicked: AppTheme.setOn(card.modelData.key, !card.on)
                    }
                    Rectangle {
                        id: badge
                        anchors {
                            left: parent.left
                            leftMargin: 16
                            verticalCenter: parent.verticalCenter
                        }
                        width: 48
                        height: 48
                        radius: card.on ? 16 : 24
                        color: card.on ? Colors.primaryContainer : Colors.surfaceContainer
                        Behavior on radius {
                            Anim {
                                type: "island"
                            }
                        }
                        Icon {
                            anchors.centerIn: parent
                            name: card.meta.icon ?? "apps"
                            fill: card.on ? 1 : 0
                            font.pixelSize: 24
                            color: card.on ? Colors.textOnPrimaryContainer : Colors.textOnSurfaceVariant
                        }
                    }
                    Column {
                        anchors {
                            left: badge.right
                            leftMargin: 14
                            right: sw.left
                            rightMargin: 12
                            verticalCenter: parent.verticalCenter
                        }
                        spacing: 4
                        Row {
                            spacing: 8
                            Txt {
                                text: card.modelData.name
                                font.pixelSize: Theme.font.normal
                                font.weight: Font.DemiBold
                            }
                            Rectangle {
                                anchors.verticalCenter: parent.verticalCenter
                                width: stLbl.implicitWidth + 14
                                height: 20
                                radius: 10
                                color: !card.on ? Colors.surfaceContainer : card.modelData.applied ? Qt.alpha(Colors.primary, 0.16) :
                                                                                                     Qt.alpha(Colors.error, 0.16)
                                Txt {
                                    id: stLbl
                                    anchors.centerIn: parent
                                    text: !card.on ? "off" : !card.modelData.applied ? "not written yet" : card.modelData.live ? "live" :
                                                                                                                                 "next start"
                                    font.pixelSize: Theme.font.small - 1
                                    font.weight: Font.DemiBold
                                    color: !card.on ? Colors.textOnSurfaceVariant : card.modelData.applied ? Colors.primary : Colors.error
                                }
                            }
                        }
                        Txt {
                            width: parent.width
                            text: card.meta.what ?? ""
                            wrapMode: Text.WordWrap
                            maximumLineCount: 2
                            elide: Text.ElideRight
                            font.pixelSize: Theme.font.small
                            color: Colors.textOnSurfaceVariant
                        }
                    }
                    Switch {
                        id: sw
                        anchors {
                            right: parent.right
                            rightMargin: 16
                            verticalCenter: parent.verticalCenter
                        }
                        enabled: Config.colors.apps
                        checked: card.on
                        onToggled: AppTheme.setOn(card.modelData.key, !card.on)
                    }
                }
            }
        }
    }

    Group {
        visible: Plugins.on("rgb")
        title: "Lights"
        SettingRow {
            icon: "lightbulb"
            title: "RGB lighting"
            subtitle: Config.rgb.enabled ? "On: your OpenRGB lights glow in the wallpaper's colours" :
                                           "Off: make your OpenRGB lights a gradient of the wallpaper"
            clickable: true
            onClicked: if (page.host)
                           page.host.openSub(page.host.pages.findIndex(p => p.key === "rgb"))
            Icon {
                name: "chevron_right"
                font.pixelSize: 22
                color: Colors.textOnSurfaceVariant
            }
        }
    }

    Group {
        visible: AppTheme.terminal.length > 0
        title: "Follow the terminal by themselves"
        note: "They use Kitty's 16 colours, so they change with it"
        SettingRow {
            icon: "terminal"
            title: AppTheme.terminal.map(t => t.name).join(" · ")
            subtitle: "Nothing to switch: keep Kitty on above and these come along"
        }
    }

    Group {
        visible: page.missing.length > 0
        title: "Not installed"
        SettingRow {
            icon: "download"
            title: page.missing.map(t => t.name).join(" · ")
            subtitle: "najm themes these as soon as you install them"
        }
    }

    Group {
        title: "Setup"
        note: "Run once in a terminal"
        SettingRow {
            icon: "build"
            title: "najm setup terminal · najm setup nvim · najm setup telegram"
            subtitle: "Put najm's configs in place. Telegram needs one Apply click, after that it follows by itself"
        }
    }
}
