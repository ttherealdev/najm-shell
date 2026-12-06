import QtQuick
import QtQuick.Layouts
import ".."
import "../../../components"
import "../../../theme"

ColumnLayout {
    property var host
    spacing: Theme.spacing.xl

    Group {
        title: "Style"
        SettingRow {
            icon: "dashboard"
            title: "Frame and bar style"
            subtitle: "How the bar sits on the frame around your screen"
            extra: StylePicker {
                width: parent ? parent.width : 400
                value: Theme.bar.style
                onPicked: s => Config.bar.style = s
            }
        }
    }

    Group {
        title: "Frame"
        SettingRow {
            icon: "crop_free"
            title: "Frame around the screen"
            subtitle: "A border of shell colour on every side; windows sit inside it"
            clickable: true
            onClicked: Config.frame.enabled = !Config.frame.enabled
            Switch {
                checked: Config.frame.enabled
                onToggled: Config.frame.enabled = !Config.frame.enabled
            }
        }
        SliderSetting {
            enabled: Config.frame.enabled
            icon: "border_outer"
            title: "Thickness"
            subtitle: "The gap between the screen edge and your windows"
            from: 2
            to: 40
            unit: " px"
            value: Config.frame.size
            onMoved: v => Config.frame.size = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        SliderSetting {
            enabled: Config.frame.enabled
            icon: "rounded_corner"
            title: "Inner corners"
            subtitle: "How round the corners of the window area are"
            from: 0
            to: 48
            unit: " px"
            value: Config.frame.radius
            onMoved: v => Config.frame.radius = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
    }

    Group {
        title: "Surface"
        SliderSetting {
            icon: "water_drop"
            title: "Melt"
            subtitle: "How far islands and the player melt into the frame, like liquid"
            from: 0
            to: 36
            unit: " px"
            value: Config.bar.flare
            onMoved: v => Config.bar.flare = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        SliderSetting {
            icon: "opacity"
            title: "Opacity"
            subtitle: "Frame and bar; below 100% the wallpaper shows through"
            from: 0.4
            to: 1
            step: 0.01
            shownScale: 100
            unit: "%"
            value: Config.frame.opacity
            onMoved: v => Config.frame.opacity = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
    }
}
