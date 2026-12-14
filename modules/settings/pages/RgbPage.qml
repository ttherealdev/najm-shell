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

    Component.onCompleted: Rgb.wanted += 1
    Component.onDestruction: Rgb.wanted -= 1

    readonly property var allKeys: {
        const out = [];
        for (const d of Rgb.devices)
            for (const z of d.zones)
                if (z.leds > 0)
                    out.push(z.key);
        return out;
    }
    function drag(d) {
        if (page.host)
            page.host.dragging = d;
    }

    Rectangle {
        Layout.fillWidth: true
        implicitHeight: 150
        radius: Theme.radius.large
        color: "#07070a"
        clip: true
        Row {
            id: strip
            anchors.centerIn: parent
            anchors.verticalCenterOffset: -12
            spacing: Math.max(4, (parent.width - 64 - Rgb.sample.length * 22) / Math.max(1, Rgb.sample.length - 1))
            Repeater {
                model: Rgb.sample
                Item {
                    required property var modelData
                    width: 22
                    height: 22
                    Rectangle {
                        anchors.centerIn: parent
                        width: 64
                        height: 64
                        radius: 32
                        color: parent.modelData
                        opacity: Config.rgb.enabled ? 0.16 : 0.05
                    }
                    Rectangle {
                        anchors.centerIn: parent
                        width: 40
                        height: 40
                        radius: 20
                        color: parent.modelData
                        opacity: Config.rgb.enabled ? 0.28 : 0.08
                    }
                    Rectangle {
                        anchors.fill: parent
                        radius: 11
                        color: parent.modelData
                        opacity: Config.rgb.enabled ? 1 : 0.35
                        Behavior on color {
                            ColorAnimation {
                                duration: 300
                            }
                        }
                    }
                }
            }
        }
        Txt {
            anchors {
                horizontalCenter: parent.horizontalCenter
                bottom: parent.bottom
                bottomMargin: 14
            }
            text: !Config.rgb.enabled ? "Off: your lights keep what OpenRGB set" : Rgb.error ? Rgb.error : "Live: changes with every wallpaper"
            font.pixelSize: Theme.font.small
            color: Rgb.error && Config.rgb.enabled ? Colors.error : "#b8b8c0"
        }
    }

    Group {
        title: "RGB lighting"
        ToggleRow {
            icon: "lightbulb"
            title: "Lights follow the wallpaper"
            subtitle: Rgb.reachable ? "Through OpenRGB · " + page.allKeys.length + " zone" + (page.allKeys.length === 1 ? "" : "s")
                                      + " found" : "OpenRGB's server isn't answering: start OpenRGB with its SDK server on"
            checked: Config.rgb.enabled
            onToggled: Config.rgb.enabled = !Config.rgb.enabled
        }
        SettingRow {
            enabled: Config.rgb.enabled
            icon: "refresh"
            title: "Paint now"
            subtitle: "Send the colours to the lights again, and look for devices"
            clickable: true
            onClicked: {
                Rgb.refresh();
                Rgb.apply();
            }
        }
    }

    Group {
        title: "Colours"
        SettingRow {
            icon: "palette"
            title: "From"
            subtitle: Config.rgb.source === "wallpaper" ? "The colours the wallpaper is made of, at full LED brightness" : Config.rgb.source
                                                          === "scheme" ? "Your scheme's primary, tertiary and secondary" : Config.rgb.source
                                                                         === "accent" ? "Just the accent colour" : "Colours you pick"
            Segmented {
                value: Config.rgb.source
                options: [
                    {
                        key: "wallpaper",
                        name: "Wallpaper",
                        icon: "wallpaper"
                    },
                    {
                        key: "scheme",
                        name: "Scheme",
                        icon: "palette"
                    },
                    {
                        key: "accent",
                        name: "Accent",
                        icon: "circle"
                    },
                    {
                        key: "custom",
                        name: "Mine",
                        icon: "colorize"
                    }
                ]
                onPicked: k => Config.rgb.source = k
            }
            extra: Row {
                spacing: 8
                Repeater {
                    model: Rgb.stops
                    Rectangle {
                        required property var modelData
                        width: 30
                        height: 30
                        radius: 15
                        color: modelData
                        border.width: 2
                        border.color: Colors.surfaceContainerHigh
                    }
                }
                Txt {
                    anchors.verticalCenter: parent.verticalCenter
                    text: "  the colours the gradient flows through"
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                }
            }
        }
        SettingRow {
            visible: Config.rgb.source === "custom"
            icon: "colorize"
            title: "Your colours"
            subtitle: "Up to 8, in order along the LEDs. Press Enter after typing a #rrggbb"
            extra: Flow {
                width: parent ? parent.width : 400
                spacing: 8
                Repeater {
                    model: Config.rgb.custom ?? []
                    Rectangle {
                        id: stop
                        required property var modelData
                        required property int index
                        width: 150
                        height: 40
                        radius: 20
                        color: Colors.surfaceContainerHighest
                        border.width: hexField.activeFocus ? 2 : 0
                        border.color: Colors.primary
                        Rectangle {
                            x: 6
                            anchors.verticalCenter: parent.verticalCenter
                            width: 28
                            height: 28
                            radius: 14
                            color: stop.modelData
                        }
                        Input {
                            id: hexField
                            anchors {
                                left: parent.left
                                leftMargin: 42
                                right: rm.left
                                verticalCenter: parent.verticalCenter
                            }
                            text: stop.modelData
                            color: Colors.textOnSurface
                            font.pixelSize: Theme.font.normal
                            selectByMouse: true
                            maximumLength: 7
                            onEditingFinished: {
                                const t = text.trim().replace(/^([0-9a-fA-F]{6})$/, "#$1").toLowerCase();
                                if (!/^#[0-9a-f]{6}$/.test(t)) {
                                    text = stop.modelData;
                                    return;
                                }
                                const l = Config.rgb.custom.slice();
                                l[stop.index] = t;
                                Config.rgb.custom = l;
                            }
                        }
                        IconButton {
                            id: rm
                            anchors {
                                right: parent.right
                                rightMargin: 4
                                verticalCenter: parent.verticalCenter
                            }
                            visible: (Config.rgb.custom?.length ?? 0) > 1
                            icon: "close"
                            size: 28
                            iconSize: 15
                            onClicked: {
                                const l = Config.rgb.custom.slice();
                                l.splice(stop.index, 1);
                                Config.rgb.custom = l;
                            }
                        }
                    }
                }
                IconButton {
                    visible: (Config.rgb.custom?.length ?? 0) < 8
                    icon: "add"
                    kind: "tonal"
                    size: 40
                    iconSize: 20
                    onClicked: Config.rgb.custom = (Config.rgb.custom ?? []).concat([String(Colors.primary).slice(0, 7)])
                }
            }
        }
        ToggleRow {
            visible: Config.rgb.source === "wallpaper"
            icon: "gradient"
            title: "Flow around the colour wheel"
            subtitle: "Sorts the wallpaper's colours by hue so the LEDs sweep through the spectrum between them"
            checked: Config.rgb.sortHue
            onToggled: Config.rgb.sortHue = !Config.rgb.sortHue
        }
    }

    Group {
        title: "Look"
        SettingRow {
            icon: "linear_scale"
            title: "Style"
            subtitle: Config.rgb.style === "gradient" ? "One smooth blend from end to end" : Config.rgb.style === "mirror" ?
                                                                                           "Blends to the middle and back, symmetric" :
                                                                                           Config.rgb.style === "stripes" ?
                                                                                           "Blocks of each colour, no blending" :
                                                                                           "Every LED the same colour"
            Segmented {
                value: Config.rgb.style
                options: [
                    {
                        key: "gradient",
                        name: "Gradient"
                    },
                    {
                        key: "mirror",
                        name: "Mirror"
                    },
                    {
                        key: "stripes",
                        name: "Stripes"
                    },
                    {
                        key: "solid",
                        name: "Solid"
                    }
                ]
                onPicked: k => Config.rgb.style = k
            }
        }
        ToggleRow {
            icon: "swap_horiz"
            title: "Reverse"
            subtitle: "Start the gradient from the other end of the strip"
            checked: Config.rgb.reverse
            onToggled: Config.rgb.reverse = !Config.rgb.reverse
        }
        SliderSetting {
            icon: "brightness_6"
            title: "Brightness"
            subtitle: "How bright the LEDs shine"
            from: 0.05
            to: 1
            step: 0.05
            shownScale: 100
            unit: "%"
            resetTo: 1
            value: Config.rgb.brightness
            onMoved: v => Config.rgb.brightness = v
            onDraggingChanged: page.drag(dragging)
        }
        SliderSetting {
            icon: "water_drop"
            title: "Vividness"
            subtitle: "Least saturation for each colour, so pale wallpapers still glow (grey stays white)"
            from: 0
            to: 1
            step: 0.05
            shownScale: 100
            unit: "%"
            resetTo: 0.75
            value: Config.rgb.vivid
            onMoved: v => Config.rgb.vivid = v
            onDraggingChanged: page.drag(dragging)
        }
        SliderSetting {
            icon: "rotate_right"
            title: "Hue"
            subtitle: "Turn every colour around the colour wheel"
            from: -180
            to: 180
            step: 5
            unit: "°"
            resetTo: 0
            value: Config.rgb.hue
            onMoved: v => Config.rgb.hue = v
            onDraggingChanged: page.drag(dragging)
        }
    }

    Group {
        title: "Zones"
        note: "Each zone gets the whole gradient over its own LEDs"
        Repeater {
            model: Rgb.devices
            ColumnLayout {
                id: dev
                required property var modelData
                Layout.fillWidth: true
                spacing: 3
                Repeater {
                    model: dev.modelData.zones
                    SettingRow {
                        id: zrow
                        required property var modelData
                        readonly property bool usable: modelData.leds > 0
                        readonly property bool on: usable && Rgb.zoneOn(modelData.key)
                        enabled: usable
                        icon: modelData.leds > 1 ? "linear_scale" : "lightbulb"
                        title: modelData.name
                        subtitle: dev.modelData.name + " · " + (usable ? modelData.leds + " LED" + (modelData.leds === 1 ? "" : "s") :
                                                                         "no LEDs: set its size in OpenRGB first")
                        clickable: usable
                        onClicked: Rgb.toggleZone(modelData.key, page.allKeys)
                        Switch {
                            enabled: zrow.usable
                            checked: zrow.on
                            onToggled: Rgb.toggleZone(zrow.modelData.key, page.allKeys)
                        }
                        extra: Flow {
                            visible: zrow.usable
                            width: parent ? parent.width : 400
                            spacing: 6
                            Repeater {
                                model: Rgb.zones[zrow.modelData.key] ?? []
                                Rectangle {
                                    required property var modelData
                                    width: 20
                                    height: 20
                                    radius: 10
                                    color: modelData
                                    opacity: zrow.on && Config.rgb.enabled ? 1 : 0.3
                                }
                            }
                        }
                    }
                }
            }
        }
        SettingRow {
            visible: Rgb.devices.length === 0
            icon: "info"
            title: Rgb.reachable ? "No RGB devices" : "Can't reach OpenRGB"
            subtitle: Rgb.reachable ? "OpenRGB is running but found nothing to light" :
                                      "NixOS: services.hardware.openrgb.enable = true · elsewhere: run openrgb --server"
        }
    }

    Group {
        title: "Connection"
        TextRow {
            icon: "lan"
            title: "OpenRGB server"
            subtitle: "Address of its SDK server; empty means this computer"
            text: Config.rgb.address
            placeholder: "127.0.0.1:6742"
            onEdited: t => {
                Config.rgb.address = t.trim();
                Rgb.refresh();
            }
        }
    }
}
