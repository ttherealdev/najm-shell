import QtQuick
import QtQuick.Layouts
import ".."
import "../../../components"
import "../../../services"
import "../../../theme"

ColumnLayout {
    id: page
    property var host
    spacing: Theme.spacing.xl

    Group {
        title: "Take one now"
        note: "Keybinds: najm shot [region | window | screen | now]   ·   najm record [stop | pause | replay]"
        SettingRow {
            icon: "screenshot_region"
            title: "Screenshot"
            subtitle: "Region, window or the whole screen"
            IconButton {
                icon: "screenshot_region"
                kind: "tonal"
                onClicked: {
                    page.host?.close?.();
                    Qt.callLater(() => Capture.open("", false));
                }
            }
            IconButton {
                icon: "fullscreen"
                kind: "tonal"
                onClicked: {
                    page.host?.close?.();
                    Qt.callLater(() => Capture.now());
                }
            }
        }
        SettingRow {
            icon: "videocam"
            title: "Record the screen"
            subtitle: Capture.recording ? "Recording · " + Capture.clock + (Capture.paused ? " · paused" : "") :
                                          "Pick what to record, then a countdown"
            IconButton {
                visible: !Capture.recording
                icon: "fiber_manual_record"
                kind: "filled"
                onClicked: {
                    page.host?.close?.();
                    Qt.callLater(() => Capture.open("", true));
                }
            }
            IconButton {
                visible: Capture.recording
                icon: Capture.paused ? "play_arrow" : "pause"
                kind: "tonal"
                onClicked: Capture.pause()
            }
            IconButton {
                visible: Capture.recording
                icon: "stop"
                kind: "filled"
                onClicked: Capture.stop()
            }
        }
    }

    Group {
        title: "Screenshots"
        SettingRow {
            icon: "crop_free"
            title: "Starts in"
            Segmented {
                value: Config.shot.mode
                options: [
                    {
                        key: "region",
                        name: "Region",
                        icon: "screenshot_region"
                    },
                    {
                        key: "window",
                        name: "Window",
                        icon: "select_window"
                    },
                    {
                        key: "screen",
                        name: "Screen",
                        icon: "fullscreen"
                    }
                ]
                onPicked: k => Config.shot.mode = k
            }
        }
        ToggleRow {
            icon: "content_copy"
            title: "Copy to the clipboard"
            checked: Config.shot.copy
            onToggled: Config.shot.copy = !Config.shot.copy
        }
        ToggleRow {
            icon: "save"
            title: "Save a file"
            subtitle: Config.shot.dir || "Pictures/Screenshots"
            checked: Config.shot.save
            onToggled: Config.shot.save = !Config.shot.save
        }
        ToggleRow {
            icon: "edit"
            title: "Open the editor afterwards"
            subtitle: "swappy: arrows, text, blur, crop"
            checked: Config.shot.edit
            onToggled: Config.shot.edit = !Config.shot.edit
        }
        ToggleRow {
            icon: "ac_unit"
            title: "Freeze the screen while choosing"
            subtitle: "Menus and hovers stay put; off: the picture is taken live"
            checked: Config.shot.freeze
            onToggled: Config.shot.freeze = !Config.shot.freeze
        }
        ToggleRow {
            icon: "arrow_selector_tool"
            title: "Include the pointer"
            checked: Config.shot.cursor
            onToggled: Config.shot.cursor = !Config.shot.cursor
        }
        ToggleRow {
            icon: "zoom_in"
            title: "Magnifier"
            subtitle: "A loupe next to the pointer while you pick a region"
            checked: Config.shot.loupe
            onToggled: Config.shot.loupe = !Config.shot.loupe
        }
        SettingRow {
            icon: "aspect_ratio"
            title: "Region shape"
            subtitle: "Lock the box to an aspect ratio"
            Segmented {
                value: Config.shot.ratio
                options: ["free", "1:1", "4:3", "16:9", "9:16"].map(k => ({
                    key: k,
                    name: k === "free" ? "Free" : k
                }))
                onPicked: k => Config.shot.ratio = k
            }
        }
        SettingRow {
            icon: "timer"
            title: "Delay"
            subtitle: "Wait before taking it (a countdown shows)"
            Segmented {
                value: String(Config.shot.delay)
                options: [0, 3, 5, 10].map(n => ({
                    key: String(n),
                    name: n ? n + " s" : "None"
                }))
                onPicked: k => Config.shot.delay = Number(k)
            }
        }
        SettingRow {
            icon: "image"
            title: "Format"
            Segmented {
                value: Config.shot.format
                options: [
                    {
                        key: "png",
                        name: "PNG"
                    },
                    {
                        key: "jpg",
                        name: "JPG"
                    }
                ]
                onPicked: k => Config.shot.format = k
            }
        }
        SliderSetting {
            visible: Config.shot.format === "jpg"
            icon: "high_quality"
            title: "JPG quality"
            from: 40
            to: 100
            step: 1
            value: Config.shot.quality
            onMoved: v => Config.shot.quality = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        TextRow {
            icon: "folder"
            title: "Folder"
            placeholder: "~/Pictures/Screenshots"
            text: Config.shot.dir
            onEdited: t => Config.shot.dir = t
        }
    }

    Group {
        title: "Recording"
        note: "gpu-screen-recorder: encoded on the graphics card, so games keep their frame rate"
        ToggleRow {
            icon: "volume_up"
            title: "PC sound"
            checked: Config.record.desktop
            onToggled: Config.record.desktop = !Config.record.desktop
        }
        ToggleRow {
            icon: "mic"
            title: "Microphone"
            checked: Config.record.mic
            onToggled: Config.record.mic = !Config.record.mic
        }
        ToggleRow {
            icon: "arrow_selector_tool"
            title: "Show the pointer"
            checked: Config.record.cursor
            onToggled: Config.record.cursor = !Config.record.cursor
        }
        SettingRow {
            icon: "speed"
            title: "Frame rate"
            Segmented {
                value: String(Config.record.fps)
                options: [30, 60, 120, 144].map(n => ({
                    key: String(n),
                    name: n + ""
                }))
                onPicked: k => Config.record.fps = Number(k)
            }
        }
        SettingRow {
            icon: "high_quality"
            title: "Quality"
            subtitle: "Higher = bigger files"
            Segmented {
                value: Config.record.quality
                options: [
                    {
                        key: "medium",
                        name: "Medium"
                    },
                    {
                        key: "high",
                        name: "High"
                    },
                    {
                        key: "very_high",
                        name: "Very high"
                    },
                    {
                        key: "ultra",
                        name: "Ultra"
                    }
                ]
                onPicked: k => Config.record.quality = k
            }
        }
        SettingRow {
            icon: "movie"
            title: "Codec"
            subtitle: Config.record.codec === "h264" ? "Plays everywhere" : Config.record.codec === "hevc" ? "Smaller files, newer players" :
                                                                                                             "Smallest files, needs a recent GPU"
            Segmented {
                value: Config.record.codec
                options: [
                    {
                        key: "h264",
                        name: "H.264"
                    },
                    {
                        key: "hevc",
                        name: "HEVC"
                    },
                    {
                        key: "av1",
                        name: "AV1"
                    }
                ]
                onPicked: k => Config.record.codec = k
            }
        }
        SettingRow {
            icon: "video_file"
            title: "File type"
            subtitle: Config.record.container === "mkv" ? "Survives a crash mid-recording" : "Opens anywhere"
            Segmented {
                value: Config.record.container
                options: [
                    {
                        key: "mp4",
                        name: "MP4"
                    },
                    {
                        key: "mkv",
                        name: "MKV"
                    }
                ]
                onPicked: k => Config.record.container = k
            }
        }
        SettingRow {
            icon: "timer"
            title: "Countdown"
            Segmented {
                value: String(Config.record.countdown)
                options: [0, 3, 5].map(n => ({
                    key: String(n),
                    name: n ? n + " s" : "None"
                }))
                onPicked: k => Config.record.countdown = Number(k)
            }
        }
        ToggleRow {
            icon: "content_copy"
            title: "Copy the file when saved"
            subtitle: "Paste it straight into a chat"
            checked: Config.record.copy
            onToggled: Config.record.copy = !Config.record.copy
        }
        TextRow {
            icon: "folder"
            title: "Folder"
            placeholder: "~/Videos/Recordings"
            text: Config.record.dir
            onEdited: t => Config.record.dir = t
        }
    }

    Group {
        title: "Instant replay"
        note: "Keeps the last seconds of the screen in memory; save them when something happens (the replay icon in the bar, or record replay). Off in game mode."
        ToggleRow {
            icon: "replay"
            title: "Instant replay"
            subtitle: Capture.replayOn ? "Keeping the last " + Config.record.replaySecs + " s" : "Off"
            checked: Config.record.replay
            onToggled: Config.record.replay = !Config.record.replay
        }
        SliderSetting {
            icon: "history"
            title: "Keep"
            from: 10
            to: 300
            step: 5
            unit: " s"
            value: Config.record.replaySecs
            onMoved: v => Config.record.replaySecs = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
    }
}
