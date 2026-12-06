import QtQuick
import QtQuick.Layouts
import "../../components"
import "../../services"
import "../../theme"

Item {
    id: root
    signal openSettings(string page)
    signal done
    property bool compact: false
    readonly property string status: head.subtitle
    readonly property bool hasToggle: Wifi.available
    readonly property bool on: Wifi.enabled
    function flip() {
        Wifi.toggle();
    }
    implicitWidth: 360
    implicitHeight: col.implicitHeight + 32

    Component.onCompleted: if (Wifi.enabled)
                               Wifi.scanning = true
    Component.onDestruction: Wifi.scanning = false

    ColumnLayout {
        id: col
        anchors {
            left: parent.left
            right: parent.right
            top: parent.top
            margins: 16
        }
        spacing: 6

        MiniHead {
            id: head
            compact: root.compact
            icon: Wifi.icon
            title: "Wi-Fi"
            subtitle: !Wifi.available ? "No Wi-Fi card" : !Wifi.enabled ? "Off" : Wifi.connected ? Wifi.ssid : "Not connected"
            toggle: Wifi.available
            checked: Wifi.enabled
            onToggled: Wifi.toggle()
            onMore: root.openSettings("connections")
        }

        PickRow {
            visible: Ethernet.available
            Layout.topMargin: 6
            icon: Ethernet.icon
            title: "Ethernet"
            subtitle: Ethernet.connected ? (Ethernet.ip || Ethernet.iface) + (Ethernet.speed > 0 ? "  ·  " + Ethernet.speed + " Mb/s" : "") :
                                           Ethernet.hasLink ? "Cable in, not connected" : "No cable"
            active: Ethernet.connected
            busy: Ethernet.busy
            trailing: Ethernet.connected ? "Connected" : ""
            onClicked: Ethernet.toggle()
        }

        Item {
            visible: !root.compact
            implicitHeight: 4
        }

        Txt {
            visible: Wifi.enabled && Wifi.available
            text: "NETWORKS"
            font.pixelSize: Theme.font.small
            font.weight: Font.Bold
            font.letterSpacing: 1
            color: Colors.textOnSurfaceVariant
            Layout.leftMargin: 4
        }

        Repeater {
            model: Wifi.enabled ? Wifi.networks.slice(0, 6) : []
            delegate: PickRow {
                required property var modelData
                icon: Wifi.strengthIcon(modelData)
                title: modelData.name
                subtitle: modelData.connected ? "Connected" : modelData.known ? "Saved" : Wifi.secured(modelData) ? "Secured" : "Open"
                active: modelData.connected
                busy: Wifi.pending === modelData.name
                trailing: Wifi.secured(modelData) && !modelData.connected ? "🔒" : ""
                onClicked: {
                    if (modelData.connected)
                        Wifi.disconnect();
                    else if (Wifi.needsPassword(modelData))
                        root.openSettings("connections");
                    else
                        Wifi.connect(modelData);
                }
            }
        }

        Txt {
            visible: Wifi.enabled && Wifi.networks.length === 0
            text: Wifi.available ? "Looking for networks…" : "No Wi-Fi card"
            color: Colors.textOnSurfaceVariant
            Layout.leftMargin: 4
        }
    }
}
