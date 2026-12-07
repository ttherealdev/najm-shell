import QtQuick
import "components"
import "modules"
import "theme"

Item {
    id: root

    property int workspace: 1
    property var occupied: []
    property string appName: ""
    property string windowTitle: ""
    property int unread: 0
    property int volume: 0
    property bool muted: false
    property int battery: 0
    property bool charging: false
    property bool hasBattery: true
    property bool wired: false
    property bool quickOpen: false
    property string openPage: ""
    signal statusHovered(bool on)
    signal statusClicked
    property int wifiLevel: 3
    property bool bluetooth: true
    property bool btConnected: false
    property alias center: center

    readonly property Item leftItem: leftSection
    readonly property Item centerItem: center
    readonly property Item rightItem: rightSection

    signal launcherClicked
    signal notificationsClicked
    signal clockClicked
    signal weatherClicked
    property string clockPage: ""
    signal titleClicked(real x)
    signal hiddenClicked
    signal powerClicked
    signal powerHovered(bool on)
    property bool powerOpen: false
    signal workspaceActivated(int id)
    signal workspaceScrolled(int d)
    signal settingsClicked

    readonly property int edge: Theme.frame.size + Theme.bar.lift

    readonly property string layout: Config.bar.layout
    readonly property bool mirror: Config.bar.mirror
    readonly property real gap: Config.bar.islandGap
    readonly property real ins: layout === "inset" ? Config.bar.inset : 0

    readonly property Item itemA: mirror ? rightSection : leftSection
    readonly property Item itemC: mirror ? leftSection : rightSection
    readonly property real clockX: layout === "left" ? edge + itemA.width + gap : layout === "right" ? width - edge - itemC.width - gap
                                                                                                       - center.width : (width
                                                                                                                         - center.width) / 2
    readonly property real aX: layout === "center" || layout === "right" ? clockX - gap - itemA.width : edge + ins
    readonly property real cX: layout === "center" || layout === "left" ? clockX + center.width + gap : width - edge - ins - itemC.width

    readonly property bool joined: ["center", "left", "right"].includes(layout) && gap < Theme.bar.radius

    readonly property bool aAtEdge: (layout === "spread" || layout === "left") && Theme.bar.style !== "pills"
    readonly property bool cAtEdge: (layout === "spread" || layout === "right") && Theme.bar.style !== "pills"

    property bool sliding: false
    onLayoutChanged: slideOn()
    onMirrorChanged: slideOn()
    Connections {
        target: Config.bar
        function onInsetChanged() {
            root.slideOn();
        }
        function onIslandGapChanged() {
            root.slideOn();
        }
    }
    function slideOn() {
        sliding = true;
        slideOff.restart();
    }
    Timer {
        id: slideOff
        interval: Theme.anim.island + 80
        onTriggered: root.sliding = false
    }
    implicitHeight: Theme.reserveTop

    LeftSection {
        id: leftSection
        x: root.mirror ? root.cX : root.aX
        joinRight: root.joined && !root.mirror
        joinLeft: root.joined && root.mirror
        flushLeft: root.aAtEdge && !root.mirror
        flushRight: root.cAtEdge && root.mirror
        Behavior on x {
            enabled: root.sliding
            Anim {
                type: "island"
            }
        }
        y: root.edge
        workspace: root.workspace
        occupied: root.occupied
        appName: root.appName
        windowTitle: root.windowTitle
        onLauncherClicked: root.launcherClicked()
        onTitleClicked: x => root.titleClicked(x)
        onHiddenClicked: root.hiddenClicked()
        onWorkspaceActivated: id => root.workspaceActivated(id)
        onWorkspaceScrolled: d => root.workspaceScrolled(d)
    }

    CenterSection {
        id: center
        x: root.clockX
        joinLeft: root.joined
        joinRight: root.joined
        Behavior on x {
            enabled: root.sliding
            Anim {
                type: "island"
            }
        }
        y: root.edge
        unread: root.unread
        onNotificationsClicked: root.notificationsClicked()
        onClockClicked: root.clockClicked()
        onWeatherClicked: root.weatherClicked()
        calendarOpen: root.clockPage === "calendar"
        weatherOpen: root.clockPage === "weather"
    }

    RightSection {
        id: rightSection
        x: root.mirror ? root.aX : root.cX
        joinLeft: root.joined && !root.mirror
        joinRight: root.joined && root.mirror
        flushRight: root.cAtEdge && !root.mirror
        flushLeft: root.aAtEdge && root.mirror
        Behavior on x {
            enabled: root.sliding
            Anim {
                type: "island"
            }
        }
        y: root.edge
        volume: root.volume
        muted: root.muted
        battery: root.battery
        charging: root.charging
        wifiLevel: root.wifiLevel
        bluetooth: root.bluetooth
        btConnected: root.btConnected
        hasBattery: root.hasBattery
        wired: root.wired
        quickOpen: root.quickOpen
        openPage: root.openPage
        onStatusHovered: on => root.statusHovered(on)
        onStatusClicked: root.statusClicked()
        onPowerClicked: root.powerClicked()
        onPowerHovered: on => root.powerHovered(on)
        powerOpen: root.powerOpen
        onSettingsClicked: root.settingsClicked()
    }
}
