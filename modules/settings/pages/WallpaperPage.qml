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

    Component.onCompleted: Wallpaper.wanted += 1
    Component.onDestruction: Wallpaper.wanted -= 1

    Group {
        title: "Wallpaper"
        SettingRow {
            icon: "wallpaper"
            title: "Current wallpaper"
            subtitle: Wallpaper.path ? Wallpaper.name(Wallpaper.path) + (Wallpaper.isVideo ? " · animated" : "") :
                                       "None yet: pick one below, or >wall in the launcher"

            IconButton {
                icon: "shuffle"
                kind: "tonal"
                size: 38
                iconSize: 19
                onClicked: Wallpaper.random()
            }
            IconButton {
                icon: "refresh"
                size: 38
                iconSize: 19
                onClicked: Wallpaper.refresh()
            }
            extra: Flow {
                width: parent ? parent.width : 400
                spacing: 8
                Repeater {
                    model: Wallpaper.list
                    Item {
                        id: tile
                        required property var modelData
                        readonly property bool current: modelData.path === Wallpaper.path
                        width: 132
                        height: 82
                        scale: tileMouse.pressed ? 0.94 : tileMouse.containsMouse ? 1.04 : 1
                        Behavior on scale {
                            Anim {
                                type: "island"
                            }
                        }
                        Rectangle {
                            anchors.fill: parent
                            anchors.margins: -3
                            radius: 15
                            color: "transparent"
                            border.width: 3
                            border.color: Colors.primary
                            opacity: tile.current ? 1 : 0
                            Behavior on opacity {
                                Anim {
                                    type: "fast"
                                }
                            }
                        }
                        Rectangle {
                            anchors.fill: parent
                            radius: 12
                            color: Colors.surfaceContainerHighest
                        }
                        Image {
                            id: tImg
                            anchors.fill: parent
                            source: tile.modelData.thumb ? "file://" + tile.modelData.thumb : ""
                            sourceSize: Qt.size(264, 164)
                            fillMode: Image.PreserveAspectCrop
                            asynchronous: true
                            cache: false
                            visible: false
                        }
                        MultiEffect {
                            anchors.fill: parent
                            source: tImg
                            visible: tImg.status === Image.Ready
                            maskEnabled: true
                            maskSource: tMask
                            maskThresholdMin: 0.5
                            maskSpreadAtMin: 1
                        }
                        Rectangle {
                            id: tMask
                            anchors.fill: parent
                            radius: 12
                            visible: false
                            layer.enabled: true
                        }
                        Rectangle {
                            visible: tile.modelData.kind === "video"
                            anchors {
                                left: parent.left
                                bottom: parent.bottom
                                margins: 6
                            }
                            width: 22
                            height: 22
                            radius: 11
                            color: Qt.alpha(Colors.surface, 0.8)
                            Icon {
                                anchors.centerIn: parent
                                name: "play_arrow"
                                fill: 1
                                font.pixelSize: 15
                                color: Colors.primary
                            }
                        }
                        MouseArea {
                            id: tileMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: Wallpaper.set(tile.modelData.path)
                        }
                    }
                }
                Txt {
                    visible: Wallpaper.list.length === 0
                    text: Wallpaper.listing ? "Looking through your folders… (the first time makes thumbnails)" :
                                              "No pictures or videos in your folders yet"
                    color: Colors.textOnSurfaceVariant
                }
            }
        }
        SettingRow {
            icon: "folder"
            title: "Folders"
            subtitle: "Where wallpapers come from (and two levels of folders inside)"
            extra: Column {
                width: parent ? parent.width : 400
                spacing: 8
                Flow {
                    width: parent.width
                    spacing: 6
                    Repeater {
                        model: Config.wallpaper.folders
                        Rectangle {
                            id: folderChip
                            required property var modelData
                            required property int index
                            width: fRow.implicitWidth + 20
                            height: 34
                            radius: 17
                            color: Colors.secondaryContainer
                            Row {
                                id: fRow
                                anchors.centerIn: parent
                                spacing: 6
                                Icon {
                                    anchors.verticalCenter: parent.verticalCenter
                                    name: "folder"
                                    fill: 1
                                    font.pixelSize: 16
                                    color: Colors.textOnSecondaryContainer
                                }
                                Txt {
                                    anchors.verticalCenter: parent.verticalCenter
                                    text: folderChip.modelData
                                    font.pixelSize: Theme.font.small
                                    color: Colors.textOnSecondaryContainer
                                }
                                Icon {
                                    anchors.verticalCenter: parent.verticalCenter
                                    name: "close"
                                    font.pixelSize: 16
                                    color: Colors.textOnSecondaryContainer
                                    MouseArea {
                                        anchors.fill: parent
                                        anchors.margins: -4
                                        cursorShape: Qt.PointingHandCursor
                                        onClicked: {
                                            const f = Config.wallpaper.folders.slice();
                                            f.splice(folderChip.index, 1);
                                            Config.wallpaper.folders = f;
                                            Wallpaper.refresh();
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                Rectangle {
                    width: Math.min(parent.width, 420)
                    height: 38
                    radius: 19
                    color: Colors.surfaceContainer
                    border.width: newFolder.activeFocus ? 2 : 0
                    border.color: Colors.primary
                    Input {
                        id: newFolder
                        anchors {
                            left: parent.left
                            leftMargin: 16
                            right: addFolder.left
                            rightMargin: 8
                            verticalCenter: parent.verticalCenter
                        }
                        color: Colors.textOnSurface
                        font.family: Theme.font.family
                        font.pixelSize: Theme.font.normal
                        clip: true
                        Txt {
                            visible: !newFolder.text
                            text: "Add a folder, e.g. ~/Videos/Wallpapers"
                            color: Colors.textOnSurfaceVariant
                            opacity: 0.7
                        }
                        onAccepted: addFolder.add()
                    }
                    IconButton {
                        id: addFolder
                        anchors {
                            right: parent.right
                            rightMargin: 3
                            verticalCenter: parent.verticalCenter
                        }
                        size: 32
                        iconSize: 18
                        icon: "add"
                        kind: "tonal"
                        function add() {
                            const t = newFolder.text.trim();
                            if (!t || Config.wallpaper.folders.includes(t))
                                return;
                            Config.wallpaper.folders = Config.wallpaper.folders.concat([t]);
                            newFolder.text = "";
                            Wallpaper.refresh();
                        }
                        onClicked: add()
                    }
                }
            }
        }
    }

    Group {
        title: "Animated wallpapers"
        SettingRow {
            icon: "movie"
            title: "Play animated wallpapers"
            subtitle: "Off: a video wallpaper stays still on its frame"
            clickable: true
            onClicked: Config.wallpaper.animated = !Config.wallpaper.animated
            Switch {
                checked: Config.wallpaper.animated
                onToggled: Config.wallpaper.animated = !Config.wallpaper.animated
            }
        }
        SettingRow {
            enabled: Config.wallpaper.animated
            icon: "battery_saver"
            title: "Pause on battery"
            subtitle: Wallpaper.onBattery ? "On battery now: paused" : "Saves power: it plays again when you plug in"
            clickable: true
            onClicked: Config.wallpaper.pauseOnBattery = !Config.wallpaper.pauseOnBattery
            Switch {
                checked: Config.wallpaper.pauseOnBattery
                onToggled: Config.wallpaper.pauseOnBattery = !Config.wallpaper.pauseOnBattery
            }
        }
        SettingRow {
            icon: "fit_screen"
            title: "Fit"
            subtitle: "Fill crops to the screen; fit shows it whole"
            Segmented {
                value: Config.wallpaper.fit
                options: [
                    {
                        key: "fill",
                        name: "Fill"
                    },
                    {
                        key: "fit",
                        name: "Fit"
                    },
                    {
                        key: "center",
                        name: "Center"
                    }
                ]
                onPicked: k => Config.wallpaper.fit = k
            }
        }
    }

    Group {
        title: "Transition"
        SettingRow {
            id: trRow
            icon: "animation"
            title: "When the wallpaper changes"
            subtitle: Config.wallpaper.transition === "random" ? "A different one of the 49 every time" : "Now: " + trRow.pretty(
                                                                                                          Config.wallpaper.transition)
            readonly property var families: [
                {
                    name: "Studio",
                    list: ["photo-cutout", "slat-turn", "crop-relay", "sunlit-arcade", "paper-heart"]
                },
                {
                    name: "Fade",
                    list: ["fade", "crossfade", "fadecolor", "static-fade", "soft-warp-fade", "colour-distance", "overexposure", "chromatic-bloom",
                        "perlin", "burn"]
                },
                {
                    name: "Wipe",
                    list: ["iris", "skwd-iris", "circle-crop", "blinds", "directional", "directional-scaled", "directional-wipe",
                        "polka-dots-curtain", "polar-function", "crazy-parametric", "edge-transition", "randomsquares", "crosshatch",
                        "puzzle-right"]
                },
                {
                    name: "Warp",
                    list: ["ripple", "liquid-ripple", "wave-warp", "heat-melt", "plasma-flow", "ink-splash", "inkwell-drop", "smoke",
                        "zoom-blur-pull", "flyeye", "crosswarp", "morph", "bounce"]
                },
                {
                    name: "Break up",
                    list: ["glitch", "skwd-glitch", "glitch-displace", "parametric-glitch", "pixelate", "pixelfade-wave", "voronoi-shatter",
                        "mosaic-tumble"]
                }
            ]
            readonly property var ownSet: ["fade", "ripple", "burn", "glitch", "iris", "blinds"]
            function pretty(k) {
                const t = k.replace(/^skwd-/, "").split("-").map(w => w[0].toUpperCase() + w.slice(1)).join(" ");
                return k.startsWith("skwd-") ? t + " II" : t;
            }
            extra: Column {
                width: parent ? parent.width : 400
                spacing: 12
                Rectangle {
                    readonly property bool on: Config.wallpaper.transition === "random"
                    width: rRow.implicitWidth + 28
                    height: 40
                    radius: on ? 12 : 20
                    color: on ? Colors.primary : rMouse.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainer
                    Row {
                        id: rRow
                        anchors.centerIn: parent
                        spacing: 6
                        Icon {
                            anchors.verticalCenter: parent.verticalCenter
                            name: "shuffle"
                            font.pixelSize: 18
                            color: parent.parent.on ? Colors.textOnPrimary : Colors.textOnSurface
                        }
                        Txt {
                            anchors.verticalCenter: parent.verticalCenter
                            text: "Random · all 49"
                            font.weight: Font.Bold
                            color: parent.parent.on ? Colors.textOnPrimary : Colors.textOnSurface
                        }
                    }
                    MouseArea {
                        id: rMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: Config.wallpaper.transition = "random"
                    }
                }
                Repeater {
                    model: trRow.families
                    Column {
                        id: fam
                        required property var modelData
                        width: parent.width
                        spacing: 6
                        Txt {
                            text: fam.modelData.name
                            font.pixelSize: Theme.font.small
                            font.weight: Font.DemiBold
                            color: Colors.textOnSurfaceVariant
                        }
                        Flow {
                            width: parent.width
                            spacing: 6
                            Repeater {
                                model: fam.modelData.list
                                Rectangle {
                                    id: tchip
                                    required property var modelData
                                    readonly property bool on: Config.wallpaper.transition === modelData
                                    width: tLbl.implicitWidth + (star.visible ? 40 : 24)
                                    height: 34
                                    radius: on ? 10 : 17
                                    color: on ? Colors.primary : tMouse.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainer
                                    Behavior on radius {
                                        Anim {
                                            type: "fast"
                                        }
                                    }
                                    Icon {
                                        id: star
                                        visible: trRow.ownSet.includes(tchip.modelData)
                                        x: 10
                                        anchors.verticalCenter: parent.verticalCenter
                                        name: "star"
                                        fill: 1
                                        font.pixelSize: 13
                                        color: tchip.on ? Colors.textOnPrimary : Colors.primary
                                    }
                                    Txt {
                                        id: tLbl
                                        anchors.verticalCenter: parent.verticalCenter
                                        x: star.visible ? 28 : 12
                                        text: trRow.pretty(tchip.modelData)
                                        font.pixelSize: Theme.font.small
                                        font.weight: tchip.on ? Font.Bold : Font.Medium
                                        color: tchip.on ? Colors.textOnPrimary : Colors.textOnSurface
                                    }
                                    MouseArea {
                                        id: tMouse
                                        anchors.fill: parent
                                        hoverEnabled: true
                                        cursorShape: Qt.PointingHandCursor
                                        onClicked: Config.wallpaper.transition = tchip.modelData
                                    }
                                }
                            }
                        }
                    }
                }
                Txt {
                    width: parent.width
                    wrapMode: Text.WordWrap
                    text: "★ najm's own, using your accent colour and starting where you picked. The rest are ported from skwd-wall / skwd-paper (MIT)."
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                }
            }
        }
        SliderSetting {
            visible: Config.wallpaper.transition !== "fade"
            icon: "timer"
            title: "Length"
            subtitle: "How long the change takes"
            from: 0.4
            to: 3
            step: 0.1
            decimals: 1
            unit: " s"
            resetTo: 1.6
            value: Config.wallpaper.transitionMs / 1000
            onMoved: v => Config.wallpaper.transitionMs = Math.round(v * 1000)
            onDraggingChanged: if (page.host)
                                   page.host.dragging = dragging
        }
        SettingRow {
            icon: "dashboard"
            title: "Picker layout"
            subtitle: "How Super+W lays out your wallpapers"
            Segmented {
                value: Config.wallpaper.pickerLayout
                options: [
                    {
                        key: "editorial",
                        name: "Editorial"
                    },
                    {
                        key: "uniform",
                        name: "Grid"
                    },
                    {
                        key: "brick",
                        name: "Brick"
                    }
                ]
                onPicked: k => Config.wallpaper.pickerLayout = k
            }
        }
    }

    Group {
        title: "Change by itself"
        SettingRow {
            icon: "autorenew"
            title: "New wallpaper every"
            subtitle: Config.wallpaper.rotate > 0 ? "From your folders" + (Config.wallpaper.shuffle ? ", in random order" : ", in order")
                                                    + (GameMode.enabled ? " (paused in game mode)" : "") : "Off: the wallpaper stays"
            Segmented {
                value: String(Config.wallpaper.rotate)
                options: [
                    {
                        key: "0",
                        name: "Off"
                    },
                    {
                        key: "15",
                        name: "15 min"
                    },
                    {
                        key: "30",
                        name: "30 min"
                    },
                    {
                        key: "60",
                        name: "1 h"
                    },
                    {
                        key: "180",
                        name: "3 h"
                    }
                ]
                onPicked: k => Config.wallpaper.rotate = Number(k)
            }
        }
        ToggleRow {
            visible: Config.wallpaper.rotate > 0
            icon: "shuffle"
            title: "Random order"
            subtitle: "Off: one after another, by name"
            checked: Config.wallpaper.shuffle
            onToggled: Config.wallpaper.shuffle = !Config.wallpaper.shuffle
        }
        SettingRow {
            icon: "palette"
            title: "Colours"
            subtitle: Config.colors.perWall ? "Each wallpaper keeps its own colours" + (Wallpaper.remembered > 0 ? " (" + Wallpaper.remembered
                                                                                                                  + " remembered)" : "") :
                                              "One set of colours for every wallpaper"
            clickable: true
            onClicked: if (page.host)
                           page.host.openSub(page.host.pages.findIndex(p => p.key === "colours"))
            Icon {
                name: "chevron_right"
                font.pixelSize: 22
                color: Colors.textOnSurfaceVariant
            }
        }
    }
}
