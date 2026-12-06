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
    readonly property bool hasToggle: Bt.available
    readonly property bool on: Bt.enabled
    function flip() {
        Bt.toggle();
    }
    implicitWidth: 360
    implicitHeight: col.implicitHeight + 32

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
            icon: Bt.icon
            title: "Bluetooth"
            subtitle: !Bt.available ? "No adapter" : !Bt.enabled ? "Off" : Bt.connected ? Bt.connectedDevices.map(d => d.name).join(", ") :
                                                                                          Bt.paired.length + " paired"
            toggle: Bt.available
            checked: Bt.enabled
            onToggled: Bt.toggle()
            onMore: root.openSettings("connections")
        }

        Item {
            visible: !root.compact
            implicitHeight: 4
        }

        Repeater {
            model: Bt.enabled ? Bt.paired.slice().sort((a, b) => b.connected - a.connected).slice(0, 6) : []
            delegate: PickRow {
                required property var modelData
                icon: Bt.iconFor(modelData)
                title: modelData.name || modelData.address
                subtitle: modelData.connected ? "Connected" : "Paired"
                active: modelData.connected
                busy: modelData.state === 2 || modelData.state === 3
                trailing: modelData.connected && modelData.batteryAvailable ? Math.round(modelData.battery * 100) + "%" : ""
                onClicked: modelData.connected ? modelData.disconnect() : modelData.connect()
            }
        }

        Txt {
            visible: Bt.enabled && Bt.paired.length === 0
            text: "No paired devices yet"
            color: Colors.textOnSurfaceVariant
            Layout.leftMargin: 4
        }
    }
}
