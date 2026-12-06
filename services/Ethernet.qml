pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Networking

Singleton {
    id: root

    readonly property var device: Networking.devices.values.find(d => d.type === DeviceType.Wired) ?? null
    readonly property bool available: device !== null
    readonly property bool connected: device?.connected ?? false
    readonly property bool hasLink: device?.hasLink ?? false
    readonly property int speed: device?.linkSpeed ?? 0
    readonly property string iface: device?.name ?? ""
    readonly property string mac: device?.address ?? ""
    readonly property bool busy: device?.network?.stateChanging ?? false
    readonly property string icon: connected ? "lan" : "settings_ethernet"

    property string profile: ""
    property string ip: ""
    property string gateway: ""
    property string dns: ""

    function connect() {
        device?.network?.connect();
    }
    function disconnect() {
        device?.disconnect();
    }
    function toggle() {
        connected ? disconnect() : connect();
    }

    onConnectedChanged: refresh()
    onIfaceChanged: refresh()
    function refresh() {
        if (!iface || !connected) {
            profile = ip = gateway = dns = "";
            return;
        }
        details.running = true;
    }

    Process {
        id: details
        command: ["nmcli", "-g", "GENERAL.CONNECTION,IP4.ADDRESS,IP4.GATEWAY,IP4.DNS", "device", "show", root.iface]
        stdout: StdioCollector {
            onStreamFinished: {
                const l = text.trim().split("\n");
                root.profile = l[0] ?? "";
                root.ip = (l[1] ?? "").split(" | ")[0];
                root.gateway = l[2] ?? "";
                root.dns = (l[3] ?? "").split(" | ").join(", ");
            }
        }
    }
}
