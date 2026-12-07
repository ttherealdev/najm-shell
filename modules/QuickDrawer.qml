import QtQuick
import "../components"
import "../services"
import "../theme"
import "quick"
import "settings"

Item {
    id: root

    property Item island
    property Item center
    readonly property bool byHover: Config.bar.popouts !== "press"

    PanelMachine {
        id: machine
        hoverOpens: root.byHover
        hoverDelay: Config.bar.popoutDelay
        leaveDelay: 300
    }
    readonly property bool shown: machine.shown
    readonly property bool pinned: machine.pinned
    function toggle() {
        machine.send("toggle");
    }

    function openWall() {
        page = "wall";
        machine.send("pin");
    }
    function close() {
        machine.send("close");
    }

    property string page: "quick"
    readonly property bool clockPage: page === "wall" || page === "calendar" || page === "weather"
    property bool islandIn: false
    property bool armed: true
    function islandHover(h, which) {
        islandIn = h;
        if (!h)
            armed = true;
        if (clockPage && machine.shown)
            return;
        if (h && !armed)
            return;
        if (h && which && (machine.shown || root.byHover))
            page = which;
        machine.pointer(h || panelHover.hovered);
    }
    function islandPressed(which) {
        const fromClock = which === "wall" || which === "calendar" || which === "weather";
        if (machine.shown && which && which !== page) {
            page = which;
            machine.send("pin");
            return;
        }
        if (which)
            page = which;
        machine.send(root.byHover && machine.state === "peek" ? "pin" : "toggle");
        if (!machine.shown) {
            machine.pointer(false);
            if (!fromClock && islandIn)
                armed = false;
        }
    }

    readonly property Item panelItem: panel
    readonly property var widths: ({
                                       power: 320,
                                       net: 360,
                                       bt: 360,
                                       sound: 400,
                                       keys: 320,
        calendar: 380,
        weather: 620
                                   })
    readonly property int baseW: page === "wall" ? Math.min(root.width - 120, 980) : widths[page] ?? 400
    readonly property var minW: ({
                                     quick: 380,
                                     power: 300,
                                     net: 320,
                                     bt: 320,
                                     sound: 340,
                                     keys: 300,
        calendar: 380,
        weather: 620
                                 })
    property int w: page === "wall" ? baseW : clockPage ? Math.max(minW[page] ?? 360, center ? Math.round(center.width) : 0) : cut && island ? Math.max(minW[page] ?? 340, Math.round(island.width)) : baseW
    readonly property int fullH: Math.max(page === "power" ? 120 : page === "wall" ? 160 : page === "quick" ? 200 : 90, panelLoader.item?.implicitHeight
                                          ?? 420)
    property real h: fullH
    Behavior on h {
        enabled: root.shown
        Anim {
            type: "island"
        }
    }
    property real swap: 1
    onPageChanged: if (shown)
                       swapIn.restart()
    NumberAnimation {
        id: swapIn
        target: root
        property: "swap"
        from: 0
        to: 1
        duration: 220 * Theme.anim.k
        easing.type: Easing.OutCubic
    }
    Behavior on w {
        enabled: root.shown
        Anim {
            type: "island"
        }
    }

    readonly property real gap: 0

    property real offsetScale: shown ? 0 : 1
    Behavior on offsetScale {
        NumberAnimation {
            duration: 500 * Theme.anim.k
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Theme.anim.expressiveSpatial
        }
    }

    readonly property bool band: Theme.bar.style === "band"

    readonly property bool cut: Config.bar.panels === "morph" && Theme.bar.style !== "band"
    readonly property var shape: !panel.visible ? null : {
                                                      x: panel.x,
                                                      y: panel.y + slide.y,
                                                      w: w,
                                                      h: h,
                                                      radius: 26,
                                                      m: jelly.m,
                                                      melt: band ? "full" : Theme.bar.style === "islands"
                                                  }

    JellyBody {
        id: jelly
        amount: 0.12
        running: panel.visible
        px: panel.x + panel.width / 2
        py: panel.y + slide.y + panel.height / 2
    }

    Item {
        id: panel
        readonly property bool fromClock: root.clockPage
        readonly property Item anchorItem: fromClock ? root.center : root.island
        x: !anchorItem ? 0 : root.cut && !fromClock ? Math.max(Theme.frame.size, Math.min(root.width - Theme.frame.size - root.w,
                                                                                          anchorItem.x + anchorItem.width - root.w)) :
                                                      fromClock ? Math.max(Theme.frame.size, Math.min(root.width - Theme.frame.size - root.w,
                                                                                                      anchorItem.x + anchorItem.width / 2
                                                                                                      - root.w / 2)) : Theme.hangX(
                                                                      anchorItem.x, anchorItem.width, root.w, false, Theme.frame.size,
                                                                      root.width - Theme.frame.size)

        y: (anchorItem ? anchorItem.y + anchorItem.height + root.gap : 0) - (root.cut ? 0 : (root.h + 8) * root.offsetScale)
        width: root.w
        height: root.h
        visible: root.offsetScale < 1
        clip: root.cut

        Item {
            id: slide
            width: parent.width
            height: parent.height
            y: root.cut ? -(root.h + 8) * root.offsetScale : 0

            HoverHandler {
                id: panelHover
                onHoveredChanged: {
                    if (!machine.shown)
                        return;
                    machine.pointer(hovered || (root.islandIn && root.armed));
                }
            }

            Loader {
                id: panelLoader
                anchors.fill: parent
                active: panel.visible || linger.running
                opacity: (1 - root.offsetScale) * root.swap
                transform: Matrix4x4 {
                    matrix: jelly.matrixAround(root.w / 2, root.h / 2)
                }
                sourceComponent: ({
                                      calendar: calendarPanel,
 weather: weatherPanel,
 power: powerPanel,
                                      wall: wallPanel,
                                      net: netPanel,
                                      bt: btPanel,
                                      sound: soundPanel,
                                      keys: keysPanel
                                  })[root.page] ?? quickPanel
            }
            Component {
                id: quickPanel
                QuickPanel {
                    onOpenSettings: page => {
                        root.close();
                        Bus.openSettings(page);
                    }
                    onDone: root.close()
                }
            }
            Component {
                id: netPanel
                NetPanel {
                    onOpenSettings: page => {
                        root.close();
                        Bus.openSettings(page);
                    }
                    onDone: root.close()
                }
            }
            Component {
                id: btPanel
                BtPanel {
                    onOpenSettings: page => {
                        root.close();
                        Bus.openSettings(page);
                    }
                    onDone: root.close()
                }
            }
            Component {
                id: soundPanel
                SoundPanel {
                    onOpenSettings: page => {
                        root.close();
                        Bus.openSettings(page);
                    }
                    onDone: root.close()
                }
            }
            Component {
                id: keysPanel
                KeysPanel {
                    onOpenSettings: page => {
                        root.close();
                        Bus.openSettings(page);
                    }
                    onDone: root.close()
                }
            }
            Component {
                id: calendarPanel
                CalendarPanel {
                    onDone: root.close()
                }
            }
            Component {
                id: weatherPanel
                WeatherPanel {
                    onOpenSettings: page => {
                        root.close();
                        Bus.openSettings(page);
                    }
                    onDone: root.close()
                }
            }
            Component {
                id: wallPanel
                WallPanel {
                    onDone: root.close()
                }
            }
            Component {
                id: powerPanel
                PowerPanel {
                    onOpenSettings: page => {
                        root.close();
                        Bus.openSettings(page);
                    }
                    onDone: root.close()
                }
            }
            Timer {
                id: linger
                interval: 5000
                running: !panel.visible
            }
        }
    }
}
