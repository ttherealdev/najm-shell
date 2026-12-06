import QtQuick
import QtQuick.Layouts
import Quickshell.Services.Pipewire
import ".."
import "../../../components"
import "../../../services"
import "../../../theme"

ColumnLayout {
    id: page
    property var host
    spacing: Theme.spacing.xl

    PwObjectTracker {
        objects: Audio.sinks.concat(Audio.sources, Audio.streams)
    }

    Group {
        title: "Output"
        SliderSetting {
            icon: Audio.icon
            title: Audio.nameOf(Audio.sink)
            subtitle: Audio.muted ? "Muted" : ""
            from: 0
            to: Config.sound.maxVolume / 100
            step: 0.01
            shownScale: 100
            unit: " %"
            value: Audio.volume
            onMoved: v => Audio.setVolume(v)
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        ToggleRow {
            icon: "volume_off"
            title: "Mute"
            checked: Audio.muted
            onToggled: Audio.toggleMute()
        }
        Repeater {
            model: Audio.sinks
            SettingRow {
                id: outRow
                required property var modelData
                icon: Audio.iconOf(modelData)
                title: Audio.nameOf(modelData)
                subtitle: modelData === Audio.sink ? "Playing here" : "Click to play here"
                clickable: modelData !== Audio.sink
                onClicked: Audio.useSink(modelData)
                Icon {
                    anchors.verticalCenter: parent.verticalCenter
                    visible: outRow.modelData === Audio.sink
                    name: "check_circle"
                    fill: 1
                    color: Colors.primary
                    font.pixelSize: 22
                }
            }
        }
    }

    Group {
        title: "Microphone"
        note: Audio.hasMic ? "" : "No microphone found"
        SliderSetting {
            visible: Audio.hasMic
            icon: Audio.micMuted ? "mic_off" : "mic"
            title: Audio.nameOf(Audio.source)
            from: 0
            to: 1
            step: 0.01
            shownScale: 100
            unit: " %"
            value: Audio.micVolume
            onMoved: v => Audio.setMicVolume(v)
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        ToggleRow {
            visible: Audio.hasMic
            icon: "mic_off"
            title: "Mute the microphone"
            checked: Audio.micMuted
            onToggled: Audio.toggleMic()
        }
        Repeater {
            model: Audio.sources
            SettingRow {
                required property var modelData
                icon: "mic"
                title: Audio.nameOf(modelData)
                subtitle: modelData === Audio.source ? "In use" : "Click to use"
                clickable: modelData !== Audio.source
                onClicked: Audio.useSource(modelData)
            }
        }
    }

    Group {
        title: "Apps"
        note: Audio.streams.length ? "" : "Nothing is playing sound"
        Repeater {
            model: Audio.streams
            SliderSetting {
                required property var modelData
                icon: modelData.audio?.muted ? "volume_off" : "graphic_eq"
                title: modelData.properties?.["application.name"] || Audio.nameOf(modelData)
                subtitle: modelData.properties?.["media.name"] ?? ""
                from: 0
                to: 1
                step: 0.01
                shownScale: 100
                unit: " %"
                value: modelData.audio?.volume ?? 0
                onMoved: v => {
                    if (modelData.audio)
                        modelData.audio.volume = v;
                }
                onDraggingChanged: if (host)
                                       host.dragging = dragging
            }
        }
    }

    Group {
        title: "Volume in the bar"
        SliderSetting {
            icon: "volume_up"
            title: "Loudest"
            subtitle: Config.sound.maxVolume > 100 ? "Over-amplified: may distort" : "Sliders and scrolling stop here"
            from: 100
            to: 150
            step: 5
            unit: " %"
            value: Config.sound.maxVolume
            onMoved: v => Config.sound.maxVolume = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        SliderSetting {
            icon: "swap_vert"
            title: "Scroll step"
            subtitle: "Scrolling on the volume icon"
            from: 1
            to: 20
            step: 1
            unit: " %"
            value: Config.sound.scrollStep
            onMoved: v => Config.sound.scrollStep = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
    }
}
