import QtQuick
import QtQuick.Layouts
import M3Shapes
import Quickshell
import ".."
import "../../../components"
import "../../../services"
import "../../../theme"

ColumnLayout {
    id: page
    property var host
    spacing: Theme.spacing.xl

    Component.onCompleted: Plugins.refresh()

    property string query: ""
    property string filter: "all"
    property string open: ""
    property bool keepData: false

    readonly property var shown: Plugins.list.filter(p => {
                                                         const q = query.trim().toLowerCase();
                                                         if (q && !(p.name + " " + (p.what ?? "") + " " + (p.category ?? "") + " " + (p.author ?? "")).toLowerCase().includes(q))
                                                             return false;
                                                         if (filter === "on")
                                                             return p.enabled;
                                                         if (filter === "installed")
                                                             return p.installed;
                                                         if (filter === "available")
                                                             return !p.installed;
                                                         if (filter === "community")
                                                             return !p.builtin;
                                                         return true;
                                                     })
    readonly property int onCount: Plugins.list.filter(p => p.enabled).length
    readonly property int availableCount: Plugins.list.filter(p => !p.installed).length

    property real spin: 0
    NumberAnimation on spin {
        from: 0
        to: 360
        duration: 30000
        loops: Animation.Infinite
        running: page.visible
    }

    // ── Header ───────────────────────────────────────────────────────────
    Rectangle {
        Layout.fillWidth: true
        implicitHeight: head.implicitHeight + 48
        radius: Theme.radius.large
        color: Colors.surfaceContainer
        ColumnLayout {
            id: head
            anchors {
                left: parent.left
                right: parent.right
                top: parent.top
                margins: 24
            }
            spacing: 18
            RowLayout {
                spacing: 20
                MaterialShape {
                    implicitSize: 76
                    width: 76
                    height: 76
                    shape: MaterialShape.Puffy
                    rotation: page.spin
                    color: Colors.primaryContainer
                    Icon {
                        anchors.centerIn: parent
                        rotation: -parent.rotation
                        name: "extension"
                        fill: 1
                        font.pixelSize: 36
                        color: Colors.textOnPrimaryContainer
                    }
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 4
                    Txt {
                        text: "Plugins"
                        font.pixelSize: 26
                        font.weight: Font.Bold
                    }
                    Txt {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        text: page.onCount + " on" + (page.availableCount ? " · " + page.availableCount + " more to install" : "")
                              + ". A plugin that's off is gone: no page, no tile, nothing running."
                        color: Colors.textOnSurfaceVariant
                    }
                }
            }
            // Search
            Rectangle {
                Layout.fillWidth: true
                implicitHeight: 46
                radius: 23
                color: Colors.surfaceContainerHigh
                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 16
                    anchors.rightMargin: 12
                    spacing: 10
                    Icon {
                        name: "search"
                        font.pixelSize: 20
                        color: Colors.primary
                    }
                    Input {
                        Layout.fillWidth: true
                        text: page.query
                        onTextChanged: page.query = text
                        Txt {
                            anchors.verticalCenter: parent.verticalCenter
                            visible: !parent.text
                            text: "Search plugins"
                            color: Colors.textOnSurfaceVariant
                        }
                    }
                }
            }
            // Filters
            Flow {
                Layout.fillWidth: true
                spacing: 8
                Repeater {
                    model: [["all", "All", "apps"], ["on", "On", "toggle_on"], ["installed", "Installed", "download_done"], ["available", "Available",
                                                                                                                                "add_circle"],
                        ["community", "Community", "groups"]]
                    PluginChip {
                        required property var modelData
                        icon: modelData[2]
                        text: modelData[1]
                        on: page.filter === modelData[0]
                        onClicked: page.filter = modelData[0]
                    }
                }
            }
        }
    }

    // ── The plugins ────────────────────────────────────────────────────
    GridLayout {
        Layout.fillWidth: true
        columns: width > 760 ? 2 : 1
        columnSpacing: 10
        rowSpacing: 10

        Repeater {
            model: page.shown
            Rectangle {
                id: card
                required property var modelData
                readonly property var p: modelData
                readonly property bool expanded: page.open === p.id
                readonly property string busy: Plugins.busy[p.id] ?? ""
                readonly property var note: Plugins.notes[p.id] ?? null
                readonly property bool ready: p.missing.length === 0
                Layout.fillWidth: true
                Layout.columnSpan: expanded ? parent.columns : 1
                Layout.alignment: Qt.AlignTop
                implicitHeight: col.implicitHeight + 36
                radius: Theme.radius.large
                color: p.enabled ? Colors.surfaceContainerHigh : Colors.surfaceContainer
                border.width: expanded ? 2 : p.enabled ? 1 : 0
                border.color: expanded ? Colors.primary : Qt.alpha(Colors.primary, 0.35)
                Behavior on implicitHeight {
                    Anim {
                        type: "island"
                    }
                }
                Behavior on color {
                    ColorAnimation {
                        duration: Theme.anim.fast
                    }
                }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: page.open = card.expanded ? "" : card.p.id
                }

                ColumnLayout {
                    id: col
                    anchors {
                        left: parent.left
                        right: parent.right
                        top: parent.top
                        margins: 18
                    }
                    spacing: 12

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 14
                        MaterialShape {
                            implicitSize: 54
                            width: 54
                            height: 54
                            shape: card.busy ? MaterialShape.SoftBurst : card.p.enabled ? MaterialShape.Cookie9Sided : MaterialShape.Circle
                            rotation: card.busy ? page.spin * 6 : card.p.enabled ? page.spin : 0
                            color: card.p.enabled ? Colors.primary : card.p.installed ? Colors.surfaceContainerHighest : Colors.secondaryContainer
                            animationDuration: Theme.anim.island
                            Icon {
                                anchors.centerIn: parent
                                rotation: -parent.rotation
                                name: card.busy ? "hourglass_top" : card.p.icon ?? "extension"
                                fill: card.p.enabled ? 1 : 0
                                font.pixelSize: 26
                                color: card.p.enabled ? Colors.textOnPrimary : card.p.installed ? Colors.textOnSurfaceVariant :
                                                                                                  Colors.textOnSecondaryContainer
                            }
                        }
                        ColumnLayout {
                            spacing: 3
                            RowLayout {
                                spacing: 8
                                Txt {
                                    text: card.p.name
                                    font.pixelSize: Theme.font.large
                                    font.weight: Font.Bold
                                }
                                PluginBadge {
                                    text: "v" + (card.p.version ?? "1.0")
                                }
                                PluginBadge {
                                    text: card.p.builtin ? "built in" : "community"
                                    strong: !card.p.builtin
                                }
                            }
                            Txt {
                                text: card.busy === "install" ? "Installing…" : card.busy === "uninstall" ? "Removing…" : !card.p.installed ?
                                                                                                                         "Not installed" : !card.ready ?
                                                                                                                         "Needs " + card.p.missing.join(
                                                                                                                             ", ") : card.p.enabled ?
                                                                                                                         "On" : "Off"
                                font.pixelSize: Theme.font.small
                                font.weight: Font.DemiBold
                                color: card.p.installed && !card.ready ? Colors.error : card.p.enabled ? Colors.primary : Colors.textOnSurfaceVariant
                            }
                        }
                        Item {
                            Layout.fillWidth: true
                        }
                        PluginBtn {
                            visible: !card.p.installed
                            icon: "download"
                            text: "Install"
                            strong: true
                            busy: card.busy === "install"
                            onClicked: Plugins.install(card.p.id)
                        }
                        Switch {
                            visible: card.p.installed
                            enabled: !card.busy
                            checked: card.p.enabled
                            onToggled: Plugins.setOn(card.p.id, !card.p.enabled)
                        }
                    }

                    Txt {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        maximumLineCount: card.expanded ? 10 : 2
                        elide: Text.ElideRight
                        text: card.p.what ?? ""
                        color: Colors.textOnSurfaceVariant
                    }

                    // What it adds
                    Flow {
                        Layout.fillWidth: true
                        spacing: 6
                        visible: (card.p.adds ?? []).length > 0
                        Repeater {
                            model: card.expanded ? card.p.adds ?? [] : (card.p.adds ?? []).slice(0, 2)
                            PluginBadge {
                                required property string modelData
                                text: modelData
                                big: true
                            }
                        }
                        PluginBadge {
                            visible: !card.expanded && (card.p.adds ?? []).length > 2
                            text: "+" + ((card.p.adds ?? []).length - 2)
                            big: true
                        }
                    }

                    Txt {
                        Layout.fillWidth: true
                        visible: !!card.note && !card.busy
                        wrapMode: Text.WordWrap
                        text: card.note?.text ?? ""
                        font.pixelSize: Theme.font.small
                        color: card.note?.error ? Colors.error : Colors.primary
                    }

                    // ── Details ──────────────────────────────────────────
                    ColumnLayout {
                        visible: card.expanded
                        Layout.fillWidth: true
                        spacing: 14

                        Rectangle {
                            Layout.fillWidth: true
                            implicitHeight: 1
                            color: Colors.outlineVariant
                            opacity: 0.5
                        }

                        PluginSection {
                            title: "Needs"
                            visible: card.p.needs.length + card.p.optional.length > 0
                        }
                        Flow {
                            Layout.fillWidth: true
                            spacing: 8
                            visible: card.p.needs.length + card.p.optional.length > 0
                            Repeater {
                                model: card.p.needs
                                PluginNeed {
                                    required property var modelData
                                    bin: modelData.bin
                                    have: modelData.have
                                }
                            }
                            Repeater {
                                model: card.p.optional
                                PluginNeed {
                                    required property var modelData
                                    bin: modelData.bin
                                    have: modelData.have
                                    why: modelData.why
                                }
                            }
                        }
                        PluginInstallBox {
                            p: card.p
                        }

                        PluginSection {
                            title: "Good to know"
                        }
                        PluginFact {
                            icon: "person"
                            text: (card.p.author ?? "Unknown") + (card.p.category ? " · " + card.p.category : "")
                        }
                        PluginFact {
                            visible: !!card.p.network
                            icon: "public"
                            text: card.p.network ?? ""
                        }
                        PluginFact {
                            icon: "folder"
                            text: card.p.dataBytes > 0 ? "Keeps " + Plugins.size(card.p.dataBytes) + " of its own data" : "Keeps no data of its own"
                        }
                        PluginFact {
                            visible: !!card.p.dir
                            icon: "folder_code"
                            text: (card.p.dir ?? "").replace(Quickshell.env("HOME"), "~")
                        }

                        // Settings of a community plugin, drawn from its plugin.json
                        PluginSection {
                            title: "Settings"
                            visible: card.p.installed && ((card.p.settings ?? []).length > 0 || !!card.p.page)
                        }
                        Repeater {
                            model: card.p.installed ? card.p.settings ?? [] : []
                            PluginSetting {
                                required property var modelData
                                s: modelData
                                pid: card.p.id
                                host: page.host
                            }
                        }

                        // Actions
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 8
                            PluginBtn {
                                visible: !!card.p.page && card.p.enabled
                                icon: "tune"
                                text: "Open its settings"
                                onClicked: page.host ? page.host.jump(card.p.page, "") : Bus.openSettings(card.p.page)
                            }
                            PluginBtn {
                                icon: "open_in_full"
                                text: "Plugin page"
                                onClicked: page.host ? page.host.jump("plugin-" + card.p.id, "") : Bus.openSettings("plugin-" + card.p.id)
                            }
                            PluginBtn {
                                visible: !!card.p.homepage
                                icon: "open_in_new"
                                text: "Homepage"
                                onClicked: Qt.openUrlExternally(card.p.homepage)
                            }
                            Item {
                                Layout.fillWidth: true
                            }
                            Row {
                                visible: card.p.installed && card.p.dataBytes > 0
                                spacing: 6
                                Switch {
                                    anchors.verticalCenter: parent.verticalCenter
                                    checked: page.keepData
                                    onToggled: page.keepData = !page.keepData
                                }
                                Txt {
                                    anchors.verticalCenter: parent.verticalCenter
                                    text: "Keep its data"
                                    font.pixelSize: Theme.font.small
                                    color: Colors.textOnSurfaceVariant
                                }
                            }
                            PluginBtn {
                                visible: card.p.installed
                                icon: "delete"
                                text: "Uninstall"
                                danger: true
                                busy: card.busy === "uninstall"
                                onClicked: Plugins.uninstall(card.p.id, page.keepData)
                            }
                        }
                    }
                }
            }
        }
    }

    Txt {
        visible: page.shown.length === 0 && Plugins.loaded
        Layout.alignment: Qt.AlignHCenter
        text: "No plugins match"
        color: Colors.textOnSurfaceVariant
    }

    // ── Add one that isn't in the list ─────────────────────────────────
    Group {
        title: "Add a plugin"
        note: "A git link, or a folder with a plugin.json (docs/plugins.md shows how to make one)"
        SettingRow {
            icon: "link"
            title: "From a link or folder"
            subtitle: Plugins.notes["link"]?.text ?? "https://github.com/someone/najm-plugin  ·  ~/code/my-plugin"
            extra: RowLayout {
                width: parent ? parent.width : 400
                spacing: 8
                Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: 42
                    radius: 21
                    color: Colors.surfaceContainerHighest
                    Input {
                        id: link
                        anchors.fill: parent
                        anchors.leftMargin: 16
                        anchors.rightMargin: 10
                        onAccepted: if (text.trim())
                                        Plugins.act("link", "install", ["install", text.trim()])
                        Txt {
                            anchors.verticalCenter: parent.verticalCenter
                            visible: !parent.text
                            text: "Paste a link"
                            color: Colors.textOnSurfaceVariant
                        }
                    }
                }
                PluginBtn {
                    icon: "download"
                    text: "Install"
                    strong: true
                    busy: (Plugins.busy["link"] ?? "") !== ""
                    enabled: link.text.trim() !== ""
                    onClicked: Plugins.act("link", "install", ["install", link.text.trim()])
                }
            }
        }
    }
}
