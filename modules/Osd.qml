import QtQuick
import "../components"
import "../services"
import "../theme"

// Volume, brightness and keyboard-layout pop-up. It grows out of the frame edge as part of the shell surface.
Item {
    id: root

    property bool blocked: false
    readonly property var cfg: Config.osd
    readonly property bool side: cfg.position === "right"

    property string kind: ""         // volume | mic | brightness | keyboard
    property string icon: ""
    property string label: ""
    property real value: 0
    property bool muted: false
    property bool shown: false
    // The bar is 0–100 %; past that (allowed by Sound › max volume) it's full and turns red
    readonly property real full: 1
    readonly property color fill: muted ? Colors.outline : value > 1.001 ? Colors.error : Colors.primary

    readonly property int w: side ? 64 : 340
    readonly property int h: side ? 260 : 64
    readonly property int edge: Theme.frame.size

    readonly property var shape: !panel.visible ? null : {
        x: panel.x,
        y: panel.y,
        w: w,
        h: h,
        radius: side ? 32 : 32,
        m: jelly.m
    }

    // Start listening a moment after login, so the first values don't pop it up
    property bool armed: false
    Timer {
        interval: 1500
        running: true
        onTriggered: root.armed = true
    }

    function pop(k, ic, lbl, v, mute) {
        if (!armed || !cfg.enabled || blocked)
            return;
        kind = k;
        icon = ic;
        label = lbl;
        value = v < 0 ? -1 : Math.min(1.5, v);   // -1: no level (keyboard layout)
        muted = !!mute;
        shown = true;
        hide.restart();
    }
    Timer {
        id: hide
        interval: Math.max(600, root.cfg.timeout)
        onTriggered: root.shown = false
    }
    onBlockedChanged: if (blocked)
                          shown = false

    Connections {
        target: Audio
        enabled: root.cfg.volume
        function onVolumeChanged() {
            root.pop("volume", Audio.icon, "Volume", Audio.volume, Audio.muted);
        }
        function onMutedChanged() {
            root.pop("volume", Audio.icon, Audio.muted ? "Muted" : "Volume", Audio.volume, Audio.muted);
        }
        function onMicMutedChanged() {
            root.pop("mic", Audio.micMuted ? "mic_off" : "mic", Audio.micMuted ? "Microphone off" : "Microphone on", Audio.micVolume,
                     Audio.micMuted);
        }
    }
    Connections {
        target: Display
        enabled: root.cfg.brightness
        function onChanged(output, v) {
            root.pop("brightness", v < 0.34 ? "brightness_low" : v < 0.67 ? "brightness_medium" : "brightness_high", "Brightness", v,
                     false);
        }
    }
    Connections {
        target: Keyboard
        enabled: root.cfg.keyboard
        function onActiveChanged() {
            const l = Keyboard.layouts[Keyboard.activeIndex];
            root.pop("keyboard", "keyboard", Keyboard.active || (l ? l.layout : ""), -1, false);
        }
    }

    property real offsetScale: shown ? 0 : 1
    Behavior on offsetScale {
        NumberAnimation {
            duration: 420 * Theme.anim.k
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Theme.anim.expressiveSpatial
        }
    }
    JellyBody {
        id: jelly
        amount: 0.08
        running: panel.visible
        px: panel.x + panel.width / 2
        py: panel.y + panel.height / 2
    }

    readonly property Item panelItem: panel
    Item {
        id: panel
        width: root.w
        height: root.h
        visible: root.offsetScale < 1
        x: root.side ? root.width - root.edge - root.w + (root.w + 24) * root.offsetScale : (root.width - root.w) / 2
        y: root.side ? (root.height - root.h) / 2 : root.height - root.edge - root.h + (root.h + 24) * root.offsetScale

        Item {
            anchors.fill: parent
            opacity: 1 - root.offsetScale
            transform: Matrix4x4 {
                matrix: jelly.matrixAround(root.w / 2, root.h / 2)
            }

            // ── Bottom: [icon] label ───────── bar ───────── 42 ──
            Item {
                visible: !root.side
                anchors.fill: parent
                anchors.margins: 10

                Rectangle {
                    id: badge
                    width: 44
                    height: 44
                    anchors.verticalCenter: parent.verticalCenter
                    radius: 22
                    color: root.muted ? Colors.surfaceContainerHighest : Colors.primaryContainer
                    Icon {
                        anchors.centerIn: parent
                        name: root.icon
                        fill: 1
                        font.pixelSize: 22
                        color: root.muted ? Colors.textOnSurfaceVariant : Colors.textOnPrimaryContainer
                    }
                }
                Txt {
                    id: pct
                    visible: root.value >= 0
                    anchors {
                        right: parent.right
                        rightMargin: 8
                        verticalCenter: parent.verticalCenter
                    }
                    width: 40
                    horizontalAlignment: Text.AlignRight
                    text: Math.round(root.value * 100)
                    font.pixelSize: Theme.font.normal
                    font.weight: Font.DemiBold
                    font.features: {
                        "tnum": 1
                    }
                    color: root.muted ? Colors.textOnSurfaceVariant : Colors.textOnSurface
                }
                Txt {
                    visible: root.value < 0
                    anchors {
                        left: badge.right
                        leftMargin: 14
                        right: parent.right
                        verticalCenter: parent.verticalCenter
                    }
                    text: root.label
                    elide: Text.ElideRight
                    font.pixelSize: Theme.font.normal
                    font.weight: Font.DemiBold
                }
                Rectangle {
                    id: track
                    visible: root.value >= 0
                    anchors {
                        left: badge.right
                        leftMargin: 14
                        right: pct.left
                        rightMargin: 10
                        verticalCenter: parent.verticalCenter
                    }
                    height: 12
                    radius: 6
                    color: Colors.surfaceContainerHighest
                    Rectangle {
                        height: parent.height
                        radius: 6
                        width: Math.max(height, parent.width * Math.min(1, root.value / root.full))
                        color: root.fill
                        Behavior on width {
                            NumberAnimation {
                                duration: 160
                                easing.type: Easing.OutCubic
                            }
                        }
                        Behavior on color {
                            ColorAnimation {
                                duration: 160
                            }
                        }
                    }
                }
            }

            // ── Right side: a tall bar ───────────────────────────────────
            Item {
                visible: root.side
                anchors.fill: parent
                anchors.margins: 10

                Txt {
                    id: vpct
                    anchors.horizontalCenter: parent.horizontalCenter
                    anchors.top: parent.top
                    anchors.topMargin: 6
                    text: root.value >= 0 ? Math.round(root.value * 100) : ""
                    font.pixelSize: Theme.font.small
                    font.weight: Font.DemiBold
                    font.features: {
                        "tnum": 1
                    }
                }
                Rectangle {
                    anchors {
                        top: vpct.bottom
                        topMargin: 8
                        bottom: vbadge.top
                        bottomMargin: 10
                        horizontalCenter: parent.horizontalCenter
                    }
                    width: 12
                    radius: 6
                    color: Colors.surfaceContainerHighest
                    Rectangle {
                        anchors.bottom: parent.bottom
                        width: parent.width
                        radius: 6
                        height: root.value < 0 ? 0 : Math.max(width, parent.height * Math.min(1, root.value / root.full))
                        color: root.fill
                        Behavior on height {
                            NumberAnimation {
                                duration: 160
                                easing.type: Easing.OutCubic
                            }
                        }
                    }
                }
                Rectangle {
                    id: vbadge
                    anchors.bottom: parent.bottom
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: 44
                    height: 44
                    radius: 22
                    color: root.muted ? Colors.surfaceContainerHighest : Colors.primaryContainer
                    Icon {
                        anchors.centerIn: parent
                        name: root.icon
                        fill: 1
                        font.pixelSize: 22
                        color: root.muted ? Colors.textOnSurfaceVariant : Colors.textOnPrimaryContainer
                    }
                }
            }
        }
    }
}
