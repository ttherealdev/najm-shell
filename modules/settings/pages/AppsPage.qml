import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Widgets
import ".."
import "../../../components"
import "../../../services"
import "../../../theme"

ColumnLayout {
    id: page
    property var host
    spacing: Theme.spacing.xl

    Component.onCompleted: DefaultApps.wanted++
    Component.onDestruction: DefaultApps.wanted--

    readonly property var info: ({
                                     browser: {
                                         title: "Web browser",
                                         icon: "public",
                                         note: "Links, web pages · Super + B"
                                     },
                                     terminal: {
                                         title: "Terminal",
                                         icon: "terminal",
                                         note: "Super + Enter, and apps that run in one"
                                     },
                                     files: {
                                         title: "Files",
                                         icon: "folder",
                                         note: "Folders · Super + E"
                                     },
                                     editor: {
                                         title: "Text editor",
                                         icon: "edit_note",
                                         note: "Text, code, config files · Super + C"
                                     },
                                     images: {
                                         title: "Pictures",
                                         icon: "image",
                                         note: "PNG, JPEG, WebP, GIF, SVG"
                                     },
                                     video: {
                                         title: "Videos",
                                         icon: "movie",
                                         note: "MP4, MKV, WebM"
                                     },
                                     music: {
                                         title: "Music",
                                         icon: "music_note",
                                         note: "MP3, FLAC, OGG"
                                     },
                                     pdf: {
                                         title: "PDF",
                                         icon: "picture_as_pdf",
                                         note: "Documents"
                                     },
                                     mail: {
                                         title: "Mail",
                                         icon: "mail",
                                         note: "mailto: links"
                                     }
                                 })
    readonly property var groups: [
        {
            title: "Every day",
            keys: ["browser", "terminal", "files", "editor"]
        },
        {
            title: "Files you open",
            keys: ["images", "video", "music", "pdf", "mail"]
        }
    ]

    Repeater {
        model: page.groups
        delegate: Group {
            id: grp
            required property var modelData
            title: modelData.title
            note: index === 0 ? "Your choice opens everywhere: links from any app, files from the file manager" : ""
            required property int index
            Repeater {
                model: grp.modelData.keys
                delegate: SettingRow {
                    id: row
                    required property string modelData

                    readonly property var r: {
                        const x = DefaultApps.role(modelData);
                        return x && modelData === "terminal" ? Object.assign({}, x, {
                                                                                 current: Config.apps.terminal
                                                                             }) : x;
                    }
                    readonly property var cur: (r?.choices ?? []).find(c => c.id === r?.current) ?? null
                    icon: page.info[modelData].icon
                    title: page.info[modelData].title
                    subtitle: !r ? "…" : r.choices.length === 0 ? "No app for this is installed" : page.info[modelData].note

                    Rectangle {
                        visible: !!row.cur
                        implicitWidth: curRow.implicitWidth + 22
                        implicitHeight: 38
                        radius: 19
                        color: Colors.secondaryContainer
                        Row {
                            id: curRow
                            anchors.centerIn: parent
                            spacing: 8
                            IconImage {
                                anchors.verticalCenter: parent.verticalCenter
                                implicitSize: 20
                                source: Quickshell.iconPath(row.cur?.icon ?? "", "application-x-executable")
                            }
                            Txt {
                                anchors.verticalCenter: parent.verticalCenter
                                text: row.cur?.name ?? ""
                                font.weight: Font.DemiBold
                                color: Colors.textOnSecondaryContainer
                            }
                        }
                    }
                    Txt {
                        visible: !row.cur && (row.r?.choices.length ?? 0) > 0
                        text: "Not set"
                        color: Colors.textOnSurfaceVariant
                    }

                    extra: Item {
                        width: parent ? parent.width : 0
                        readonly property bool needed: (row.r?.choices.length ?? 0) > 1 || ((row.r?.choices.length ?? 0) === 1 && !row.cur)
                        visible: needed
                        implicitHeight: needed ? choices.implicitHeight : 0
                        Flow {
                            id: choices
                            width: parent.width
                            spacing: 8
                            Repeater {
                                model: row.r?.choices ?? []
                                delegate: Rectangle {
                                    id: ch
                                    required property var modelData
                                    readonly property bool on: modelData.id === row.r?.current
                                    width: chRow.implicitWidth + 24
                                    height: 40
                                    radius: on ? 14 : 20
                                    color: on ? Colors.primary : cm.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainer
                                    scale: cm.pressed ? 0.95 : 1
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
                                    Behavior on scale {
                                        Anim {
                                            type: "fast"
                                        }
                                    }
                                    Row {
                                        id: chRow
                                        anchors.centerIn: parent
                                        spacing: 8
                                        IconImage {
                                            anchors.verticalCenter: parent.verticalCenter
                                            implicitSize: 20
                                            source: Quickshell.iconPath(ch.modelData.icon, "application-x-executable")
                                        }
                                        Txt {
                                            anchors.verticalCenter: parent.verticalCenter
                                            text: ch.modelData.name
                                            font.weight: Font.DemiBold
                                            color: ch.on ? Colors.textOnPrimary : Colors.textOnSurface
                                        }
                                        Icon {
                                            visible: ch.modelData.terminal
                                            anchors.verticalCenter: parent.verticalCenter
                                            name: "terminal"
                                            font.pixelSize: 14
                                            color: ch.on ? Colors.textOnPrimary : Colors.textOnSurfaceVariant
                                        }
                                    }
                                    MouseArea {
                                        id: cm
                                        anchors.fill: parent
                                        hoverEnabled: true
                                        cursorShape: Qt.PointingHandCursor
                                        onClicked: DefaultApps.set(row.modelData, ch.modelData.id)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
