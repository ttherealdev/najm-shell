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

    Component.onCompleted: Regional.wanted++
    Component.onDestruction: Regional.wanted--
    property string query: ""
    property date now: new Date()
    Timer {
        interval: 1000
        running: true
        repeat: true
        onTriggered: page.now = new Date()
    }

    Group {
        title: "Time zone"
        note: Regional.error ? Regional.error : "A small terminal asks for your password · on NixOS, time.timeZone in your config wins"
        SettingRow {
            icon: "public"
            title: Regional.zone || "…"
            subtitle: "It's " + Qt.formatDateTime(page.now, Regional.timeFormat) + " here"
            extra: Rectangle {
                width: parent ? parent.width : 0
                implicitHeight: 40
                radius: 14
                color: Colors.surfaceContainerHighest
                TextInput {
                    anchors {
                        fill: parent
                        leftMargin: 14
                        rightMargin: 14
                    }
                    verticalAlignment: TextInput.AlignVCenter
                    color: Colors.textOnSurface
                    font.family: Theme.font.family
                    font.pixelSize: Theme.font.normal
                    clip: true
                    onTextChanged: page.query = text.toLowerCase().replace(/ /g, "_")
                    Txt {
                        anchors.verticalCenter: parent.verticalCenter
                        visible: !parent.text
                        text: "Find a city: Cairo, Riyadh, Berlin…"
                        color: Colors.textOnSurfaceVariant
                    }
                }
            }
        }
        Repeater {
            model: page.query.length > 1 ? Regional.zones.filter(z => z.toLowerCase().includes(page.query)).slice(0, 12) : []
            SettingRow {
                required property var modelData
                icon: modelData === Regional.zone ? "check_circle" : "schedule"
                title: modelData.split("/").pop().replace(/_/g, " ")
                subtitle: modelData
                clickable: true
                onClicked: Regional.setZone(modelData)
            }
        }
    }

    Group {
        title: "Weather"
        note: "From Open-Meteo: free, no account. Only the city name is sent, and only while this is on"
        ToggleRow {
            icon: "partly_cloudy_day"
            title: "Weather"
            subtitle: !Config.weather.enabled ? "Off" : Weather.ready ? Weather.temp + "  " + Weather.now.text + "  ·  " + Weather.data.place : Weather.loading ? "Reading the sky…" : (Weather.error || "Waiting…")
            checked: Config.weather.enabled
            onToggled: Config.weather.enabled = !Config.weather.enabled
        }
        TextRow {
            enabled: Config.weather.enabled
            icon: "location_on"
            title: "City"
            subtitle: Weather.auto ? "Automatic, from your time zone · type a city to change it" : "Clear it to go back to automatic"
            placeholder: Weather.guess ? "Auto · " + Weather.guess : "Auto"
            Component.onCompleted: Weather.wantGuess()
            text: Config.weather.city
            onEdited: t => Config.weather.city = t.trim()
        }
        SettingRow {
            enabled: Config.weather.enabled
            icon: "thermostat"
            title: "Units"
            Segmented {
                value: Config.weather.units
                options: [
                    {
                        key: "metric",
                        name: "°C · km/h",
                        icon: "public"
                    },
                    {
                        key: "imperial",
                        name: "°F · mph",
                        icon: "flag"
                    }
                ]
                onPicked: k => Config.weather.units = k
            }
        }
        ToggleRow {
            enabled: Config.weather.enabled
            icon: "schedule"
            title: "Next to the clock"
            subtitle: "Click it for the full forecast"
            checked: Config.weather.inBar
            onToggled: Config.weather.inBar = !Config.weather.inBar
        }
    }

    Group {
        title: "Clock"
        ToggleRow {
            icon: "schedule"
            title: "24-hour clock"
            subtitle: Qt.formatDateTime(page.now, Config.region.clock24 ? "HH:mm" : "h:mm AP")
            checked: Config.region.clock24
            onToggled: Config.region.clock24 = !Config.region.clock24
        }
        ToggleRow {
            icon: "timer"
            title: "Seconds"
            checked: Config.region.seconds
            onToggled: Config.region.seconds = !Config.region.seconds
        }
        ToggleRow {
            icon: "calendar_today"
            title: "Date next to the clock"
            checked: Config.region.showDate
            onToggled: Config.region.showDate = !Config.region.showDate
        }
        SettingRow {
            icon: "event"
            title: "Date"
            subtitle: Qt.formatDateTime(page.now, Config.region.dateFormat)
            enabled: Config.region.showDate
            extra: Item {
                width: parent ? parent.width : 0
                implicitHeight: chips_2.implicitHeight
                Flow {
                    id: chips_2
                    width: parent.width
                    spacing: 6
                    Repeater {
                        model: ["ddd d MMM", "dddd d MMMM", "d MMM", "dd/MM/yyyy", "MM/dd/yyyy", "yyyy-MM-dd", "ddd dd.MM"]
                        delegate: Rectangle {
                            required property var modelData
                            readonly property bool on: Config.region.dateFormat === modelData
                            width: dt.implicitWidth + 24
                            height: 34
                            radius: on ? 12 : 17
                            color: on ? Colors.primary : dm.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainer
                            Behavior on color {
                                ColorAnimation {
                                    duration: Theme.anim.fast
                                }
                            }
                            Behavior on radius {
                                Anim {
                                    type: "island"
                                }
                            }
                            Txt {
                                id: dt
                                anchors.centerIn: parent
                                text: Qt.formatDateTime(page.now, parent.modelData)
                                font.pixelSize: Theme.font.small
                                font.weight: Font.DemiBold
                                color: parent.on ? Colors.textOnPrimary : Colors.textOnSurface
                            }
                            MouseArea {
                                id: dm
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: Config.region.dateFormat = parent.modelData
                            }
                        }
                    }
                }
            }
        }
    }
}
