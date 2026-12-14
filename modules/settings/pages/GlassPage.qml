import QtQuick
import QtQuick.Layouts
import QtQuick.Effects
import ".."
import "../../../components"
import "../../../services"
import "../../../theme"

ColumnLayout {
    id: page
    property var host
    spacing: Theme.spacing.xl

    readonly property var c: Config.look
    Component.onCompleted: {
        Look.wanted++;
        Wallpaper.wanted++;
    }
    Component.onDestruction: {
        Look.wanted--;
        Wallpaper.wanted--;
    }
    property bool fine: false
    readonly property bool frosted: c.blur && c.shellBlur

    // ── Preview: a bar island and a window over your wallpaper ─────────────
    Rectangle {
        Layout.fillWidth: true
        implicitHeight: 220
        radius: Theme.radius.large
        color: Colors.surfaceContainer
        clip: true

        readonly property string pic: Wallpaper.isVideo ? (Wallpaper.list.find(w => w.path === Wallpaper.path)?.thumb ?? "") : Wallpaper.path
        Image {
            id: wall
            anchors.fill: parent
            source: parent.pic ? "file://" + parent.pic : ""
            sourceSize.width: 900
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            visible: false
        }
        MultiEffect {
            anchors.fill: parent
            source: wall
        }
        // Blurred copy, shown only inside the shapes
        MultiEffect {
            anchors.fill: parent
            source: wall
            blurEnabled: true
            blurMax: 64
            blur: Math.min(1, page.c.blurSize * page.c.blurPasses / 30)
            saturation: page.c.blurVibrancy * 0.6
            brightness: page.c.blurBrightness - 1
            contrast: page.c.blurContrast - 1
            maskEnabled: true
            maskSource: shapes
            visible: page.c.blur
        }
        Item {
            id: shapes
            anchors.fill: parent
            layer.enabled: true
            visible: false
            Rectangle {
                x: bar.x
                y: bar.y
                width: bar.width
                height: bar.height
                radius: bar.radius
                visible: page.frosted
            }
            Rectangle {
                x: win.x
                y: win.y
                width: win.width
                height: win.height
                radius: win.radius
                visible: page.c.activeOpacity < 1
            }
        }
        // The shell's glass
        Rectangle {
            id: bar
            x: 24
            y: 18
            width: parent.width - 48
            height: 40
            radius: Math.min(20, Config.bar.radius)
            color: Colors.barPanel
            Row {
                anchors.centerIn: parent
                spacing: 8
                Repeater {
                    model: 5
                    Rectangle {
                        required property int index
                        width: index === 0 ? 26 : 12
                        height: 12
                        radius: 6
                        color: index === 0 ? Colors.primary : Colors.outlineVariant
                    }
                }
            }
            Txt {
                anchors {
                    left: parent.left
                    leftMargin: 16
                    verticalCenter: parent.verticalCenter
                }
                text: Math.round(Config.frame.opacity * 100) + "% · " + (page.frosted ? "frosted" : "clear")
                font.pixelSize: Theme.font.small
                font.weight: Font.DemiBold
            }
        }
        // A window
        Rectangle {
            id: win
            x: parent.width * 0.3
            y: 76
            width: parent.width * 0.4
            height: 120
            radius: page.c.rounding
            color: Qt.alpha(Colors.surface, page.c.activeOpacity)
            border.width: page.c.border
            border.color: Colors.primary
            Txt {
                anchors.centerIn: parent
                text: "Window · " + Math.round(page.c.activeOpacity * 100) + "%"
                font.pixelSize: Theme.font.small
                color: Colors.textOnSurfaceVariant
            }
        }
    }

    Group {
        title: "The shell"
        note: "Bar, frame and every panel are one surface"
        SliderSetting {
            icon: "opacity"
            title: "Opacity"
            subtitle: Config.frame.opacity >= 0.99 && page.c.shellBlur ? "At 100 % there's nothing to see through, so blur can't show" :
                                                                         "Below 100 % the shell turns to glass"
            from: 0.3
            to: 1
            step: 0.01
            shownScale: 100
            unit: "%"
            resetTo: 1
            value: Config.frame.opacity
            onMoved: v => Config.frame.opacity = v
            onDraggingChanged: if (page.host)
                                   page.host.dragging = dragging
        }
        ToggleRow {
            icon: "blur_linear"
            title: "Frost what's behind it"
            subtitle: !page.c.blur && page.c.shellBlur ? "Turn Blur on below too" : "Windows and wallpaper blur behind the shell's glass"
            checked: page.c.shellBlur
            onToggled: Look.shellBlur(!page.c.shellBlur)
        }
        ToggleRow {
            visible: page.c.shellBlur
            icon: "filter_b_and_w"
            title: "Only the wallpaper"
            subtitle: "Blur the wallpaper behind the shell, not your windows (lighter on the GPU)"
            checked: page.c.shellXray
            onToggled: page.c.shellXray = !page.c.shellXray
        }
        SliderSetting {
            visible: page.c.shellBlur
            icon: "deblur"
            title: "Edge"
            subtitle: "Parts fainter than this aren't blurred: raise it if soft shadows get a blurry halo"
            from: 0
            to: 0.6
            step: 0.01
            shownScale: 100
            unit: "%"
            resetTo: 0.2
            value: page.c.shellIgnoreAlpha
            onMoved: v => page.c.shellIgnoreAlpha = v
            onDraggingChanged: if (page.host)
                                   page.host.dragging = dragging
        }
    }

    Group {
        title: "Windows"
        Knob {
            icon: "select_window"
            title: "Focused window"
            subtitle: "How solid the window you're using is"
            key: "activeOpacity"
            from: 0.3
            to: 1
            step: 0.01
            pctUnit: true
        }
        Knob {
            icon: "filter_none"
            title: "Other windows"
            key: "inactiveOpacity"
            from: 0.3
            to: 1
            step: 0.01
            pctUnit: true
        }
    }

    Group {
        title: "Blur"
        note: "One blur for everything: see-through windows, menus and the shell"
        ToggleRow {
            icon: "blur_on"
            title: "Blur"
            checked: page.c.blur
            onToggled: Look.set("blur", !page.c.blur)
        }
        Knob {
            visible: page.c.blur
            icon: "lens_blur"
            title: "Size"
            subtitle: "How far each pass reaches"
            key: "blurSize"
            from: 1
            to: 20
            step: 1
        }
        Knob {
            visible: page.c.blur
            icon: "layers"
            title: "Passes"
            subtitle: "Smoother, and heavier on the GPU"
            key: "blurPasses"
            from: 1
            to: 4
            step: 1
        }
        SettingRow {
            visible: page.c.blur
            icon: page.fine ? "expand_less" : "tune"
            title: "Fine-tune"
            subtitle: "Vibrancy, brightness, contrast, grain, x-ray, menus"
            clickable: true
            onClicked: page.fine = !page.fine
        }
        Knob {
            visible: page.c.blur && page.fine
            icon: "palette"
            title: "Vibrancy"
            subtitle: "Colours stay alive through the blur"
            key: "blurVibrancy"
            from: 0
            to: 1
            step: 0.01
            pctUnit: true
        }
        Knob {
            visible: page.c.blur && page.fine
            icon: "brightness_6"
            title: "Brightness"
            key: "blurBrightness"
            from: 0.5
            to: 1.5
            step: 0.01
            pctUnit: true
        }
        Knob {
            visible: page.c.blur && page.fine
            icon: "contrast"
            title: "Contrast"
            key: "blurContrast"
            from: 0.5
            to: 1.5
            step: 0.01
            pctUnit: true
        }
        Knob {
            visible: page.c.blur
            icon: "grain"
            title: "Grain"
            subtitle: page.c.activeOpacity >= 1 && page.c.inactiveOpacity >= 1
                      ? "Shows on the blur behind see-through windows: yours are solid" : "Film grain on the blur; a little hides banding"
            key: "blurNoise"
            from: 0
            to: 0.5
            step: 0.005
            pctUnit: true
        }
        ToggleRow {
            visible: page.c.blur && page.fine
            icon: "filter_b_and_w"
            title: "X-ray"
            subtitle: "Floating windows blur only the wallpaper (cheaper)"
            checked: page.c.blurXray
            onToggled: Look.set("blurXray", !page.c.blurXray)
        }
        ToggleRow {
            visible: page.c.blur && page.fine
            icon: "menu_open"
            title: "Blur menus and popups"
            checked: page.c.blurPopups
            onToggled: Look.set("blurPopups", !page.c.blurPopups)
        }
    }


    component Knob: SliderSetting {
        property string key
        property bool pctUnit: false
        shownScale: pctUnit ? 100 : 1
        unit: pctUnit ? " %" : ""
        value: page.c[key]
        onMoved: v => Look.set(key, v)
        onDraggingChanged: if (page.host)
                               page.host.dragging = dragging
    }
}
