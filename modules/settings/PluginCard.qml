import QtQuick
import QtQuick.Layouts
import M3Shapes
import Quickshell
import "../../components"
import "../../services"
import "../../theme"

// One plugin on the plugins page: what it is, its switch, and everything you can do with it
Rectangle {
    id: card
    required property string pid
    property int order: 0
    property bool fresh: false
    property var host

    // Kept while it leaves the list, so it doesn't go blank on its way out
    property var p: ({
                         id: pid,
                         name: pid
                     })
    readonly property var latest: Plugins.info(pid)
    onLatestChanged: if (latest)
                         p = latest
    Component.onCompleted: if (latest)
                               p = latest

    readonly property bool busy: !!Plugins.busy[pid]
    readonly property var note: busy ? null : Plugins.notes[pid] ?? null
    readonly property bool on: !!p.enabled
    property bool asking: false
    property bool keepData: false
    function open(page) {
        host ? host.jump(page, "") : Bus.openSettings(page);
    }

    implicitHeight: col.implicitHeight + 36
    radius: Theme.radius.large
    color: on ? Colors.surfaceContainerHigh : Colors.surfaceContainer
    border.width: fresh ? 2 : 0
    border.color: Colors.primary
    Behavior on color {
        ColorAnimation {
            duration: Theme.anim.medium
        }
    }

    // They come in one after another
    property real arrived: 0
    opacity: Math.min(1, arrived)
    transform: Translate {
        y: (1 - card.arrived) * 32
    }
    SequentialAnimation {
        running: true
        PauseAnimation {
            duration: Math.max(0, Math.min(card.order, 9)) * 45 * Theme.anim.k
        }
        NumberAnimation {
            target: card
            property: "arrived"
            to: 1
            duration: Theme.anim.spatial
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Theme.anim.expressiveSpatial
        }
    }

    HoverHandler {
        id: hover
        cursorShape: Qt.PointingHandCursor
    }
    TapHandler {
        onTapped: card.open("plugin-" + card.pid)
    }

    ColumnLayout {
        id: col
        anchors {
            fill: parent
            margins: 18
        }
        spacing: 14

        RowLayout {
            Layout.fillWidth: true
            spacing: 14
            MaterialShape {
                implicitSize: 52
                width: 52
                height: 52
                shape: card.busy ? MaterialShape.SoftBurst : card.on ? MaterialShape.Cookie9Sided : MaterialShape.Circle
                color: card.on ? Colors.primary : Colors.surfaceContainerHighest
                animationDuration: Theme.anim.island
                rotation: hover.hovered ? 40 : 0
                Behavior on rotation {
                    Anim {
                        type: "island"
                    }
                }
                Icon {
                    anchors.centerIn: parent
                    rotation: -parent.rotation
                    name: card.p.icon ?? "extension"
                    fill: card.on ? 1 : 0
                    font.pixelSize: 25
                    color: card.on ? Colors.textOnPrimary : Colors.textOnSurfaceVariant
                }
            }
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 3
                Txt {
                    Layout.fillWidth: true
                    text: card.p.name
                    elide: Text.ElideRight
                    font.pixelSize: Theme.font.large
                    font.weight: Font.Bold
                }
                Txt {
                    Layout.fillWidth: true
                    text: Plugins.state(card.p)
                    elide: Text.ElideRight
                    font.pixelSize: Theme.font.small
                    font.weight: Font.DemiBold
                    color: Plugins.trouble(card.p) ? Colors.error : card.on ? Colors.primary : Colors.textOnSurfaceVariant
                }
            }
            PluginBtn {
                visible: !card.p.installed
                icon: "download"
                text: "Install"
                strong: true
                busy: card.busy
                onClicked: Plugins.install(card.pid)
            }
            Switch {
                visible: !!card.p.installed && !card.p.broken
                enabled: !card.busy
                checked: card.on
                onToggled: Plugins.setOn(card.pid, !card.on)
            }
        }

        Txt {
            Layout.fillWidth: true
            visible: text !== ""
            wrapMode: Text.WordWrap
            maximumLineCount: 2
            elide: Text.ElideRight
            text: card.p.what ?? ""
            color: Colors.textOnSurfaceVariant
        }
        Txt {
            Layout.fillWidth: true
            visible: !!card.note
            wrapMode: Text.WordWrap
            text: card.note?.text ?? ""
            font.pixelSize: Theme.font.small
            color: card.note?.error ? Colors.error : Colors.primary
        }
        Item {
            Layout.fillHeight: true
        }

        // What it is, and what you can do
        RowLayout {
            visible: !card.asking
            Layout.fillWidth: true
            spacing: 8
            Txt {
                Layout.fillWidth: true
                elide: Text.ElideRight
                text: ["v" + (card.p.version ?? "1.0"), card.p.builtin ? "part of najm" : "by " + (card.p.author ?? "unknown"), card.p.dataBytes > 0 ? Plugins.size(card.p.dataBytes) :
                                                                                                                                                       ""].filter(s => s).join("  ·  ")
                font.pixelSize: Theme.font.small
                color: Colors.textOnSurfaceVariant
            }
            PluginBtn {
                visible: !!card.p.update
                icon: "upgrade"
                text: "Update"
                strong: true
                busy: Plugins.busy[card.pid] === "update"
                onClicked: Plugins.update(card.pid)
            }
            PluginBtn {
                visible: !!card.p.installed && !card.p.broken
                icon: "tune"
                text: "Settings"
                onClicked: card.open("plugin-" + card.pid)
            }
            PluginBtn {
                visible: !!card.p.installed && !card.p.builtin
                icon: "delete"
                text: "Uninstall"
                busy: Plugins.busy[card.pid] === "uninstall"
                onClicked: card.asking = true
            }
        }
        // Sure?
        RowLayout {
            visible: card.asking
            Layout.fillWidth: true
            spacing: 8
            Txt {
                text: "Uninstall it?"
                font.weight: Font.DemiBold
            }
            Item {
                Layout.fillWidth: true
            }
            Txt {
                visible: card.p.dataBytes > 0
                text: "Keep its data"
                font.pixelSize: Theme.font.small
                color: Colors.textOnSurfaceVariant
            }
            Switch {
                visible: card.p.dataBytes > 0
                checked: card.keepData
                onToggled: card.keepData = !card.keepData
            }
            PluginBtn {
                text: "Cancel"
                icon: "close"
                onClicked: card.asking = false
            }
            PluginBtn {
                text: "Uninstall"
                icon: "delete"
                danger: true
                onClicked: {
                    card.asking = false;
                    Plugins.uninstall(card.pid, card.keepData);
                }
            }
        }
    }
}
