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

    readonly property var variants: [
        {
            key: "tonal-spot",
            name: "Tonal spot"
        },
        {
            key: "vibrant",
            name: "Vibrant"
        },
        {
            key: "expressive",
            name: "Expressive"
        },
        {
            key: "content",
            name: "Content"
        },
        {
            key: "fidelity",
            name: "Fidelity"
        },
        {
            key: "neutral",
            name: "Neutral"
        },
        {
            key: "monochrome",
            name: "Monochrome"
        },
        {
            key: "rainbow",
            name: "Rainbow"
        },
        {
            key: "fruit-salad",
            name: "Fruit salad"
        }
    ]
    readonly property var picked: Colors.candidates[Math.min(Config.colors.pick, Math.max(0, Colors.candidates.length - 1))] ?? null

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
                    TextInput {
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
        title: "Colour scheme"
        SettingRow {
            icon: "palette"
            title: "Scheme"
            subtitle: Config.colors.preset === "" ? "From the wallpaper (above)" :
                                                    "Ready-made: the wallpaper's colours are not used. Also >scheme in the launcher"
            Segmented {
                value: Config.colors.preset === "" ? "wall" : "preset"
                options: [
                    {
                        key: "wall",
                        name: "Wallpaper"
                    },
                    {
                        key: "preset",
                        name: "Ready-made"
                    }
                ]
                onPicked: k => Wallpaper.usePreset(k === "wall" ? "" : (Config.colors.preset || "catppuccin-mocha"), "")
            }
        }
        Flow {
            Layout.fillWidth: true
            visible: Config.colors.preset !== ""
            spacing: 10
            Repeater {
                model: Wallpaper.presets
                delegate: Rectangle {
                    id: chip
                    required property var modelData
                    readonly property bool on: Config.colors.preset === modelData.key
                    width: 170
                    height: 64
                    radius: 18
                    color: on ? Colors.secondaryContainer : Colors.surfaceContainerHigh
                    border.width: on ? 2 : 0
                    border.color: Colors.primary
                    Row {
                        anchors {
                            left: parent.left
                            leftMargin: 12
                            verticalCenter: parent.verticalCenter
                        }
                        spacing: 10
                        Row {
                            anchors.verticalCenter: parent.verticalCenter
                            spacing: -6
                            Repeater {
                                model: chip.modelData.preview
                                Rectangle {
                                    width: 18
                                    height: 18
                                    radius: 9
                                    color: modelData
                                    border.width: 1
                                    border.color: Qt.alpha(Colors.outline, 0.5)
                                }
                            }
                        }
                        Txt {
                            anchors.verticalCenter: parent.verticalCenter
                            width: 90
                            elide: Text.ElideRight
                            text: chip.modelData.name
                            font.weight: Font.DemiBold
                        }
                    }
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: Wallpaper.usePreset(chip.modelData.key, "")
                    }
                }
            }
        }
        Txt {
            visible: Config.colors.preset !== ""
            text: "Accent"
            color: Colors.textOnSurfaceVariant
            font.pixelSize: Theme.font.small
        }
        Flow {
            Layout.fillWidth: true
            visible: Config.colors.preset !== ""
            spacing: 8
            Repeater {
                model: (Wallpaper.presets.find(p => p.key === Config.colors.preset)?.accents) ?? []
                delegate: Rectangle {
                    required property var modelData
                    required property int index
                    readonly property bool on: (Config.colors.accent || "") === modelData.name || (Config.colors.accent === "" && index
                                                                                                   === 0)
                    width: 34
                    height: 34
                    radius: 17
                    color: modelData.color
                    border.width: on ? 3 : 0
                    border.color: Colors.textOnSurface
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: Config.colors.accent = parent.modelData.name
                    }
                }
            }
        }
    }

    Group {
        title: "Colours"
        SettingRow {
            icon: "palette"
            title: "Colours from the wallpaper"
            subtitle: "Off: a fixed violet scheme"
            clickable: true
            onClicked: Config.colors.fromWallpaper = !Config.colors.fromWallpaper
            Switch {
                checked: Config.colors.fromWallpaper
                onToggled: Config.colors.fromWallpaper = !Config.colors.fromWallpaper
            }
        }
        SettingRow {
            icon: "auto_awesome"
            title: "How the colour is chosen"
            subtitle: Config.colors.strategy === "vivid" ? "Vivid: the most colourful part, everywhere" : Config.colors.strategy
                                                           === "dominant" ? "Dominant: what covers the most of the picture" :
                                                                            "Auto: a black & white picture keeps neutral containers, its colour only as accent"
                                                                            + (Colors.scheme?.neutralBase ? " (this one)" : "")
            Segmented {
                value: Config.colors.strategy
                options: [
                    {
                        key: "auto",
                        name: "Auto"
                    },
                    {
                        key: "vivid",
                        name: "Vivid"
                    },
                    {
                        key: "dominant",
                        name: "Dominant"
                    }
                ]
                onPicked: k => Config.colors.strategy = k
            }
        }
        SettingRow {
            icon: "contrast"
            title: "Dark or light"
            subtitle: Config.colors.mode === "auto" ? "Auto: from how bright the wallpaper is (now " + (Colors.isDark ? "dark" : "light")
                                                      + ")" : "Always " + Config.colors.mode
            Segmented {
                value: Config.colors.mode
                options: [
                    {
                        key: "auto",
                        name: "Auto",
                        icon: "brightness_auto"
                    },
                    {
                        key: "dark",
                        name: "Dark",
                        icon: "dark_mode"
                    },
                    {
                        key: "light",
                        name: "Light",
                        icon: "light_mode"
                    }
                ]
                onPicked: k => Config.colors.mode = k
            }
        }
        SettingRow {
            enabled: Config.colors.fromWallpaper && Colors.candidates.length > 0
            icon: "colorize"
            title: "Wallpaper colour"
            subtitle: Colors.grey ? "This wallpaper is grey: a monochrome scheme" :
                                    "The colours it is made of, most fitting first. Pick the one to build on"
            extra: Flow {
                width: parent ? parent.width : 400
                spacing: 10
                Repeater {
                    model: Colors.candidates
                    Item {
                        id: cand
                        required property var modelData
                        required property int index
                        readonly property bool on: !Config.colors.source && Config.colors.pick === index
                        width: 76
                        height: 92
                        MaterialShape {
                            anchors.horizontalCenter: parent.horizontalCenter
                            width: 56
                            height: 56
                            implicitSize: 56
                            shape: cand.on ? MaterialShape.Cookie9Sided : MaterialShape.Circle
                            color: cand.modelData.previews?.[Config.colors.variant]?.[0] ?? cand.modelData.color
                            scale: candMouse.pressed ? 0.9 : cand.on ? 1.08 : 1
                            animationDuration: Theme.anim.island
                            animationEasing.type: Easing.OutBack
                            Behavior on scale {
                                Anim {
                                    type: "island"
                                }
                            }
                            Icon {
                                anchors.centerIn: parent
                                visible: cand.on
                                name: "check"
                                fill: 1
                                font.pixelSize: 22
                                color: "white"
                            }
                        }
                        Txt {
                            anchors {
                                horizontalCenter: parent.horizontalCenter
                                bottom: parent.bottom
                            }
                            text: cand.modelData.share + "%"
                            font.pixelSize: Theme.font.small
                            font.weight: cand.on ? Font.Bold : Font.Normal
                            color: cand.on ? Colors.primary : Colors.textOnSurfaceVariant
                        }
                        MouseArea {
                            id: candMouse
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                Config.colors.source = "";
                                Config.colors.pick = cand.index;
                            }
                        }
                    }
                }
            }
        }
        SettingRow {
            icon: "style"
            title: "Variant"
            subtitle: "How the colour is spread over the shell"
            extra: Flow {
                width: parent ? parent.width : 400
                spacing: 8
                Repeater {
                    model: page.variants
                    Rectangle {
                        id: varCard
                        required property var modelData
                        readonly property bool on: Config.colors.variant === modelData.key
                        readonly property var swatch: page.picked?.previews?.[modelData.key] ?? []
                        width: 128
                        height: 74
                        radius: on ? 14 : 20
                        color: on ? Colors.secondaryContainer : varMouse.containsMouse ? Colors.surfaceContainerHighest :
                                                                                         Colors.surfaceContainer

                        border.width: on ? 2 : 0
                        border.color: Colors.primary
                        scale: varMouse.pressed ? 0.95 : 1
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
                        Row {
                            anchors {
                                horizontalCenter: parent.horizontalCenter
                                top: parent.top
                                topMargin: 12
                            }
                            spacing: 4
                            Repeater {
                                model: varCard.swatch
                                Rectangle {
                                    required property var modelData
                                    width: 22
                                    height: 22
                                    radius: 11
                                    color: modelData
                                    border.width: 1
                                    border.color: Qt.alpha(Colors.outline, 0.4)
                                }
                            }
                        }
                        Txt {
                            anchors {
                                horizontalCenter: parent.horizontalCenter
                                bottom: parent.bottom
                                bottomMargin: 10
                            }
                            text: varCard.modelData.name
                            font.pixelSize: Theme.font.small
                            font.weight: varCard.on ? Font.Bold : Font.Medium
                            color: varCard.on ? Colors.textOnSecondaryContainer : Colors.textOnSurface
                        }
                        MouseArea {
                            id: varMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: Config.colors.variant = varCard.modelData.key
                        }
                    }
                }
            }
        }
        SliderSetting {
            icon: "tonality"
            title: "Contrast"
            subtitle: "More apart or closer together, keeping text readable"
            from: -1
            to: 1
            step: 0.1
            shownScale: 100
            unit: "%"
            value: Config.colors.contrast
            onMoved: v => Config.colors.contrast = v
            onDraggingChanged: if (page.host)
                                   page.host.dragging = dragging
        }
    }

    Group {
        title: "Your apps"
        note: "najm setup terminal · najm setup nvim put najm's configs in place"
        ToggleRow {
            icon: "palette"
            title: "Apps follow the colours"
            subtitle: "Kitty, Zed, Neovim, GTK apps and browsers (dark / light), Zen (on its next start)"
            checked: Config.colors.apps
            onToggled: Config.colors.apps = !Config.colors.apps
        }
        SettingRow {
            icon: "refresh"
            title: "Apply now"
            subtitle: "Write the current colours out again"
            clickable: true
            onClicked: Wallpaper.themeApps()
        }
    }
}
