import QtQuick
import QtQuick.Layouts
import ".."
import "../../../components"
import "../../../theme"

ColumnLayout {
    property var host
    spacing: Theme.spacing.xl

    Group {
        title: "Speed"
        SettingRow {
            icon: "speed"
            title: "Pace"
            subtitle: "A quick pick; fine-tune below"
            Repeater {
                model: [
                    {
                        name: "Snappy",
                        v: 0.65
                    },
                    {
                        name: "Normal",
                        v: 1.0
                    },
                    {
                        name: "Relaxed",
                        v: 1.4
                    }
                ]
                Rectangle {
                    id: seg
                    required property var modelData
                    required property int index
                    readonly property bool on: Math.abs(Config.motion.speed - modelData.v) < 0.026
                    width: segTxt.implicitWidth + 28
                    height: 36
                    topLeftRadius: index === 0 || on ? 18 : 6
                    bottomLeftRadius: topLeftRadius
                    topRightRadius: index === 2 || on ? 18 : 6
                    bottomRightRadius: topRightRadius
                    color: on ? Colors.primary : segMouse.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainer
                    Behavior on topLeftRadius {
                        Anim {
                            type: "island"
                        }
                    }
                    Behavior on topRightRadius {
                        Anim {
                            type: "island"
                        }
                    }
                    Behavior on color {
                        ColorAnimation {
                            duration: Theme.anim.fast
                        }
                    }
                    Txt {
                        id: segTxt
                        anchors.centerIn: parent
                        text: seg.modelData.name
                        font.weight: seg.on ? Font.Bold : Font.Medium
                        color: seg.on ? Colors.textOnPrimary : Colors.textOnSurface
                    }
                    MouseArea {
                        id: segMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: Config.motion.speed = seg.modelData.v
                    }
                }
            }
        }
        SliderSetting {
            icon: "slow_motion_video"
            title: "Animation length"
            subtitle: "Every animation's duration × this"
            from: 0.5
            to: 1.6
            step: 0.05
            shownScale: 100
            unit: "%"
            value: Config.motion.speed
            onMoved: v => Config.motion.speed = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
    }

    Group {
        title: "Jelly"
        SliderSetting {
            icon: "bubble_chart"
            title: "Jelly"
            subtitle: "How much panels stretch with their speed and wobble as they land. 100% is caelestia's"
            from: 0
            to: 3
            step: 0.05
            shownScale: 100
            unit: "%"
            value: Config.motion.deform
            onMoved: v => Config.motion.deform = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
    }
}
