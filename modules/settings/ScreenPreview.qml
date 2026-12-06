import QtQuick
import QtQuick.Effects
import Quickshell
import "../../components"
import "../../theme"
import "../.."

Item {
    id: root
    property string part: ""

    readonly property real sw: Quickshell.screens[0]?.width ?? 1920
    readonly property real sh: Quickshell.screens[0]?.height ?? 1080
    implicitHeight: width * sh / sw

    readonly property int t: Theme.frame.size
    readonly property int usableTop: Theme.reserveTop

    property real pulse: 0
    SequentialAnimation on pulse {
        running: root.part !== "" && root.visible
        loops: Animation.Infinite
        NumberAnimation {
            to: 1
            duration: 700
            easing.type: Easing.InOutSine
        }
        NumberAnimation {
            to: 0.25
            duration: 700
            easing.type: Easing.InOutSine
        }
        onRunningChanged: if (!running)
                              root.pulse = 0
    }

    Item {
        id: world
        width: root.sw
        height: root.sh
        visible: false

        Rectangle {
            anchors.fill: parent
            gradient: Gradient {
                orientation: Gradient.Horizontal
                GradientStop {
                    position: 0
                    color: Colors.primaryContainer
                }
                GradientStop {
                    position: 1
                    color: Colors.tertiaryContainer
                }
            }
        }
        Rectangle {
            x: parent.width * 0.55
            y: parent.height * 0.35
            width: parent.height * 0.9
            height: width
            radius: width / 2
            color: Colors.primary
            opacity: 0.18
        }

        readonly property int gap: 12
        Rectangle {
            x: root.t + world.gap
            y: root.usableTop + world.gap
            width: (root.sw - root.t * 2 - world.gap * 3) * 0.58
            height: root.sh - root.usableTop - root.t - world.gap * 2
            radius: 14
            color: Colors.surfaceContainerHighest
            Column {
                x: 40
                y: 40
                spacing: 22
                Repeater {
                    model: [0.7, 0.45, 0.6, 0.3, 0.52]
                    Rectangle {
                        required property real modelData
                        width: 900 * modelData
                        height: 22
                        radius: 11
                        color: Colors.outlineVariant
                    }
                }
            }
        }
        Rectangle {
            x: root.t + world.gap * 2 + (root.sw - root.t * 2 - world.gap * 3) * 0.58
            y: root.usableTop + world.gap
            width: (root.sw - root.t * 2 - world.gap * 3) * 0.42
            height: root.sh - root.usableTop - root.t - world.gap * 2
            radius: 14
            color: Colors.secondaryContainer
        }

        ShellSurface {
            id: shell
            anchors.fill: parent
            enabled: false
            drawer.demo: root.part === "player" || root.part === "motion"
            launcher.demo: root.part === "launcher"
            bar.workspace: 2
            bar.occupied: [1, 2, 4]
            bar.appName: "Ghostty"
            bar.windowTitle: "~/.config/quickshell"
            bar.unread: 3
            bar.volume: 64
            bar.battery: 87
            bar.btConnected: true
        }

        LiquidSurface {
            shadow: false
            anchors.fill: parent
            visible: root.part === "frame" || root.part === "bar"
            opacity: root.pulse * 0.55
            color: Colors.primary
            frame: root.part === "frame" ? Qt.vector4d(root.t, Theme.bar.style === "band" ? root.t + Theme.bar.height : root.t, root.t,
                                                       root.t) : Qt.vector4d(0, 0, 0, 0)
            shapes: root.part === "bar" ? [
                                              {
                                                  x: 0,
                                                  y: root.t + Theme.bar.lift,
                                                  w: root.sw,
                                                  h: Theme.bar.height,
                                                  melt: false,
                                                  color: Colors.primary
                                              }
                                          ] : []
        }
    }

    MultiEffect {
        anchors.fill: parent
        source: ShaderEffectSource {
            sourceItem: world
            sourceRect: Qt.rect(0, 0, root.sw, root.sh)
            textureSize: Qt.size(root.width * 2, root.height * 2)
        }
        maskEnabled: true
        maskSource: roundMask
        maskThresholdMin: 0.5
        maskSpreadAtMin: 1
    }
    Rectangle {
        id: roundMask
        anchors.fill: parent
        radius: 18
        visible: false
        layer.enabled: true
    }
}
