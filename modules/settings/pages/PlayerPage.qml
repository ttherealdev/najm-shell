import QtQuick
import QtQuick.Layouts
import ".."
import "../../../components"
import "../../../theme"

ColumnLayout {
    property var host
    spacing: Theme.spacing.xl

    Group {
        title: "Opening"
        SettingRow {
            icon: "back_hand"
            title: "Open on hover"
            subtitle: "Rest the pointer on the left edge. Off: click or drag the edge"
            clickable: true
            onClicked: Config.player.hoverOpen = !Config.player.hoverOpen
            Switch {
                checked: Config.player.hoverOpen
                onToggled: Config.player.hoverOpen = !Config.player.hoverOpen
            }
        }
        SliderSetting {
            enabled: Config.player.hoverOpen
            icon: "timer"
            title: "Hover delay"
            subtitle: "Longer = brushing past the edge does nothing"
            from: 0
            to: 800
            step: 10
            unit: " ms"
            value: Config.player.hoverDelay
            onMoved: v => Config.player.hoverDelay = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
    }

    Group {
        title: "Feel"
        SettingRow {
            icon: "panorama"
            title: "Drifting cover"
            subtitle: "The cover moves slowly while music plays"
            clickable: true
            onClicked: Config.player.drift = !Config.player.drift
            Switch {
                checked: Config.player.drift
                onToggled: Config.player.drift = !Config.player.drift
            }
        }
    }
}
