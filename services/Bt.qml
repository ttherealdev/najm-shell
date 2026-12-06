pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Bluetooth

Singleton {
    id: root
    readonly property var adapter: Bluetooth.defaultAdapter
    readonly property bool available: adapter !== null
    readonly property bool enabled: adapter?.enabled ?? false
    readonly property bool scanning: adapter?.discovering ?? false
    readonly property var all: Bluetooth.devices.values
    readonly property var paired: all.filter(d => d.bonded || d.paired)
    readonly property var nearby: all.filter(d => !d.bonded && !d.paired && d.name)
    readonly property var connectedDevices: all.filter(d => d.connected)
    readonly property bool connected: connectedDevices.length > 0
    readonly property string deviceName: connectedDevices[0]?.name ?? ""
    readonly property string icon: !available || !enabled ? "bluetooth_disabled" : connected ? "bluetooth_connected" : "bluetooth"

    function toggle() {
        if (adapter)
            adapter.enabled = !adapter.enabled;
    }

    Process {
        id: agent
        running: root.available && root.enabled
        command: ["bluetoothctl"]
        stdinEnabled: true
        onStarted: write("agent NoInputNoOutput\ndefault-agent\npairable on\n")
        onExited: if (root.available && root.enabled)
                      againAgent.start()
    }
    Timer {
        id: againAgent
        interval: 3000
        onTriggered: agent.running = root.available && root.enabled
    }

    property var pending: []
    function pair(d) {
        if (!d)
            return;
        agent.write("pairable on\n");
        d.pair();
        pending = pending.concat([d]);
    }
    Timer {
        interval: 500
        repeat: true
        running: root.pending.length > 0
        onTriggered: {
            const left = [];
            for (const d of root.pending) {
                if (d.paired || d.bonded) {
                    d.trusted = true;
                    d.connect();
                } else if (d.pairing)
                    left.push(d);
            }
            root.pending = left;
        }
    }
    function setTrusted(d, v) {
        if (d)
            d.trusted = v;
    }
    function setBlocked(d, v) {
        if (d) {
            if (v && d.connected)
                d.disconnect();
            d.blocked = v;
        }
    }

    function rename(d, name) {
        if (!d || !name)
            return;
        const path = d.dbusPath || ("/org/bluez/hci0/dev_" + d.address.replace(/:/g, "_"));
        Quickshell.execDetached(["busctl", "call", "org.bluez", path, "org.freedesktop.DBus.Properties", "Set", "ssv", "org.bluez.Device1", "Alias",
                                 "s", name]);
    }
    function find(address) {
        return all.find(d => d.address === address) ?? null;
    }
    function setScanning(v) {
        if (adapter) {
            if (v)
                agent.write("pairable on\n");
            adapter.discovering = v;
        }
    }

    function iconFor(d) {
        const i = d?.icon ?? "";
        if (i.includes("headset") || i.includes("headphones"))
            return "headphones";
        if (i.includes("audio"))
            return "speaker";
        if (i.includes("keyboard"))
            return "keyboard";
        if (i.includes("mouse"))
            return "mouse";
        if (i.includes("gaming") || i.includes("joystick"))
            return "sports_esports";
        if (i.includes("phone"))
            return "smartphone";
        if (i.includes("computer"))
            return "computer";
        return "bluetooth";
    }
}
