import QtQuick
import QtQuick.Layouts
import QtQuick.Effects
import M3Shapes
import ".."
import "../../../components"
import "../../../services"
import "../../../theme"

ColumnLayout {
    id: page
    property var host
    spacing: Theme.spacing.xl

    readonly property var c: Config.look
    Component.onCompleted: Look.wanted++
    Component.onDestruction: Look.wanted--
    function pct(v) {
        return Math.round(v * 100) + "%";
    }
    property bool fine: false

    Rectangle {
        Layout.fillWidth: true
        implicitHeight: 300
        radius: Theme.radius.large
        color: Colors.surfaceContainer
        clip: true

        Item {
            id: stage
            anchors {
                fill: parent
                margins: 14
            }

            Rectangle {
                id: desk
                anchors.fill: parent
                radius: 18
                clip: true
                color: Colors.surfaceContainerHighest
                Image {
                    id: wall
                    anchors.fill: parent
                    fillMode: Image.PreserveAspectCrop
                    source: Wallpaper.path && !Wallpaper.isVideo ? "file://" + Wallpaper.path : ""
                    sourceSize.width: 800
                    asynchronous: true
                }

                Rectangle {
                    anchors.fill: parent
                    visible: wall.status !== Image.Ready
                    gradient: Gradient {
                        GradientStop {
                            position: 0
                            color: Colors.primaryContainer
                        }
                        GradientStop {
                            position: 1
                            color: Colors.tertiaryContainer
                        }
                    }
                }

                readonly property real k: 0.4
                readonly property real outer: page.c.gapsOut * k + 4
                readonly property real inner: page.c.gapsIn * k
                readonly property real barH: 16

                Rectangle {
                    x: 6
                    y: 5
                    width: parent.width - 12
                    height: desk.barH
                    radius: 8
                    color: Colors.barPanel
                    Row {
                        anchors {
                            left: parent.left
                            leftMargin: 8
                            verticalCenter: parent.verticalCenter
                        }
                        spacing: 4
                        Repeater {
                            model: 4
                            Rectangle {
                                width: index === 1 ? 14 : 6
                                height: 6
                                radius: 3
                                color: index === 1 ? Colors.primary : Colors.outline
                            }
                        }
                    }
                    Rectangle {
                        anchors.centerIn: parent
                        width: 40
                        height: 6
                        radius: 3
                        color: Colors.outline
                    }
                }

                Repeater {
                    model: 2
                    delegate: Item {
                        id: w
                        required property int index
                        readonly property bool focused: index === 0
                        readonly property real winTop: desk.barH + 8 + desk.outer
                        readonly property real full: desk.width - desk.outer * 2 - desk.inner
                        x: desk.outer + (focused ? 0 : full * 0.55 + desk.inner)
                        y: winTop
                        width: focused ? full * 0.55 : full * 0.45
                        height: desk.height - winTop - desk.outer
                        Behavior on x {
                            Anim {
                                type: "fast"
                            }
                        }
                        Behavior on y {
                            Anim {
                                type: "fast"
                            }
                        }
                        Behavior on width {
                            Anim {
                                type: "fast"
                            }
                        }
                        Behavior on height {
                            Anim {
                                type: "fast"
                            }
                        }

                        RectangularShadow {
                            anchors.fill: win
                            visible: page.c.shadow
                            radius: win.radius
                            blur: page.c.shadowRange * 0.9
                            spread: 0
                            color: Qt.rgba(0, 0, 0, 0.35 + page.c.shadowPower * 0.04)
                            offset: Qt.vector2d(0, 2)
                        }
                        Rectangle {
                            id: win
                            anchors.fill: parent
                            radius: page.c.rounding * desk.k * 1.4 * (page.c.roundingPower > 2 ? 1.1 : 1)
                            color: Qt.alpha(Colors.surface, w.focused ? page.c.activeOpacity : page.c.inactiveOpacity)
                            border.width: Math.max(0, page.c.border)
                            border.color: w.focused ? Colors.primary : Qt.alpha(Colors.outline, 0.4)
                            Behavior on radius {
                                Anim {
                                    type: "fast"
                                }
                            }

                            Column {
                                anchors {
                                    left: parent.left
                                    right: parent.right
                                    top: parent.top
                                    margins: 10
                                }
                                spacing: 6
                                Row {
                                    spacing: 4
                                    Repeater {
                                        model: 3
                                        Rectangle {
                                            width: 6
                                            height: 6
                                            radius: 3
                                            color: [Colors.error, Colors.tertiary, Colors.primary][index]
                                        }
                                    }
                                }
                                Repeater {
                                    model: 5
                                    Rectangle {
                                        width: parent.width * [0.8, 0.55, 0.7, 0.4, 0.6][index]
                                        height: 5
                                        radius: 2.5
                                        color: Qt.alpha(Colors.textOnSurface, 0.25)
                                    }
                                }
                            }

                            Rectangle {
                                anchors.fill: parent
                                radius: parent.radius
                                color: "black"
                                opacity: !w.focused && page.c.dimInactive ? page.c.dimStrength : 0
                                Behavior on opacity {
                                    Anim {
                                        type: "fast"
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Rectangle {
                anchors {
                    right: parent.right
                    bottom: parent.bottom
                    margins: 10
                }
                width: tag.implicitWidth + 20
                height: 28
                radius: 14
                color: Qt.alpha(Colors.surface, 0.85)
                Txt {
                    id: tag
                    anchors.centerIn: parent
                    font.pixelSize: Theme.font.small
                    font.weight: Font.DemiBold
                    text: page.c.managed ? "Live · najm sets these" : "Live · from your Hyprland config"
                }
            }
        }
    }

    Group {
        title: "Presets"
        note: "One click; fine-tune below"
        Flow {
            Layout.fillWidth: true
            Layout.preferredWidth: 1
            spacing: 8
            Repeater {
                model: ["crisp", "soft", "glass", "minimal", "fast"]
                delegate: Rectangle {
                    id: pr
                    required property string modelData
                    readonly property var p: Look.presets[modelData]
                    width: 182
                    height: 76
                    radius: prm.containsMouse ? 26 : 20
                    color: prm.containsMouse ? Colors.secondaryContainer : Colors.surfaceContainerHigh
                    scale: prm.pressed ? 0.96 : 1
                    Behavior on radius {
                        Anim {
                            type: "island"
                        }
                    }
                    Behavior on color {
                        ColorAnimation {
                            duration: Theme.anim.fast
                        }
                    }
                    Behavior on scale {
                        Anim {
                            type: "fast"
                        }
                    }
                    RowLayout {
                        anchors {
                            fill: parent
                            margins: 12
                        }
                        spacing: 10
                        MaterialShape {
                            implicitSize: 40
                            shape: prm.containsMouse ? MaterialShape.Cookie9Sided : MaterialShape.Circle
                            color: prm.containsMouse ? Colors.primary : Colors.primaryContainer
                            rotation: prm.containsMouse ? 40 : 0
                            animationDuration: Theme.anim.island
                            Behavior on rotation {
                                Anim {
                                    type: "island"
                                }
                            }
                            Icon {
                                anchors.centerIn: parent
                                rotation: -parent.rotation
                                name: pr.p.icon
                                fill: 1
                                font.pixelSize: 20
                                color: prm.containsMouse ? Colors.textOnPrimary : Colors.textOnPrimaryContainer
                            }
                        }
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 1
                            Txt {
                                text: pr.p.label
                                font.weight: Font.Bold
                            }
                            Txt {
                                Layout.fillWidth: true
                                text: pr.p.note
                                font.pixelSize: 11
                                color: Colors.textOnSurfaceVariant
                                wrapMode: Text.Wrap
                                maximumLineCount: 2
                                elide: Text.ElideRight
                            }
                        }
                    }
                    MouseArea {
                        id: prm
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: Look.apply(pr.modelData)
                    }
                }
            }
        }
    }

    Group {
        title: "Windows"
        Knob {
            icon: "rounded_corner"
            title: "Corners"
            key: "rounding"
            from: 0
            to: 30
            step: 1
            unit: " px"
        }
        Knob {
            icon: "interests"
            title: "Corner smoothness"
            subtitle: page.c.rounding < 14 ? "Shows from about 15 px corners: yours are " + page.c.rounding + " px" :
                                             "2 is a circle; higher flows in gently, like a squircle"

            key: "roundingPower"
            from: 1
            to: 10
            step: 0.5
        }
        Knob {
            icon: "border_style"
            title: "Border"
            key: "border"
            from: 0
            to: 6
            step: 1
            unit: " px"
        }
        Knob {
            icon: "space_bar"
            title: "Gaps between windows"
            key: "gapsIn"
            from: 0
            to: 30
            step: 1
            unit: " px"
        }
        Knob {
            icon: "fit_screen"
            title: "Gaps at the edges"
            subtitle: "With two or more windows"
            key: "gapsOut"
            from: 0
            to: 60
            step: 1
            unit: " px"
        }
        Knob {
            icon: "crop_free"
            title: "Gaps with one window"
            subtitle: "A window alone on its workspace (the usual case)"
            key: "singleGaps"
            from: 0
            to: 80
            step: 1
            unit: " px"
        }
        ToggleRow {
            icon: "gradient"
            title: "Dim other windows"
            subtitle: "The one you use stands out"
            checked: page.c.dimInactive
            onToggled: Look.set("dimInactive", !page.c.dimInactive)
        }
        Knob {
            visible: page.c.dimInactive
            icon: "contrast"
            title: "Dim strength"
            key: "dimStrength"
            from: 0.05
            to: 0.7
            step: 0.01
            pctUnit: true
        }
    }

    Group {
        title: "Shadow"
        ToggleRow {
            icon: "ev_shadow"
            title: "Window shadow"
            checked: page.c.shadow
            onToggled: Look.set("shadow", !page.c.shadow)
        }
        Knob {
            visible: page.c.shadow
            icon: "blur_circular"
            title: "Size"
            key: "shadowRange"
            from: 1
            to: 60
            step: 1
            unit: " px"
        }
        Knob {
            visible: page.c.shadow
            icon: "opacity"
            title: "Falloff"
            subtitle: "Higher fades out faster"
            key: "shadowPower"
            from: 1
            to: 4
            step: 1
        }
    }

    Group {
        SettingRow {
            icon: "settings_backup_restore"
            title: "Use my Hyprland config"
            subtitle: page.c.managed ? "Hand these back to najm/vars.lua and your hypr.lua" :
                                       "Your config decides now; move anything above to take over"
            enabled: page.c.managed
            clickable: page.c.managed
            onClicked: Look.reset()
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
