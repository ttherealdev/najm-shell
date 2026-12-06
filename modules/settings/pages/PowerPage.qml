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

    function mins(m) {
        return m <= 0 ? "Never" : m < 60 ? m + " min" : (m / 60).toFixed(m % 60 ? 1 : 0) + " h";
    }

    Group {
        title: "Power"
        note: Power.profilesAvailable || !Power.profilesChecked ? "" :
                                                                  "Power profiles need power-profiles-daemon: services.power-profiles-daemon.enable = true; in your NixOS config, then rebuild"
        SettingRow {
            icon: Power.profile === "performance" ? "bolt" : Power.profile === "power-saver" ? "energy_savings_leaf" : "balance"
            title: "Power profile"
            subtitle: !Power.profilesAvailable ? "Not available" : Power.profile === "performance" ? "Fastest, uses the most power" :
                                                                                                     Power.profile === "power-saver"
                                                                                                     ? "Slower, quieter, saves power" :
                                                                                                       "Fast when needed, saves power when not"
            Segmented {
                enabled: Power.profilesAvailable
                opacity: enabled ? 1 : 0.4
                value: Power.profile
                options: [
                    {
                        key: "power-saver",
                        name: "Saver",
                        icon: "energy_savings_leaf"
                    },
                    {
                        key: "balanced",
                        name: "Balanced",
                        icon: "balance"
                    }
                ].concat(Power.hasPerformance || !Power.profilesAvailable ? [
                                                                                {
                                                                                    key: "performance",
                                                                                    name: "Performance",
                                                                                    icon: "bolt"
                                                                                }
                                                                            ] : [])
                onPicked: k => Power.setProfile(k)
            }
        }
        ToggleRow {
            icon: "coffee"
            title: "Caffeine"
            subtitle: Idle.caffeine ? "Staying awake: no lock, screen-off or sleep" : "The PC idles as set below"
            checked: Idle.caffeine
            onToggled: Idle.toggleCaffeine()
        }
        ToggleRow {
            icon: GameMode.icon
            title: "Game mode"
            subtitle: GameMode.enabled ? "Hyprland animations, blur, shadows and gaps off · wallpaper paused · instant replay off" :
                                         "Everything that costs frames gets out of the way"
            checked: GameMode.enabled
            onToggled: GameMode.toggle()
        }
    }

    Group {
        title: "When you're away"
        note: Idle.caffeine ? "Caffeine is on: none of this happens until you turn it off" :
                              "Apps playing video or games hold the PC awake by themselves"
        SliderSetting {
            icon: "lock_clock"
            title: "Lock after"
            subtitle: page.mins(Config.idle.lockAfter)
            from: 0
            to: 60
            step: 1
            unit: " min"
            value: Config.idle.lockAfter
            onMoved: v => Config.idle.lockAfter = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        SliderSetting {
            icon: "desktop_access_disabled"
            title: "Screen off after"
            subtitle: page.mins(Config.idle.screenOffAfter)
            from: 0
            to: 60
            step: 1
            unit: " min"
            value: Config.idle.screenOffAfter
            onMoved: v => Config.idle.screenOffAfter = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        SliderSetting {
            icon: "bedtime"
            title: "Sleep after"
            subtitle: page.mins(Config.idle.sleepAfter)
            from: 0
            to: 180
            step: 5
            unit: " min"
            value: Config.idle.sleepAfter
            onMoved: v => Config.idle.sleepAfter = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        ToggleRow {
            visible: Config.idle.sleepAfter > 0
            icon: "timer"
            title: "Warn before sleeping"
            subtitle: "A 30 second countdown; moving the mouse cancels it"
            checked: Config.idle.warn
            onToggled: Config.idle.warn = !Config.idle.warn
        }
        ToggleRow {
            icon: "lock"
            title: "Lock before sleeping"
            subtitle: "Also when the lid closes or something else suspends the PC"
            checked: Config.idle.lockBeforeSleep
            onToggled: Config.idle.lockBeforeSleep = !Config.idle.lockBeforeSleep
        }
    }

    Group {
        title: "Lock screen"
        note: "Checks your password with PAM · qs ipc call lock lock"
        SettingRow {
            icon: "preview"
            title: "Try it"
            subtitle: "Shows the lock screen without locking; Esc closes it"
            IconButton {
                icon: "visibility"
                kind: "tonal"
                onClicked: Lock.showPreview()
            }
            IconButton {
                icon: "lock"
                kind: "filled"
                onClicked: Lock.lock()
            }
        }
        ToggleRow {
            icon: "blur_on"
            title: "Blur the wallpaper"
            subtitle: "Off: your wallpaper, sharp"
            checked: Config.lock.blur
            onToggled: Config.lock.blur = !Config.lock.blur
        }
        SliderSetting {
            icon: "contrast"
            title: "Darken"
            from: 0
            to: 0.8
            step: 0.02
            shownScale: 100
            unit: " %"
            value: Config.lock.dim
            onMoved: v => Config.lock.dim = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        ToggleRow {
            icon: "interests"
            title: "Drifting shapes"
            subtitle: "Big slow shapes behind the clock"
            checked: Config.lock.shapes
            onToggled: Config.lock.shapes = !Config.lock.shapes
        }
    }

    Group {
        title: "On the lock screen"
        ToggleRow {
            icon: "schedule"
            title: "24-hour clock"
            checked: Config.lock.clock24
            onToggled: Config.lock.clock24 = !Config.lock.clock24
        }
        ToggleRow {
            icon: "timer_10"
            title: "Seconds"
            checked: Config.lock.seconds
            onToggled: Config.lock.seconds = !Config.lock.seconds
        }
        ToggleRow {
            icon: "calendar_today"
            title: "Date"
            checked: Config.lock.showDate
            onToggled: Config.lock.showDate = !Config.lock.showDate
        }
        ToggleRow {
            icon: "music_note"
            title: "What's playing"
            subtitle: "With previous, play / pause and next"
            checked: Config.lock.showMedia
            onToggled: Config.lock.showMedia = !Config.lock.showMedia
        }
        ToggleRow {
            icon: "power_settings_new"
            title: "Sleep, restart, shut down"
            subtitle: "Restart and shut down ask twice"
            checked: Config.lock.showPower
            onToggled: Config.lock.showPower = !Config.lock.showPower
        }
        ToggleRow {
            visible: Power.hasBattery
            icon: "battery_full"
            title: "Battery"
            checked: Config.lock.showBattery
            onToggled: Config.lock.showBattery = !Config.lock.showBattery
        }
        TextRow {
            icon: "waving_hand"
            title: "A line under your name"
            placeholder: "Welcome back"
            text: Config.lock.greeting
            onEdited: t => Config.lock.greeting = t
        }
    }
}
