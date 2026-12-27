import QtQuick
import QtQuick.Layouts
import M3Shapes
import Quickshell
import ".."
import "../../../components"
import "../../../services"
import "../../../theme"
import "../Pages.js" as Pages

ColumnLayout {
    id: page
    property var host
    spacing: Theme.spacing.xl

    readonly property string pid: host?.current?.pluginId ?? ""
    readonly property var p: Plugins.info(pid) ?? ({
                                                       id: pid,
                                                       name: "",
                                                       needs: [],
                                                       optional: [],
                                                       missing: []
                                                   })
    readonly property string busy: Plugins.busy[pid] ?? ""
    readonly property var note: Plugins.notes[pid] ?? null
    readonly property bool ready: (p.missing ?? []).length === 0
    onPidChanged: sure = false
    // A built-in plugin's own settings page, shown here
    readonly property string own: p.builtin && p.page ? (Pages.all().find(x => x.key === p.page)?.source ?? "") : ""
    readonly property string cleans: !p.builtin ? "its folder, the data it saved and its settings" : {
                                                                                                         emoji: "the GIF cache and your recent emoji",
                                                                                                         tablet: "stops Sunshine, removes the virtual screen and najm's lines in sunshine.conf",
                                                                                                         rgb: "turns your lights off",
                                                                                                         night: "nothing: it keeps no data"
                                                                                                     }[p.id] ?? "what it saved"
    property bool keepData: false
    property bool sure: false

    property real spin: 0
    NumberAnimation on spin {
        from: 0
        to: 360
        duration: 24000
        loops: Animation.Infinite
        running: page.visible
    }

    // ── Hero ───────────────────────────────────────────────────────────
    Rectangle {
        Layout.fillWidth: true
        implicitHeight: hero.implicitHeight + 56
        radius: Theme.radius.large
        clip: true
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop {
                position: 0
                color: page.p.enabled ? Qt.alpha(Colors.primaryContainer, 0.28) : Colors.surfaceContainer
                Behavior on color {
                    ColorAnimation {
                        duration: Theme.anim.medium
                    }
                }
            }
            GradientStop {
                position: 1
                color: Colors.surfaceContainer
            }
        }

        RowLayout {
            id: hero
            anchors {
                left: parent.left
                right: parent.right
                top: parent.top
                margins: 28
            }
            spacing: 24

            MaterialShape {
                Layout.alignment: Qt.AlignTop
                implicitSize: 104
                width: 104
                height: 104
                shape: page.busy ? MaterialShape.SoftBurst : page.p.enabled ? MaterialShape.Cookie9Sided : MaterialShape.Puffy
                rotation: page.busy ? page.spin * 6 : page.p.enabled ? page.spin : 0
                color: page.p.enabled ? Colors.primary : Colors.surfaceContainerHighest
                animationDuration: Theme.anim.island
                Icon {
                    anchors.centerIn: parent
                    rotation: -parent.rotation
                    name: page.busy ? "hourglass_top" : page.p.icon ?? "extension"
                    fill: page.p.enabled ? 1 : 0
                    font.pixelSize: 50
                    color: page.p.enabled ? Colors.textOnPrimary : Colors.textOnSurfaceVariant
                }
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 8
                Txt {
                    text: page.p.name
                    font.pixelSize: 30
                    font.weight: Font.Bold
                }
                Flow {
                    Layout.fillWidth: true
                    spacing: 6
                    PluginBadge {
                        text: "v" + (page.p.version ?? "1.0")
                    }
                    PluginBadge {
                        text: page.p.builtin ? "part of najm" : "community"
                        strong: !page.p.builtin
                    }
                    PluginBadge {
                        visible: !!page.p.category
                        text: page.p.category ?? ""
                    }
                    PluginBadge {
                        text: "by " + (page.p.author ?? "unknown")
                    }
                }
                Txt {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    text: page.p.what ?? ""
                    color: Colors.textOnSurfaceVariant
                }
                RowLayout {
                    Layout.topMargin: 6
                    spacing: 10
                    PluginBtn {
                        visible: !page.p.installed
                        icon: "download"
                        text: "Install"
                        strong: true
                        busy: page.busy === "install"
                        onClicked: Plugins.install(page.pid)
                    }
                    Switch {
                        visible: !!page.p.installed && !page.p.broken
                        enabled: !page.busy
                        checked: !!page.p.enabled
                        onToggled: Plugins.setOn(page.pid, !page.p.enabled)
                    }
                    PluginBtn {
                        visible: !!page.p.update
                        icon: "upgrade"
                        text: "Update"
                        strong: true
                        busy: page.busy === "update"
                        onClicked: Plugins.update(page.pid)
                    }
                    Txt {
                        Layout.fillWidth: true
                        elide: Text.ElideRight
                        text: Plugins.state(page.p)
                        font.weight: Font.DemiBold
                        color: Plugins.trouble(page.p) ? Colors.error : page.p.enabled ? Colors.primary : Colors.textOnSurfaceVariant
                    }
                }
                Txt {
                    Layout.fillWidth: true
                    visible: !!page.note && !page.busy
                    wrapMode: Text.WordWrap
                    text: page.note?.text ?? ""
                    font.pixelSize: Theme.font.small
                    color: page.note?.error ? Colors.error : Colors.primary
                }
            }
        }
    }

    // ── What it adds ──────────────────────────────────────────────────
    Group {
        visible: (page.p.adds ?? []).length > 0
        title: "What it adds"
        Repeater {
            model: page.p.adds ?? []
            SettingRow {
                required property string modelData
                icon: /tile/i.test(modelData) ? "grid_view" : /launcher|>|:/.test(modelData) ? "search" : /Super/.test(modelData) ? "keyboard" :
                                                                                                                                        /Settings/.test(
                                                                                                                                            modelData) ?
                                                                                                                                        "tune" : "add_circle"
                title: modelData
            }
        }
    }

    // ── What it needs ─────────────────────────────────────────────────
    Group {
        visible: (page.p.needs ?? []).length + (page.p.optional ?? []).length > 0
        title: "Needs"
        note: page.ready ? "All here" : "Missing: " + (page.p.missing ?? []).join(", ")
        Repeater {
            model: page.p.needs ?? []
            SettingRow {
                required property var modelData
                icon: modelData.have ? "check_circle" : "cancel"
                title: modelData.bin
                subtitle: modelData.have ? "Installed" : "Not installed: it can't work without it"
            }
        }
        Repeater {
            model: page.p.optional ?? []
            SettingRow {
                required property var modelData
                icon: modelData.have ? "check_circle" : "radio_button_unchecked"
                title: modelData.bin
                subtitle: (modelData.have ? "Installed · " : "Optional · ") + (modelData.why ?? "")
            }
        }
        PluginInstallBox {
            p: page.p
        }
    }

    // ── Settings ───────────────────────────────────────────────────────
    Rectangle {
        visible: page.p.installed && !page.p.enabled && (page.own !== "" || (page.p.settings ?? []).length > 0)
        Layout.fillWidth: true
        implicitHeight: 64
        radius: Theme.radius.large
        color: Colors.surfaceContainer
        Txt {
            anchors.centerIn: parent
            text: "Turn it on to change its settings"
            color: Colors.textOnSurfaceVariant
        }
    }
    Group {
        visible: page.p.enabled && !page.p.builtin && (page.p.settings ?? []).length > 0
        title: "Settings"
        Repeater {
            model: page.p.enabled && !page.p.builtin ? page.p.settings ?? [] : []
            PluginSetting {
                required property var modelData
                s: modelData
                pid: page.pid
                host: page.host
            }
        }
    }
    Loader {
        Layout.fillWidth: true
        active: page.p.enabled && page.own !== ""
        visible: active
        source: active ? Qt.resolvedUrl("../" + page.own) : ""
        onLoaded: item.host = page.host
    }

    // ── About ─────────────────────────────────────────────────────────
    Group {
        title: "About"
        SettingRow {
            icon: "person"
            title: page.p.author ?? "Unknown"
            subtitle: (page.p.builtin ? "Comes with najm" : "Community plugin") + (page.p.category ? " · " + page.p.category : "")
        }
        SettingRow {
            visible: !!page.p.network
            icon: "public"
            title: "Uses the internet"
            subtitle: page.p.network ?? ""
        }
        SettingRow {
            icon: "folder"
            title: page.p.dataBytes > 0 ? Plugins.size(page.p.dataBytes) + " of its own data" : "No data of its own"
            subtitle: page.p.dir ? (page.p.dir ?? "").replace(Quickshell.env("HOME"), "~") : page.p.builtin ? "Part of najm's code" : ""
            clickable: !!page.p.dir
            onClicked: Qt.openUrlExternally("file://" + page.p.dir)
        }
        SettingRow {
            visible: !!page.p.from
            icon: "cloud_download"
            title: "Updates from"
            subtitle: page.p.from ?? ""
        }
        SettingRow {
            visible: !!page.p.homepage
            icon: "open_in_new"
            title: "Homepage"
            subtitle: page.p.homepage ?? ""
            clickable: true
            onClicked: Qt.openUrlExternally(page.p.homepage)
        }
        SettingRow {
            icon: "terminal"
            title: "From a terminal"
            subtitle: "najm plugin " + (!page.p.installed ? "install " : page.p.enabled ? "disable " : "enable ") + page.pid
        }
    }

    // ── Remove ─────────────────────────────────────────────────────────
    Group {
        visible: !!page.p.installed
        title: page.p.builtin ? "Clean up" : "Remove"
        ToggleRow {
            visible: !page.p.builtin && page.p.dataBytes > 0
            icon: "inventory_2"
            title: "Keep its data"
            subtitle: "So it's all there if you install it again"
            checked: page.keepData
            onToggled: page.keepData = !page.keepData
        }
        SettingRow {
            icon: page.p.builtin ? "mop" : "delete"
            title: page.p.builtin ? "Turn it off and clean up" : "Uninstall " + page.p.name
            subtitle: page.p.builtin ? "Cleans up " + page.cleans + ". Turn it on again any time" : page.keepData ? "Removes its folder and keeps what it saved" : "Removes "
                                                                                                                 + page.cleans
            PluginBtn {
                visible: page.sure
                icon: "close"
                text: "Cancel"
                onClicked: page.sure = false
            }
            PluginBtn {
                icon: page.p.builtin ? "mop" : "delete"
                text: page.sure ? "Yes, do it" : page.p.builtin ? "Clean up" : "Uninstall"
                danger: true
                busy: page.busy === "uninstall"
                onClicked: {
                    if (page.sure)
                        Plugins.uninstall(page.pid, page.keepData);
                    page.sure = !page.sure;
                }
            }
        }
    }
}
