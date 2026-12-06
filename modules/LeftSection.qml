import QtQuick
import "../components"
import "../services"
import "../theme"

Island {
    id: root
    property int workspace: 1
    property var occupied: []
    property string appName: ""
    property string windowTitle: ""
    signal launcherClicked
    signal titleClicked(real x)
    signal hiddenClicked
    signal workspaceActivated(int id)
    signal workspaceScrolled(int d)

    BarButton {
        visible: Config.bar.showLogo
        anchors.verticalCenter: parent.verticalCenter
        onClicked: root.launcherClicked()
        NixLogo {
            size: 18
            mono: true
            monoColor: Colors.primary
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    Workspaces {
        anchors.verticalCenter: parent.verticalCenter
        focused: root.workspace
        occupiedIds: root.occupied
        urgentIds: Hypr.urgent
        jelly: Config.bar.wsJelly
        scrolls: Config.bar.wsScroll
        count: Math.max(Config.bar.workspaces, root.workspace, ...root.occupied.filter(i => i <= 10))
        onActivated: id => root.workspaceActivated(id)
    }

    readonly property bool titled: Config.bar.showTitle && root.appName !== ""
    Item {
        width: 4
        height: 1
        visible: root.titled
    }

    Row {
        id: title
        visible: root.titled
        Behavior on opacity {
            Anim {
                type: "fast"
            }
        }
        property string key: root.appName
        onKeyChanged: {
            opacity = 0.2;
            opacity = 1;
        }
        anchors.verticalCenter: parent.verticalCenter
        spacing: 7
        rightPadding: 8

        HoverHandler {
            cursorShape: Qt.PointingHandCursor
        }
        TapHandler {
            onTapped: root.titleClicked(title.x)
        }
        Txt {
            text: root.appName
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
        Txt {
            text: root.windowTitle
            color: Colors.textOnSurfaceVariant
            elide: Text.ElideRight
            width: Math.min(implicitWidth, Config.bar.titleWidth)
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    Rectangle {
        visible: Hypr.hidden.length > 0
        anchors.verticalCenter: parent.verticalCenter
        width: hr.implicitWidth + 14
        height: 24
        radius: 12
        color: hm.containsMouse ? Colors.secondaryContainer : Colors.surfaceContainerHigh
        Behavior on color {
            ColorAnimation {
                duration: Theme.anim.fast
            }
        }
        Row {
            id: hr
            anchors.centerIn: parent
            spacing: 4
            Icon {
                name: "visibility_off"
                font.pixelSize: 14
                color: Colors.textOnSurfaceVariant
                anchors.verticalCenter: parent.verticalCenter
            }
            Txt {
                text: Hypr.hidden.length
                font.pixelSize: Theme.font.small
                font.weight: Font.Bold
                anchors.verticalCenter: parent.verticalCenter
            }
        }
        MouseArea {
            id: hm
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: root.hiddenClicked()
        }
    }
    Item {
        width: 4
        height: 1
        visible: Hypr.hidden.length > 0
    }
}
