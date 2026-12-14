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

    readonly property var cfg: Config.night
    function drag(d) {
        if (page.host)
            page.host.dragging = d;
    }
    // Rough colour of a temperature, for the preview
    function warm(k) {
        const t = Math.max(0, Math.min(1, (6500 - k) / 4500));
        return Qt.rgba(1, 1 - t * 0.35, 1 - t * 0.75, 1);
    }

    // ── The day, as a strip: the warm hours glow ─────────────────────
    Rectangle {
        Layout.fillWidth: true
        implicitHeight: 170
        radius: Theme.radius.large
        color: Colors.surfaceContainer
        clip: true

        Column {
            anchors {
                left: parent.left
                right: parent.right
                top: parent.top
                margins: 22
            }
            spacing: 4
            Row {
                spacing: 10
                Icon {
                    name: Night.active ? "nightlight" : "light_mode"
                    fill: 1
                    font.pixelSize: 28
                    color: Night.active ? page.warm(Config.night.temperature) : Colors.primary
                    anchors.verticalCenter: parent.verticalCenter
                }
                Txt {
                    text: Night.label
                    font.pixelSize: 22
                    font.weight: Font.Bold
                    anchors.verticalCenter: parent.verticalCenter
                }
                Txt {
                    visible: Night.active
                    text: Night.temperature + " K"
                    font.pixelSize: Theme.font.normal
                    color: Colors.textOnSurfaceVariant
                    anchors.verticalCenter: parent.verticalCenter
                }
            }
        }

        Item {
            id: strip
            anchors {
                left: parent.left
                right: parent.right
                bottom: parent.bottom
                margins: 22
                bottomMargin: 34
            }
            height: 34
            readonly property real k: width / 1440
            Rectangle {
                anchors.fill: parent
                radius: 17
                color: Colors.surfaceContainerHighest
            }
            // Night: one or two spans (it usually wraps past midnight)
            Repeater {
                model: {
                    if (page.cfg.schedule === "always")
                        return [[0, 1440]];
                    const s = Night.startMin, e = Night.endMin;
                    if (s < 0 || e < 0)
                        return [];
                    return s < e ? [[s, e]] : [[s, 1440], [0, e]];
                }
                Rectangle {
                    required property var modelData
                    x: modelData[0] * strip.k
                    width: (modelData[1] - modelData[0]) * strip.k
                    opacity: page.cfg.enabled ? 1 : 0.3
                    height: strip.height
                    radius: 17
                    gradient: Gradient {
                        orientation: Gradient.Horizontal
                        GradientStop {
                            position: 0
                            color: Qt.alpha(page.warm(page.cfg.temperature), 0.55)
                        }
                        GradientStop {
                            position: 0.5
                            color: page.warm(page.cfg.temperature)
                        }
                        GradientStop {
                            position: 1
                            color: Qt.alpha(page.warm(page.cfg.temperature), 0.55)
                        }
                    }
                }
            }
            // Now
            Rectangle {
                x: Night.now * strip.k - 2
                y: -6
                width: 4
                height: strip.height + 12
                radius: 2
                color: Colors.primary
            }
            Repeater {
                model: [0, 6, 12, 18, 24]
                Txt {
                    required property int modelData
                    x: Math.min(strip.width - width, Math.max(0, modelData * 60 * strip.k - width / 2))
                    y: strip.height + 4
                    text: String(modelData % 24).padStart(2, "0") + ":00"
                    font.pixelSize: Theme.font.small - 1
                    color: Colors.textOnSurfaceVariant
                }
            }
        }
    }

    Group {
        title: "Night light"
        ToggleRow {
            icon: "nightlight"
            title: "Night light"
            subtitle: "Warmer colours in the evening, easier on the eyes and on sleep"
            checked: page.cfg.enabled
            onToggled: page.cfg.enabled = !page.cfg.enabled
        }
        SettingRow {
            visible: page.cfg.enabled && page.cfg.schedule !== "always"
            icon: Night.active ? "light_mode" : "dark_mode"
            title: Night.active ? "Turn off for now" : "Turn on now"
            subtitle: Night.active ? "Comes back by itself at " + Night.hhmm(Night.startMin) : "Until " + Night.hhmm(Night.endMin)
            clickable: true
            onClicked: Night.toggle()
        }
        SliderSetting {
            icon: "thermostat"
            title: "Warmth"
            subtitle: "Left is warmer and more orange. Hold the slider to see it on your screen"
            from: 2000
            to: 6000
            step: 100
            unit: " K"
            resetTo: 4000
            value: page.cfg.temperature
            onMoved: v => page.cfg.temperature = v
            onDraggingChanged: {
                page.drag(dragging);
                Night.preview = dragging && page.cfg.enabled;
            }
        }
    }

    Group {
        title: "When"
        SettingRow {
            icon: "schedule"
            title: "Schedule"
            subtitle: page.cfg.schedule === "sun" ? (Night.sunKnown ? "Sunset " + Night.today.sunset + " to sunrise " + Night.today.sunrise
                                                                      + " where you are" :
                                                                      "Needs the weather on to know your sunset; uses the hours below until then") :
                                                    page.cfg.schedule === "times" ? "From " + page.cfg.from + " to " + page.cfg.to :
                                                                                    "All the time"
            Segmented {
                value: page.cfg.schedule
                options: [
                    {
                        key: "sun",
                        name: "Sunset",
                        icon: "wb_twilight"
                    },
                    {
                        key: "times",
                        name: "Hours",
                        icon: "schedule"
                    },
                    {
                        key: "always",
                        name: "Always",
                        icon: "all_inclusive"
                    }
                ]
                onPicked: k => page.cfg.schedule = k
            }
        }
        TextRow {
            visible: page.cfg.schedule === "times" || (page.cfg.schedule === "sun" && !Night.sunKnown)
            icon: "bedtime"
            title: "From"
            subtitle: "24-hour, like 20:30"
            text: page.cfg.from
            placeholder: "20:00"
            onEdited: t => {
                if (Night.mins(t.trim()) >= 0)
                    page.cfg.from = t.trim();
            }
        }
        TextRow {
            visible: page.cfg.schedule === "times" || (page.cfg.schedule === "sun" && !Night.sunKnown)
            icon: "wb_sunny"
            title: "To"
            text: page.cfg.to
            placeholder: "07:00"
            onEdited: t => {
                if (Night.mins(t.trim()) >= 0)
                    page.cfg.to = t.trim();
            }
        }
        SliderSetting {
            visible: page.cfg.schedule !== "always"
            icon: "gradient"
            title: "Fade"
            subtitle: "How slowly it warms up and cools down at the edges"
            from: 0
            to: 120
            step: 5
            unit: " min"
            resetTo: 30
            value: page.cfg.fade
            onMoved: v => page.cfg.fade = v
            onDraggingChanged: page.drag(dragging)
        }
    }
}
