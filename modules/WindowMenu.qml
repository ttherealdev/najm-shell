import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Io
import Quickshell.Widgets
import "../components"
import "../services"
import "../theme"

Item {
    id: root

    property Item island
    property real anchorX: 0
    property bool shown: false
    property var win: null

    function open(x) {
        anchorX = x;
        reader.running = true;
    }
    function close() {
        shown = false;
        confirmKill = false;
    }
    function toggle(x) {
        shown ? close() : open(x);
    }
    Process {
        id: reader
        command: ["hyprctl", "-j", "activewindow"]
        stdout: StdioCollector {
            onStreamFinished: {
                let w = null;
                try {
                    w = JSON.parse(text);
                } catch (e) {}
                root.win = w?.address ? w : null;
                if (root.win || Hypr.hidden.length)
                    root.shown = true;
            }
        }
    }

    Timer {
        id: reread
        interval: 120
        onTriggered: if (root.shown)
                         reader.running = true
    }

    readonly property string target: win ? "address:" + win.address : ""
    function act(lua, legacy) {
        if (!win)
            return;
        Hypr.dispatch(lua.replace("$W", `window = "${target}"`), legacy.replace("$W", target));
        reread.restart();
    }
    property bool confirmKill: false

    readonly property int w: cut && island ? Math.max(340, Math.min(520, island.width)) : 340
    readonly property int h: col.implicitHeight + 32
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

    property real offsetScale: shown ? 0 : 1
    Behavior on offsetScale {
        NumberAnimation {
            duration: 500 * Theme.anim.k
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Theme.anim.expressiveSpatial
        }
    }
    JellyBody {
        id: jelly
        amount: 0.12
        running: panel.visible
        px: panel.x + panel.width / 2
        py: panel.y + slide.y + panel.height / 2
    }

    readonly property Item panelItem: panel
    Item {
        id: panel
        x: !root.island ? 0 : Config.bar.panels === "morph" && Theme.bar.style !== "band" ? Math.max(Theme.frame.size, Math.min(root.width
                                                                                                                                - root.w
                                                                                                                                - Theme.frame.size,
                                                                                                                                root.island.x)) :
                                                                                            Math.max(Theme.frame.size, Math.min(root.width
                                                                                                                                - root.w
                                                                                                                                - Theme.frame.size,
                                                                                                                                Math.max(Theme.hangX(
                                                                                                                                             root.island.x,
                                                                                                                                             root.island.width,
                                                                                                                                             root.w, true,
                                                                                                                                             Theme.frame.size,
                                                                                                                                             root.width
                                                                                                                                             - Theme.frame.size),
                                                                                                                                         root.island.x
                                                                                                                                         + root.anchorX
                                                                                                                                         - 40)))
        y: (root.island ? root.island.y + root.island.height : 0) - (root.cut ? 0 : (root.h + 8) * root.offsetScale)
        width: root.w
        height: root.h
        visible: root.offsetScale < 1
        clip: root.cut

        Item {
            id: slide
            width: parent.width
            height: parent.height
            y: root.cut ? -(root.h + 8) * root.offsetScale : 0

            ColumnLayout {
                id: col
                anchors {
                    left: parent.left
                    right: parent.right
                    top: parent.top
                    margins: 16
                }
                spacing: 10
                opacity: 1 - root.offsetScale
                transform: Matrix4x4 {
                    matrix: jelly.matrixAround(root.w / 2, root.h / 2)
                }

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 12
                    IconImage {
                        implicitSize: 36
                        source: Quickshell.iconPath(DesktopEntries.heuristicLookup(root.win?.class ?? "")?.icon ?? "",
                                                    "application-x-executable")
                    }
                    Column {
                        Layout.fillWidth: true
                        Txt {
                            width: parent.width
                            text: DesktopEntries.heuristicLookup(root.win?.class ?? "")?.name || root.win?.class || "No window here"
                            font.weight: Font.Bold
                            elide: Text.ElideRight
                        }
                        Txt {
                            width: parent.width
                            text: root.win?.title ?? ""
                            font.pixelSize: Theme.font.small
                            color: Colors.textOnSurfaceVariant
                            elide: Text.ElideRight
                        }
                    }
                    IconButton {
                        icon: "close"
                        size: 32
                        iconSize: 18
                        onClicked: root.close()
                    }
                }

                GridLayout {
                    visible: !!root.win
                    Layout.fillWidth: true
                    columns: 3
                    rowSpacing: 6
                    columnSpacing: 6
                    Choice {
                        icon: "picture_in_picture"
                        label: "Float"
                        on: !!root.win?.floating
                        onClicked: root.act(`hl.dsp.window.float({ action = "toggle", $W })`, "togglefloating $W")
                    }
                    Choice {
                        icon: "crop_square"
                        label: "Maximise"
                        on: root.win?.fullscreen === 1
                        onClicked: root.act(`hl.dsp.window.fullscreen({ mode = "maximized", action = "toggle", $W })`,
                                            "fullscreenstate 1 -1")
                    }
                    Choice {
                        icon: "fullscreen"
                        label: "Fullscreen"
                        on: root.win?.fullscreen === 2
                        onClicked: root.act(`hl.dsp.window.fullscreen({ mode = "fullscreen", action = "toggle", $W })`,
                                            "fullscreenstate 2 -1")
                    }
                    Choice {
                        icon: "push_pin"
                        label: "Pin"
                        on: !!root.win?.pinned
                        enabled: !!root.win?.floating
                        onClicked: root.act(`hl.dsp.window.pin({ action = "toggle", $W })`, "pin $W")
                    }
                    Choice {
                        icon: "filter_center_focus"
                        label: "Centre"
                        enabled: !!root.win?.floating
                        onClicked: root.act(`hl.dsp.window.center({ $W })`, "centerwindow")
                    }
                    Choice {
                        icon: "visibility_off"
                        label: "Hide"
                        onClicked: {
                            root.act(`hl.dsp.window.move({ workspace = "special:minimized", follow = false, $W })`,
                                     "movetoworkspacesilent special:minimized,$W");
                            root.close();
                        }
                    }
                }

                Txt {
                    visible: !!root.win
                    text: "Move to workspace"
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                }
                Row {
                    visible: !!root.win
                    Layout.fillWidth: true
                    spacing: 6
                    Repeater {
                        model: Math.max(Config.bar.workspaces, 5)
                        delegate: Rectangle {
                            required property int index
                            readonly property int ws: index + 1
                            readonly property bool here: root.win?.workspace?.id === ws
                            width: (col.width - 6 * (Math.max(Config.bar.workspaces, 5) - 1)) / Math.max(Config.bar.workspaces, 5)
                            height: 34
                            radius: ma.pressed ? 8 : 12
                            color: here ? Colors.primary : ma.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainerHigh
                            Behavior on color {
                                ColorAnimation {
                                    duration: Theme.anim.fast
                                }
                            }
                            Behavior on radius {
                                Anim {
                                    type: "fast"
                                }
                            }
                            Txt {
                                anchors.centerIn: parent
                                text: parent.ws
                                font.weight: Font.Bold
                                color: parent.here ? Colors.textOnPrimary : Colors.textOnSurface
                            }
                            MouseArea {
                                id: ma
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor

                                acceptedButtons: Qt.LeftButton | Qt.MiddleButton
                                onClicked: m => root.act(`hl.dsp.window.move({ workspace = "${parent.ws}", follow = ${m.button
                                                         === Qt.MiddleButton}, $W })`, `${m.button === Qt.MiddleButton ? "movetoworkspace" :
                                                                                                                         "movetoworkspacesilent"
                                                                                                                         } 
${parent.ws},$W`)
                            }
                        }
                    }
                }

                Txt {
                    visible: Hypr.hidden.length > 0
                    text: "Hidden windows"
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                }
                Repeater {
                    model: Hypr.hidden
                    delegate: Rectangle {
                        required property var modelData
                        Layout.fillWidth: true
                        implicitHeight: 40
                        radius: 14
                        color: hma.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainerHigh
                        Behavior on color {
                            ColorAnimation {
                                duration: Theme.anim.fast
                            }
                        }
                        RowLayout {
                            anchors {
                                fill: parent
                                leftMargin: 10
                                rightMargin: 10
                            }
                            spacing: 10
                            IconImage {
                                implicitSize: 22
                                source: Quickshell.iconPath(DesktopEntries.heuristicLookup(modelData.lastIpcObject?.class
                                                                                           ?? modelData.wayland?.appId ?? "")?.icon ?? "",
                                                            "application-x-executable")
                            }
                            Txt {
                                Layout.fillWidth: true
                                text: modelData.title
                                elide: Text.ElideRight
                                font.pixelSize: Theme.font.small
                            }
                            Icon {
                                name: "open_in_browser"
                                font.pixelSize: 18
                                color: Colors.primary
                            }
                        }
                        MouseArea {
                            id: hma
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: Hypr.unhide(modelData)
                        }
                    }
                }

                RowLayout {
                    visible: !!root.win
                    Layout.fillWidth: true
                    spacing: 6
                    Choice {
                        Layout.fillWidth: true
                        icon: "close"
                        label: "Close"
                        wide: true
                        onClicked: {
                            root.act(`hl.dsp.window.close({ $W })`, "closewindow $W");
                            root.close();
                        }
                    }
                    Choice {
                        Layout.fillWidth: true
                        icon: "dangerous"
                        label: root.confirmKill ? "Sure? Kill it" : "Force quit"
                        wide: true
                        danger: true
                        onClicked: {
                            if (!root.confirmKill) {
                                root.confirmKill = true;
                                return;
                            }
                            root.act(`hl.dsp.window.kill({ $W })`, "killwindow $W");
                            root.close();
                        }
                    }
                }
            }
        }
    }

    component Choice: Rectangle {
        id: c
        property string icon
        property string label
        property bool on: false
        property bool wide: false
        property bool danger: false
        signal clicked
        Layout.fillWidth: true
        implicitHeight: wide ? 42 : 62
        radius: ca.pressed ? 10 : 16
        opacity: enabled ? 1 : 0.4
        color: on ? Colors.primary : danger && ca.containsMouse ? Colors.errorContainer : ca.containsMouse ? Colors.surfaceContainerHighest :
                                                                                                             Colors.surfaceContainerHigh
        Behavior on radius {
            Anim {
                type: "fast"
            }
        }
        Behavior on color {
            ColorAnimation {
                duration: Theme.anim.fast
            }
        }
        Grid {
            anchors.centerIn: parent
            columns: c.wide ? 2 : 1
            spacing: c.wide ? 8 : 4
            horizontalItemAlignment: Grid.AlignHCenter
            verticalItemAlignment: Grid.AlignVCenter
            Icon {
                name: c.icon
                font.pixelSize: 20
                color: c.on ? Colors.textOnPrimary : c.danger ? Colors.error : Colors.textOnSurface
            }
            Txt {
                text: c.label
                font.pixelSize: Theme.font.small
                font.weight: Font.DemiBold
                color: c.on ? Colors.textOnPrimary : c.danger ? Colors.error : Colors.textOnSurface
            }
        }
        MouseArea {
            id: ca
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: c.clicked()
        }
    }
}
