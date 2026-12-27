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
    spacing: Theme.spacing.lg

    Component.onCompleted: {
        Plugins.refresh();
        Plugins.check(false);
    }
    Connections {
        target: Plugins
        function onInstalled(id) {
            page.fresh = id;
            field.text = "";
            page.filter = "all";
        }
    }

    property string filter: "all"
    property string fresh: ""
    readonly property string query: field.text.trim()
    // A git link or a folder in the search field is something to install, not to search for
    readonly property bool isLink: /^(https?:\/\/|ssh:\/\/|git@|~\/|\/)\S/.test(query)

    readonly property var filters: [
        {
            key: "all",
            name: "All",
            icon: "apps",
            has: () => true
        },
        {
            key: "on",
            name: "On",
            icon: "toggle_on",
            has: p => p.enabled
        },
        {
            key: "off",
            name: "Off",
            icon: "toggle_off",
            has: p => p.installed && !p.enabled
        },
        {
            key: "updates",
            name: "Updates",
            icon: "upgrade",
            has: p => !!p.update
        },
        {
            key: "more",
            name: "Get more",
            icon: "add_circle",
            has: p => !p.installed
        }
    ]
    function matches(p) {
        const text = [p.name, p.what, p.category, p.author, ...(p.adds ?? [])].join(" ").toLowerCase();
        return query.toLowerCase().split(/\s+/).every(w => text.includes(w));
    }
    readonly property var shown: {
        const has = filters.find(f => f.key === filter).has;
        const name = p => p.name.toLowerCase().startsWith(query.toLowerCase()) ? 0 : 1;
        const found = Plugins.list.filter(p => has(p) && (isLink || matches(p)));
        return (query && !isLink ? found.sort((a, b) => name(a) - name(b)) : found).map(p => p.id);
    }

    // ── Search ───────────────────────────────────────────────────────────
    Rectangle {
        Layout.fillWidth: true
        implicitHeight: 56
        radius: 28
        color: Colors.surfaceContainerHigh
        border.width: field.activeFocus ? 2 : 0
        border.color: Colors.primary
        RowLayout {
            anchors {
                fill: parent
                leftMargin: 20
                rightMargin: 8
            }
            spacing: 12
            Icon {
                name: page.isLink ? "link" : "search"
                font.pixelSize: 22
                color: Colors.primary
            }
            Input {
                id: field
                Layout.fillWidth: true
                font.pixelSize: Theme.font.large
                Keys.onEscapePressed: event => {
                                          event.accepted = text !== "";
                                          text = "";
                                      }
                onAccepted: if (page.isLink)
                                Plugins.install(page.query)
                Txt {
                    anchors.verticalCenter: parent.verticalCenter
                    visible: !parent.text
                    text: "Search, or paste a git link to install"
                    font.pixelSize: Theme.font.large
                    color: Colors.textOnSurfaceVariant
                }
            }
            PluginBtn {
                icon: "refresh"
                text: Plugins.checking ? "Looking…" : "Check for updates"
                busy: Plugins.checking
                onClicked: Plugins.check(true)
            }
        }
    }

    Flow {
        Layout.fillWidth: true
        spacing: 8
        Repeater {
            model: page.filters
            PluginChip {
                required property var modelData
                readonly property int count: Plugins.list.filter(modelData.has).length
                visible: modelData.key !== "updates" || count > 0 || on
                icon: modelData.icon
                text: modelData.name + "  " + count
                on: page.filter === modelData.key
                onClicked: page.filter = modelData.key
            }
        }
    }

    // ── Install what was pasted ──────────────────────────────────────────
    Rectangle {
        id: paste
        readonly property bool busy: !!Plugins.busy[page.query]
        readonly property var note: Plugins.notes[page.query] ?? null
        visible: page.isLink
        Layout.fillWidth: true
        implicitHeight: pasteRow.implicitHeight + 36
        radius: Theme.radius.large
        color: Colors.surfaceContainerHigh
        RowLayout {
            id: pasteRow
            anchors {
                left: parent.left
                right: parent.right
                verticalCenter: parent.verticalCenter
                margins: 18
            }
            spacing: 14
            Icon {
                name: "download"
                font.pixelSize: 26
                color: Colors.primary
            }
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 3
                Txt {
                    Layout.fillWidth: true
                    elide: Text.ElideMiddle
                    text: page.query.replace(/^(https?|ssh):\/\//, "")
                    font.pixelSize: Theme.font.large
                    font.weight: Font.Bold
                }
                Txt {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    text: paste.note?.text ?? "A plugin runs with your rights, like any program. Install ones you trust."
                    font.pixelSize: Theme.font.small
                    color: paste.note?.error ? Colors.error : Colors.textOnSurfaceVariant
                }
            }
            PluginBtn {
                icon: "download"
                text: paste.busy ? "Installing…" : "Install"
                strong: true
                busy: paste.busy
                onClicked: Plugins.install(page.query)
            }
        }
    }

    // ── Updates ──────────────────────────────────────────────────────────
    Rectangle {
        visible: Plugins.updates.length > 0
        Layout.fillWidth: true
        implicitHeight: 64
        radius: 32
        color: Colors.primaryContainer
        RowLayout {
            anchors {
                fill: parent
                leftMargin: 22
                rightMargin: 13
            }
            spacing: 12
            Icon {
                name: "upgrade"
                font.pixelSize: 24
                color: Colors.textOnPrimaryContainer
            }
            Txt {
                Layout.fillWidth: true
                elide: Text.ElideRight
                text: "New version of " + Plugins.updates.map(p => p.name).join(", ")
                font.weight: Font.DemiBold
                color: Colors.textOnPrimaryContainer
            }
            PluginBtn {
                icon: "upgrade"
                text: Plugins.updates.length > 1 ? "Update all" : "Update"
                strong: true
                busy: Plugins.updates.some(p => Plugins.busy[p.id])
                onClicked: Plugins.updateAll()
            }
        }
    }

    // ── The plugins ──────────────────────────────────────────────────────
    GridLayout {
        id: grid
        visible: page.shown.length > 0
        Layout.fillWidth: true
        columns: width > 760 ? 2 : 1
        columnSpacing: 10
        rowSpacing: 10
        Repeater {
            model: ScriptModel {
                values: page.shown
            }
            PluginCard {
                required property string modelData
                required property int index
                pid: modelData
                order: index
                host: page.host
                fresh: page.fresh === modelData
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.preferredWidth: 1
            }
        }
        // keeps a lone card at half width
        Item {
            visible: grid.columns > 1 && page.shown.length % 2 === 1
            Layout.fillWidth: true
            Layout.preferredWidth: 1
        }
    }

    // ── Nothing to show ──────────────────────────────────────────────────
    Item {
        visible: page.shown.length === 0 && Plugins.loaded
        Layout.fillWidth: true
        implicitHeight: nothing.implicitHeight + 96
        ColumnLayout {
            id: nothing
            anchors.centerIn: parent
            spacing: 12
            MaterialShape {
                Layout.alignment: Qt.AlignHCenter
                implicitSize: 84
                width: 84
                height: 84
                shape: MaterialShape.Puffy
                color: Colors.surfaceContainerHigh
                Icon {
                    anchors.centerIn: parent
                    name: page.query ? "search_off" : "extension"
                    font.pixelSize: 38
                    color: Colors.textOnSurfaceVariant
                }
            }
            Txt {
                Layout.alignment: Qt.AlignHCenter
                text: page.query ? "No plugin matches “" + page.query + "”" : page.filter === "updates" ? "Everything is up to date" : "Nothing here"
                font.pixelSize: Theme.font.large
                font.weight: Font.DemiBold
            }
            Txt {
                Layout.alignment: Qt.AlignHCenter
                visible: page.query !== ""
                text: "Have its git link? Paste it above."
                color: Colors.textOnSurfaceVariant
            }
        }
    }
}
