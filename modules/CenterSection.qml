import QtQuick
import "../components"
import "../services"
import "../theme"

Island {
    id: root
    property bool live: true
    property date time: new Date()
    property int unread: 0
    signal notificationsClicked

    BarButton {
        anchors.verticalCenter: parent.verticalCenter
        Txt {
            anchors.verticalCenter: parent.verticalCenter
            text: Qt.formatDateTime(root.time, Regional.timeFormat)
            font.weight: Font.DemiBold
            font.features: {
                "tnum": 1
            }
        }
        Rectangle {
            visible: Config.region.showDate
            width: 3
            height: 3
            radius: 1.5
            color: Colors.outline
            anchors.verticalCenter: parent.verticalCenter
        }
        Txt {
            visible: Config.region.showDate
            anchors.verticalCenter: parent.verticalCenter
            text: Qt.formatDateTime(root.time, Config.region.dateFormat || "ddd d MMM")
            color: Colors.textOnSurfaceVariant
        }
    }
    BarButton {
        anchors.verticalCenter: parent.verticalCenter
        icon: "notifications"
        fill: root.unread > 0 ? 1 : 0
        badge: root.unread > 0
        onClicked: root.notificationsClicked()
    }

    Timer {
        running: root.live
        repeat: true
        triggeredOnStart: true
        interval: 60000
        onTriggered: {
            const now = new Date();
            root.time = now;

            interval = Config.region.seconds ? 1000 - now.getMilliseconds() + 5 : 60000 - (now.getSeconds() * 1000 + now.getMilliseconds())
                                               + 20;
        }
    }
}
