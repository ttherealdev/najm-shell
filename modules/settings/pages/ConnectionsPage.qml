import QtQuick
import QtQuick.Layouts
import M3Shapes
import Quickshell.Bluetooth
import ".."
import "../../../components"
import "../../../services"
import "../../../theme"

ColumnLayout {
    id: page
    property var host
    spacing: Theme.spacing.xl

    readonly property bool online: Ethernet.connected || Wifi.connected
    property string sub: ""
    property string device: ""
    readonly property var dev: device ? Bt.find(device) : null
    property bool forgetArmed: false
    onDeviceChanged: forgetArmed = false
    onSubChanged: {
        Wifi.scanning = sub === "wifi";
        if (sub !== "bluetooth")
            Bt.setScanning(false);
    }
    Component.onDestruction: {
        Wifi.scanning = false;
        Bt.setScanning(false);
    }
    readonly property var subTitles: ({
                                          wifi: "Wi-Fi",
                                          bluetooth: "Bluetooth",
                                          ethernet: "Ethernet"
                                      })

    RowLayout {
        visible: page.sub !== ""
        spacing: 12
        IconButton {
            icon: "arrow_back"
            kind: "tonal"
            onClicked: page.device ? page.device = "" : page.sub = ""
        }
        Txt {
            text: page.device ? (page.dev?.name ?? "Device") : page.subTitles[page.sub] ?? ""
            font.pixelSize: 22
            font.weight: Font.Bold
        }
    }

    Rectangle {
        visible: page.sub === ""
        Layout.fillWidth: true
        implicitHeight: 108
        radius: 28
        color: page.online ? Colors.primaryContainer : Colors.surfaceContainerHigh
        Behavior on color {
            ColorAnimation {
                duration: Theme.anim.medium
            }
        }
        MaterialShape {
            id: heroShape
            anchors {
                left: parent.left
                leftMargin: 22
                verticalCenter: parent.verticalCenter
            }
            width: 64
            height: 64
            implicitSize: 64
            shape: page.online ? MaterialShape.SoftBurst : MaterialShape.Circle
            color: page.online ? Colors.primary : Colors.surfaceContainerHighest
            animationDuration: Theme.anim.slow
            RotationAnimation on rotation {
                running: page.online && page.visible
                loops: Animation.Infinite
                from: 0
                to: 360
                duration: 24000
            }
            Icon {
                anchors.centerIn: parent
                rotation: -heroShape.rotation
                name: Ethernet.connected ? "lan" : Wifi.connected ? Wifi.icon : "cloud_off"
                fill: 1
                font.pixelSize: 30
                color: page.online ? Colors.textOnPrimary : Colors.textOnSurfaceVariant
            }
        }
        Column {
            anchors {
                left: heroShape.right
                leftMargin: 18
                verticalCenter: parent.verticalCenter
            }
            spacing: 2
            Txt {
                text: page.online ? "You're online" : "Offline"
                font.pixelSize: 22
                font.weight: Font.Bold
                color: page.online ? Colors.textOnPrimaryContainer : Colors.textOnSurface
            }
            Txt {
                text: Ethernet.connected ? "via Ethernet  ·  " + (Ethernet.profile || Ethernet.iface) + (Ethernet.ip ? "  ·  "
                                                                                                                       + Ethernet.ip : "") :
                                           Wifi.connected ? "via Wi-Fi  ·  " + Wifi.ssid : "No network connection"
                color: page.online ? Colors.textOnPrimaryContainer : Colors.textOnSurfaceVariant
                opacity: 0.85
            }
        }
    }

    Group {
        visible: page.sub === ""
        title: "Networks"
        SettingRow {
            icon: Wifi.icon
            title: "Wi-Fi"
            subtitle: !Wifi.available ? "No Wi-Fi card" : !Wifi.enabled ? "Off" : Wifi.connected ? Wifi.ssid : "Not connected"
            clickable: true
            onClicked: page.sub = "wifi"
            Switch {
                visible: Wifi.available
                checked: Wifi.enabled
                onToggled: Wifi.toggle()
            }
            Icon {
                anchors.verticalCenter: parent.verticalCenter
                name: "chevron_right"
                font.pixelSize: 22
                color: Colors.textOnSurfaceVariant
            }
        }
        SettingRow {
            icon: Bt.icon
            title: "Bluetooth"
            subtitle: !Bt.available ? "No adapter" : !Bt.enabled ? "Off" : Bt.connected ? Bt.deviceName : Bt.paired.length
                                                                                          + " paired devices"

            clickable: true
            onClicked: page.sub = "bluetooth"
            Switch {
                visible: Bt.available
                checked: Bt.enabled
                onToggled: Bt.toggle()
            }
            Icon {
                anchors.verticalCenter: parent.verticalCenter
                name: "chevron_right"
                font.pixelSize: 22
                color: Colors.textOnSurfaceVariant
            }
        }
        SettingRow {
            icon: Ethernet.icon
            title: "Ethernet"
            subtitle: !Ethernet.available ? "No wired adapter" : Ethernet.connected ? "Connected" + (Ethernet.ip ? "  ·  " + Ethernet.ip :
                                                                                                                   "") : Ethernet.hasLink
                                                                                      ? "Cable plugged in" : "Cable unplugged"
            clickable: true
            onClicked: page.sub = "ethernet"
            Icon {
                anchors.verticalCenter: parent.verticalCenter
                name: "chevron_right"
                font.pixelSize: 22
                color: Colors.textOnSurfaceVariant
            }
        }
    }

    Group {
        visible: page.sub === "wifi"
        title: "Wi-Fi"
        SettingRow {
            icon: Wifi.icon
            title: "Wi-Fi"
            subtitle: !Wifi.available ? "No Wi-Fi card" : !Wifi.enabled ? "Off" : Wifi.connected ? Wifi.ssid + "  ·  signal " + Math.round(
                                                                                                       Wifi.strength(Wifi.network) * 100)
                                                                                                   + "%" : Wifi.networks.length
                                                                                                   + " networks nearby"
            clickable: Wifi.available
            onClicked: Wifi.toggle()
            Switch {
                visible: Wifi.available
                checked: Wifi.enabled
                onToggled: Wifi.toggle()
            }
        }
        SettingRow {
            visible: Wifi.connected
            icon: Wifi.strengthIcon(Wifi.network)
            title: Wifi.ssid
            subtitle: "Connected"
            IconButton {
                icon: "link_off"
                kind: "tonal"
                onClicked: Wifi.disconnect()
            }
        }
        Repeater {
            model: Wifi.enabled ? Wifi.networks.filter(n => !n.connected) : []
            SettingRow {
                id: net
                required property var modelData
                readonly property bool asking: Wifi.prompt === modelData
                icon: Wifi.strengthIcon(modelData)
                title: modelData.name
                subtitle: Wifi.pending === modelData.name || modelData.stateChanging ? "Connecting…" : asking && Wifi.error ? Wifi.error : modelData.known
                                                                                                                              ? "Saved" :
                                                                                                                                Wifi.secured(
                                                                                                                                    modelData)
                                                                                                                                ? "Secured" :
                                                                                                                                  "Open"
                clickable: true
                onClicked: {
                    if (Wifi.needsPassword(modelData)) {
                        Wifi.error = "";
                        Wifi.prompt = modelData;
                    } else
                        Wifi.connect(modelData);
                }
                Icon {
                    anchors.verticalCenter: parent.verticalCenter
                    visible: Wifi.secured(net.modelData)
                    name: "lock"
                    font.pixelSize: 18
                    color: Colors.textOnSurfaceVariant
                }
                IconButton {
                    visible: net.modelData.known
                    icon: "delete"
                    onClicked: Wifi.forget(net.modelData)
                }

                extra: Rectangle {
                    visible: net.asking
                    width: parent ? parent.width : 300
                    height: visible ? 44 : 0
                    radius: 22
                    color: Colors.surfaceContainerHighest
                    TextInput {
                        id: pass
                        anchors {
                            left: parent.left
                            leftMargin: 18
                            right: go.left
                            rightMargin: 8
                            verticalCenter: parent.verticalCenter
                        }
                        echoMode: TextInput.Password
                        color: Colors.textOnSurface
                        font.pixelSize: Theme.font.normal
                        focus: net.asking
                        onAccepted: Wifi.connect(net.modelData, text)
                        Txt {
                            visible: !pass.text
                            text: "Password"
                            color: Colors.textOnSurfaceVariant
                        }
                    }
                    IconButton {
                        id: go
                        anchors.right: parent.right
                        anchors.rightMargin: 4
                        anchors.verticalCenter: parent.verticalCenter
                        icon: "arrow_forward"
                        kind: "filled"
                        size: 36
                        iconSize: 18
                        onClicked: Wifi.connect(net.modelData, pass.text)
                    }
                }
            }
        }
    }

    Group {
        visible: page.sub === "bluetooth" && !page.device
        title: "Bluetooth"
        note: Bt.available ? "" : "No Bluetooth adapter, or the bluetooth service isn't running"
        SettingRow {
            icon: Bt.icon
            title: "Bluetooth"
            subtitle: !Bt.available ? "No adapter" : !Bt.enabled ? "Off" : Bt.connected ? Bt.deviceName : Bt.paired.length
                                                                                          + " paired devices"

            clickable: Bt.available
            onClicked: Bt.toggle()
            Switch {
                visible: Bt.available
                checked: Bt.enabled
                onToggled: Bt.toggle()
            }
        }
        Repeater {
            model: Bt.enabled ? Bt.paired : []
            SettingRow {
                id: dev
                required property var modelData
                icon: Bt.iconFor(modelData)
                title: modelData.name
                subtitle: modelData.connected ? "Connected" + (modelData.batteryAvailable ? "  ·  battery " + Math.round(modelData.battery
                                                                                                                         * 100) + "%" : "") :
                                                modelData.state === BluetoothDeviceState.Connecting ? "Connecting…" : "Click to connect"
                clickable: true

                onClicked: page.device = modelData.address
                IconButton {
                    icon: dev.modelData.connected ? "link_off" : "link"
                    onClicked: dev.modelData.connected ? dev.modelData.disconnect() : dev.modelData.connect()
                }
                Icon {
                    anchors.verticalCenter: parent.verticalCenter
                    name: "chevron_right"
                    font.pixelSize: 22
                    color: Colors.textOnSurfaceVariant
                }
            }
        }
        SettingRow {
            visible: Bt.enabled
            icon: "bluetooth_searching"
            title: "Search for devices"
            subtitle: Bt.scanning ? "Put your device in pairing mode" : "Headphones, speakers, keyboards…"
            clickable: true
            onClicked: Bt.setScanning(!Bt.scanning)
            Switch {
                checked: Bt.scanning
                onToggled: Bt.setScanning(!Bt.scanning)
            }
        }
        Repeater {
            model: Bt.enabled && Bt.scanning ? Bt.nearby : []
            SettingRow {
                required property var modelData
                icon: Bt.iconFor(modelData)
                title: modelData.name
                subtitle: modelData.pairing ? "Pairing…" : "Click to pair"
                clickable: true
                onClicked: Bt.pair(modelData)
            }
        }
    }

    Rectangle {
        visible: page.sub === "bluetooth" && !!page.dev
        Layout.fillWidth: true
        implicitHeight: 120
        radius: 28
        color: page.dev?.connected ? Colors.primaryContainer : Colors.surfaceContainerHigh
        Behavior on color {
            ColorAnimation {
                duration: Theme.anim.medium
            }
        }
        MaterialShape {
            id: devShape
            anchors {
                left: parent.left
                leftMargin: 22
                verticalCenter: parent.verticalCenter
            }
            width: 68
            height: 68
            implicitSize: 68
            shape: page.dev?.connected ? MaterialShape.Cookie9Sided : MaterialShape.Circle
            color: page.dev?.connected ? Colors.primary : Colors.surfaceContainerHighest
            animationDuration: Theme.anim.island
            RotationAnimation on rotation {
                running: !!page.dev?.connected && page.visible
                loops: Animation.Infinite
                from: 0
                to: 360
                duration: 24000
            }
            Icon {
                anchors.centerIn: parent
                rotation: -devShape.rotation
                name: Bt.iconFor(page.dev)
                fill: 1
                font.pixelSize: 32
                color: page.dev?.connected ? Colors.textOnPrimary : Colors.textOnSurfaceVariant
            }
        }
        Column {
            anchors {
                left: devShape.right
                leftMargin: 18
                right: parent.right
                rightMargin: 18
                verticalCenter: parent.verticalCenter
            }
            spacing: 6
            Txt {
                text: page.dev?.name ?? ""
                font.pixelSize: 22
                font.weight: Font.Bold
                color: page.dev?.connected ? Colors.textOnPrimaryContainer : Colors.textOnSurface
            }
            Txt {
                text: !page.dev ? "" : page.dev.connected ? "Connected" : page.dev.state === BluetoothDeviceState.Connecting ? "Connecting…" :
                                                                                                                               page.dev.blocked
                                                                                                                               ? "Blocked" :
                                                                                                                                 "Not connected"
                color: page.dev?.connected ? Colors.textOnPrimaryContainer : Colors.textOnSurfaceVariant
            }

            Row {
                visible: !!page.dev?.batteryAvailable
                spacing: 8
                Rectangle {
                    width: 140
                    height: 8
                    radius: 4
                    anchors.verticalCenter: parent.verticalCenter
                    color: Qt.alpha(Colors.textOnSurface, 0.15)
                    Rectangle {
                        width: parent.width * (page.dev?.battery ?? 0)
                        height: 8
                        radius: 4
                        color: (page.dev?.battery ?? 1) < 0.2 ? Colors.error : Colors.primary
                    }
                }
                Txt {
                    text: Math.round((page.dev?.battery ?? 0) * 100) + "% battery"
                    font.pixelSize: Theme.font.small
                    color: page.dev?.connected ? Colors.textOnPrimaryContainer : Colors.textOnSurfaceVariant
                }
            }
        }
    }
    Group {
        visible: page.sub === "bluetooth" && !!page.dev
        title: "Connection"
        SettingRow {
            icon: page.dev?.connected ? "link_off" : "link"
            title: page.dev?.connected ? "Disconnect" : "Connect"
            subtitle: page.dev?.blocked ? "Unblock it first" : ""
            enabled: !page.dev?.blocked
            clickable: true
            onClicked: page.dev.connected ? page.dev.disconnect() : page.dev.connect()
        }
        ToggleRow {
            icon: "autorenew"
            title: "Connect automatically"
            subtitle: "When it's on and nearby (BlueZ trusts it)"
            checked: !!page.dev?.trusted
            onToggled: Bt.setTrusted(page.dev, !page.dev.trusted)
        }
        ToggleRow {
            icon: "block"
            title: "Block"
            subtitle: "It can't connect until you unblock it"
            checked: !!page.dev?.blocked
            onToggled: Bt.setBlocked(page.dev, !page.dev.blocked)
        }
    }
    Group {
        visible: page.sub === "bluetooth" && !!page.dev
        title: "This device"
        SettingRow {
            icon: "edit"
            title: "Name"
            subtitle: "Press Enter to rename it"
            extra: Rectangle {
                width: parent ? parent.width : 0
                implicitHeight: 40
                radius: 14
                color: Colors.surfaceContainerHighest
                TextInput {
                    id: nameField
                    anchors {
                        fill: parent
                        leftMargin: 14
                        rightMargin: 14
                    }
                    verticalAlignment: TextInput.AlignVCenter
                    color: Colors.textOnSurface
                    font.family: Theme.font.family
                    font.pixelSize: Theme.font.normal
                    clip: true
                    text: page.dev?.name ?? ""
                    onAccepted: Bt.rename(page.dev, text)
                }
            }
        }
        SettingRow {
            icon: "info"
            title: page.dev?.address ?? ""
            subtitle: (page.dev?.paired || page.dev?.bonded ? "Paired" : "Not paired") + (page.dev?.trusted ? "  ·  trusted" : "")
        }
        SettingRow {
            icon: page.forgetArmed ? "delete_forever" : "delete"
            title: page.forgetArmed ? "Sure? It will need pairing again" : "Forget this device"
            clickable: true
            onClicked: {
                if (!page.forgetArmed) {
                    page.forgetArmed = true;
                    return;
                }
                const d = page.dev;
                page.device = "";
                d?.forget();
            }
        }
    }

    Group {
        visible: page.sub === "ethernet"
        title: "Ethernet"
        SettingRow {
            icon: Ethernet.icon
            title: "Ethernet"
            subtitle: !Ethernet.available ? "No wired adapter" : Ethernet.connected ? "Connected" + (Ethernet.speed > 0 ? "  ·  "
                                                                                                                          + Ethernet.speed
                                                                                                                          + " Mb/s" : "") :
                                                                                      Ethernet.hasLink ? "Cable plugged in" :
                                                                                                         "Cable unplugged"
            Switch {
                visible: Ethernet.available && Ethernet.hasLink
                checked: Ethernet.connected
                onToggled: Ethernet.toggle()
            }
        }
        SettingRow {
            visible: Ethernet.connected && Ethernet.ip !== ""
            icon: "router"
            title: Ethernet.ip
            subtitle: "Gateway " + (Ethernet.gateway || "—") + "  ·  DNS " + (Ethernet.dns || "—")
        }
    }
}
