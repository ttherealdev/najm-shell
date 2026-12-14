import QtQuick
import QtQuick.Layouts
import M3Shapes
import ".."
import "../../../components"
import "../../../services"
import "../../../theme"

ColumnLayout {
    id: page
    property var host
    spacing: Theme.spacing.xl

    readonly property string source: Config.colors.preset !== "" ? "preset" : Config.colors.source !== "" ? "custom" : "wall"
    readonly property var picked: Colors.candidates[Math.min(Config.colors.pick, Math.max(0, Colors.candidates.length - 1))] ?? null
    readonly property var variants: [
        {
            key: "tonal-spot",
            name: "Tonal spot",
            note: "Calm, balanced"
        },
        {
            key: "vibrant",
            name: "Vibrant",
            note: "Punchy colour"
        },
        {
            key: "expressive",
            name: "Expressive",
            note: "Playful hues"
        },
        {
            key: "content",
            name: "Content",
            note: "Close to the picture"
        },
        {
            key: "fidelity",
            name: "Fidelity",
            note: "True to the colour"
        },
        {
            key: "neutral",
            name: "Neutral",
            note: "Barely tinted"
        },
        {
            key: "monochrome",
            name: "Monochrome",
            note: "Black and white"
        },
        {
            key: "rainbow",
            name: "Rainbow",
            note: "Wide hue spread"
        },
        {
            key: "fruit-salad",
            name: "Fruit salad",
            note: "Bold contrasts"
        }
    ]
    readonly property var hues: ["#e53935", "#f4511e", "#fb8c00", "#fdd835", "#7cb342", "#43a047", "#00897b", "#00acc1", "#039be5",
        "#1e88e5", "#3949ab", "#5e35b1", "#8e24aa", "#d81b60", "#6d4c41", "#546e7a"]

    function drag(d) {
        if (page.host)
            page.host.dragging = d;
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: Theme.spacing.lg
        Rectangle {
            Layout.fillWidth: true
            implicitHeight: 92
            radius: Theme.radius.large
            color: Colors.surfaceContainerHigh
            Row {
                anchors {
                    left: parent.left
                    leftMargin: 20
                    verticalCenter: parent.verticalCenter
                }
                spacing: -10
                Repeater {
                    model: [Colors.primary, Colors.secondary, Colors.tertiary, Colors.primaryContainer, Colors.secondaryContainer,
                        Colors.surfaceContainerHighest]
                    Rectangle {
                        required property var modelData
                        required property int index
                        width: 46
                        height: 46
                        radius: 23
                        color: modelData
                        border.width: 3
                        border.color: Colors.surfaceContainerHigh
                        z: 10 - index
                    }
                }
            }
            Column {
                anchors {
                    right: parent.right
                    rightMargin: 20
                    verticalCenter: parent.verticalCenter
                }
                spacing: 2
                Txt {
                    anchors.right: parent.right
                    text: page.source === "preset" ? (Wallpaper.presets.find(p => p.key === Config.colors.preset)?.name ?? "Ready-made") :
                                                     page.source === "custom" ? "Your colour " + Config.colors.source : "From the wallpaper"
                    font.pixelSize: Theme.font.large
                    font.weight: Font.DemiBold
                }
                Txt {
                    anchors.right: parent.right
                    text: (Colors.isDark ? "Dark" : "Light") + (page.source === "preset" ? "" : " · " + (page.variants.find(v => v.key
                                                                                                                          === Config.colors.variant)?.name
                                                                                                         ?? "")) + (Config.colors.perWall
                                                                                                                    && Wallpaper.path ? (
                                                                                                                                            Wallpaper.ownColours ?
                                                                                                                                            " · this wallpaper's own" :
                                                                                                                                            " · your default") :
                                                                                                                    "")
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                }
            }
        }
    }

    Group {
        title: "Where the colours come from"
        SettingRow {
            icon: "palette"
            title: "Source"
            subtitle: page.source === "wall" ? "Built from a colour in the wallpaper" : page.source === "custom" ?
                                                                                         "Built from one colour you choose" :
                                                                                         "A hand-made scheme; the wallpaper is not used"
            Segmented {
                value: page.source
                options: [
                    {
                        key: "wall",
                        name: "Wallpaper",
                        icon: "wallpaper"
                    },
                    {
                        key: "custom",
                        name: "Colour",
                        icon: "colorize"
                    },
                    {
                        key: "preset",
                        name: "Ready-made",
                        icon: "style"
                    }
                ]
                onPicked: k => {
                    if (k === "wall") {
                        Config.colors.preset = "";
                        Config.colors.source = "";
                        Config.colors.fromWallpaper = true;
                    } else if (k === "custom") {
                        Config.colors.preset = "";
                        Config.colors.source = Config.colors.source || String(Colors.source);
                    } else {
                        Wallpaper.usePreset(Config.colors.preset || "catppuccin-mocha", "");
                    }
                }
            }
        }

        SettingRow {
            visible: page.source === "wall"
            enabled: Colors.candidates.length > 0
            icon: "colorize"
            title: "Wallpaper colour"
            subtitle: Colors.grey ? "This wallpaper is grey, so the scheme is monochrome" :
                                    "What the picture is made of, best fitting first, with how much of it each covers"
            extra: Flow {
                width: parent ? parent.width : 400
                spacing: 12
                Repeater {
                    model: Colors.candidates
                    Item {
                        id: cand
                        required property var modelData
                        required property int index
                        readonly property bool on: Config.colors.pick === index
                        width: 64
                        height: 84
                        MaterialShape {
                            anchors.horizontalCenter: parent.horizontalCenter
                            width: 52
                            height: 52
                            implicitSize: 52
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
                                color: Colors.textOnPrimary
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
                            onClicked: Config.colors.pick = cand.index
                        }
                    }
                }
            }
        }
        SettingRow {
            visible: page.source === "wall"
            icon: "auto_awesome"
            title: "Which colour comes first"
            subtitle: Config.colors.strategy === "vivid" ? "The most colourful part" : Config.colors.strategy === "dominant" ?
                                                                                       "What covers the most of the picture" :
                                                                                       "Smart: a black & white picture keeps grey backgrounds and uses its colour only as accent"
            Segmented {
                value: Config.colors.strategy
                options: [
                    {
                        key: "auto",
                        name: "Smart"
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
            visible: page.source === "custom"
            icon: "colorize"
            title: "Your colour"
            subtitle: "Pick one, or type any #rrggbb. The whole scheme grows from it"
            Rectangle {
                width: 132
                height: 40
                radius: 20
                color: Colors.surfaceContainerHighest
                border.width: hexIn.activeFocus ? 2 : 0
                border.color: Colors.primary
                Rectangle {
                    x: 6
                    anchors.verticalCenter: parent.verticalCenter
                    width: 28
                    height: 28
                    radius: 14
                    color: /^#[0-9a-fA-F]{6}$/.test(Config.colors.source) ? Config.colors.source : "transparent"
                }
                Input {
                    id: hexIn
                    anchors {
                        fill: parent
                        leftMargin: 42
                        rightMargin: 12
                    }
                    verticalAlignment: TextInput.AlignVCenter
                    text: Config.colors.source
                    color: Colors.textOnSurface
                    font.family: Theme.font.mono ?? Theme.font.family
                    font.pixelSize: Theme.font.normal
                    selectByMouse: true
                    maximumLength: 7
                    onEditingFinished: {
                        const t = text.trim().replace(/^([0-9a-fA-F]{6})$/, "#$1");
                        if (/^#[0-9a-fA-F]{6}$/.test(t))
                            Config.colors.source = t.toLowerCase();
                        else
                            text = Config.colors.source;
                    }
                }
            }
            extra: Flow {
                width: parent ? parent.width : 400
                spacing: 8
                Repeater {
                    model: page.hues
                    MaterialShape {
                        id: hueDot
                        required property var modelData
                        readonly property bool on: Config.colors.source.toLowerCase() === modelData
                        width: 38
                        height: 38
                        implicitSize: 38
                        shape: on ? MaterialShape.Cookie9Sided : MaterialShape.Circle
                        color: modelData
                        scale: hueMouse.pressed ? 0.88 : hueMouse.containsMouse ? 1.1 : 1
                        animationDuration: Theme.anim.island
                        Behavior on scale {
                            Anim {
                                type: "fast"
                            }
                        }
                        MouseArea {
                            id: hueMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: Config.colors.source = hueDot.modelData
                        }
                    }
                }
            }
        }

        SettingRow {
            visible: page.source === "preset"
            icon: "style"
            title: "Ready-made scheme"
            subtitle: "Also >scheme in the launcher"
            extra: Column {
                width: parent ? parent.width : 400
                spacing: 14
                Flow {
                    width: parent.width
                    spacing: 8
                    Repeater {
                        model: Wallpaper.presets
                        delegate: Rectangle {
                            id: chip
                            required property var modelData
                            readonly property bool on: Config.colors.preset === modelData.key
                            width: 168
                            height: 56
                            radius: on ? 14 : 18
                            color: on ? Colors.secondaryContainer : chipMouse.containsMouse ? Colors.surfaceContainerHighest :
                                                                                              Colors.surfaceContainer
                            border.width: on ? 2 : 0
                            border.color: Colors.primary
                            Behavior on radius {
                                Anim {
                                    type: "island"
                                }
                            }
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
                                            required property var modelData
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
                                    width: 88
                                    elide: Text.ElideRight
                                    text: chip.modelData.name
                                    font.weight: chip.on ? Font.DemiBold : Font.Medium
                                    color: chip.on ? Colors.textOnSecondaryContainer : Colors.textOnSurface
                                }
                            }
                            MouseArea {
                                id: chipMouse
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: Wallpaper.usePreset(chip.modelData.key, "")
                            }
                        }
                    }
                }
                Row {
                    spacing: 10
                    visible: accents.count > 1
                    Txt {
                        anchors.verticalCenter: parent.verticalCenter
                        text: "Accent"
                        color: Colors.textOnSurfaceVariant
                        font.pixelSize: Theme.font.small
                    }
                    Repeater {
                        id: accents
                        model: (Wallpaper.presets.find(p => p.key === Config.colors.preset)?.accents) ?? []
                        delegate: Rectangle {
                            required property var modelData
                            required property int index
                            readonly property bool on: (Config.colors.accent || "") === modelData.name || (Config.colors.accent === ""
                                                                                                           && index === 0)
                            width: 30
                            height: 30
                            radius: 15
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
        }
    }

    Group {
        title: "Light and dark"
        visible: page.source !== "preset"
        SettingRow {
            icon: "contrast"
            title: "Mode"
            subtitle: Config.colors.mode === "auto" ? "From how bright the wallpaper is (now " + (Colors.isDark ? "dark" : "light") + ")" :
                                                      Config.colors.mode === "time" ? "Dark from " + Config.colors.nightFrom + " to "
                                                                                      + Config.colors.nightTo + " (now " + (Colors.isDark
                                                                                                                            ? "dark" :
                                                                                                                              "light")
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
                        key: "time",
                        name: "By time",
                        icon: "schedule"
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
        TextRow {
            visible: Config.colors.mode === "time"
            icon: "bedtime"
            title: "Dark from"
            subtitle: "24-hour time, e.g. 19:00"
            text: Config.colors.nightFrom
            placeholder: "19:00"
            onEdited: t => {
                if (/^\d{1,2}:\d{2}$/.test(t.trim()))
                    Config.colors.nightFrom = t.trim();
            }
        }
        TextRow {
            visible: Config.colors.mode === "time"
            icon: "wb_sunny"
            title: "Light from"
            subtitle: "24-hour time, e.g. 07:00"
            text: Config.colors.nightTo
            placeholder: "07:00"
            onEdited: t => {
                if (/^\d{1,2}:\d{2}$/.test(t.trim()))
                    Config.colors.nightTo = t.trim();
            }
        }
    }

    Group {
        title: "Style"
        visible: page.source !== "preset"
        SettingRow {
            icon: "style"
            title: "Variant"
            subtitle: "How the colour is spread over the shell and your apps"
            extra: GridLayout {
                width: parent ? parent.width : 400
                columns: Math.max(2, Math.floor(width / 150))
                columnSpacing: 8
                rowSpacing: 8
                Repeater {
                    model: page.variants
                    Rectangle {
                        id: varCard
                        required property var modelData
                        readonly property bool on: Config.colors.variant === modelData.key
                        readonly property var swatch: page.source === "wall" ? (page.picked?.previews?.[modelData.key] ?? []) : []
                        Layout.fillWidth: true
                        implicitHeight: 84
                        radius: on ? 14 : 20
                        color: on ? Colors.secondaryContainer : varMouse.containsMouse ? Colors.surfaceContainerHighest :
                                                                                         Colors.surfaceContainer
                        border.width: on ? 2 : 0
                        border.color: Colors.primary
                        scale: varMouse.pressed ? 0.96 : 1
                        Behavior on radius {
                            Anim {
                                type: "island"
                            }
                        }
                        Behavior on scale {
                            Anim {
                                type: "fast"
                            }
                        }
                        Row {
                            visible: varCard.swatch.length > 0
                            anchors {
                                left: parent.left
                                leftMargin: 14
                                top: parent.top
                                topMargin: 14
                            }
                            spacing: -5
                            Repeater {
                                model: varCard.swatch
                                Rectangle {
                                    required property var modelData
                                    required property int index
                                    width: 22
                                    height: 22
                                    radius: 11
                                    color: modelData
                                    border.width: 2
                                    border.color: varCard.color
                                    z: 10 - index
                                }
                            }
                        }
                        Icon {
                            visible: varCard.on
                            anchors {
                                right: parent.right
                                rightMargin: 12
                                top: parent.top
                                topMargin: 12
                            }
                            name: "check_circle"
                            fill: 1
                            font.pixelSize: 20
                            color: Colors.primary
                        }
                        Column {
                            anchors {
                                left: parent.left
                                leftMargin: 14
                                bottom: parent.bottom
                                bottomMargin: 12
                            }
                            spacing: 1
                            Txt {
                                text: varCard.modelData.name
                                font.weight: varCard.on ? Font.Bold : Font.DemiBold
                                color: varCard.on ? Colors.textOnSecondaryContainer : Colors.textOnSurface
                            }
                            Txt {
                                text: varCard.modelData.note
                                font.pixelSize: Theme.font.small
                                color: varCard.on ? Colors.textOnSecondaryContainer : Colors.textOnSurfaceVariant
                                opacity: 0.85
                            }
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
    }

    Group {
        title: "Fine tuning"
        note: Config.colors.perWall && Wallpaper.path ? "Kept for this wallpaper" : ""
        SliderSetting {
            visible: page.source !== "preset"
            icon: "tonality"
            title: "Contrast"
            subtitle: "How far apart colours are; text always stays readable"
            from: -1
            to: 1
            step: 0.05
            shownScale: 100
            unit: "%"
            resetTo: 0
            value: Config.colors.contrast
            onMoved: v => Config.colors.contrast = v
            onDraggingChanged: page.drag(dragging)
        }
        SliderSetting {
            visible: page.source !== "preset"
            icon: "rotate_right"
            title: "Hue"
            subtitle: "Turn the colour around the colour wheel"
            from: -180
            to: 180
            step: 5
            unit: "°"
            resetTo: 0
            value: Config.colors.hue
            onMoved: v => Config.colors.hue = v
            onDraggingChanged: page.drag(dragging)
        }
        SliderSetting {
            icon: "water_drop"
            title: "Colourfulness"
            subtitle: "Accents from grey (0%) to twice as vivid (200%)"
            from: 0
            to: 2
            step: 0.05
            shownScale: 100
            unit: "%"
            resetTo: 1
            value: Config.colors.chroma
            onMoved: v => Config.colors.chroma = v
            onDraggingChanged: page.drag(dragging)
        }
        SliderSetting {
            icon: "format_color_fill"
            title: "Background tint"
            subtitle: "How much colour backgrounds and text carry: 0% is pure grey"
            from: 0
            to: 3
            step: 0.05
            shownScale: 100
            unit: "%"
            resetTo: 1
            value: Config.colors.tint
            onMoved: v => Config.colors.tint = v
            onDraggingChanged: page.drag(dragging)
        }
        SliderSetting {
            icon: "dark_mode"
            title: "Background depth"
            subtitle: "Deeper (down to black, great on OLED) or lighter backgrounds"
            from: -1
            to: 1
            step: 0.05
            shownScale: 100
            unit: "%"
            resetTo: 0
            value: Config.colors.depth
            onMoved: v => Config.colors.depth = v
            onDraggingChanged: page.drag(dragging)
        }
    }

    Group {
        title: "Per wallpaper"
        note: Wallpaper.remembered > 0 ? Wallpaper.remembered + (Wallpaper.remembered === 1 ? " wallpaper has" : " wallpapers have")
                                         + " its own colours" : ""
        ToggleRow {
            icon: "bookmark"
            title: "Remember colours for each wallpaper"
            subtitle: "Every choice on this page is kept with the wallpaper you made it on, and comes back with it"
            checked: Config.colors.perWall
            onToggled: Config.colors.perWall = !Config.colors.perWall
        }
        SettingRow {
            visible: Config.colors.perWall && Wallpaper.path !== ""
            icon: Wallpaper.ownColours ? "bookmark_added" : "bookmark_border"
            title: Wallpaper.ownColours ? "This wallpaper has its own colours" : "This wallpaper uses your default colours"
            subtitle: Wallpaper.ownColours ? "Change anything above and it stays with " + Wallpaper.name(Wallpaper.path) :
                                             "Change anything above to give it its own"
            Row {
                spacing: 6
                Rectangle {
                    visible: Wallpaper.ownColours
                    width: dLbl.implicitWidth + 28
                    height: 36
                    radius: 18
                    color: dMouse.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainer
                    Txt {
                        id: dLbl
                        anchors.centerIn: parent
                        text: "Use as default"
                        font.weight: Font.Medium
                    }
                    MouseArea {
                        id: dMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: Wallpaper.makeDefault()
                    }
                }
                Rectangle {
                    visible: Wallpaper.ownColours
                    width: rLbl.implicitWidth + 28
                    height: 36
                    radius: 18
                    color: Colors.secondaryContainer
                    Txt {
                        id: rLbl
                        anchors.centerIn: parent
                        text: "Back to default"
                        font.weight: Font.Medium
                        color: Colors.textOnSecondaryContainer
                    }
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: Wallpaper.forgetThis()
                    }
                }
            }
        }
        SettingRow {
            visible: Config.colors.perWall && Wallpaper.remembered > 0
            icon: "delete_sweep"
            title: "Forget every wallpaper's colours"
            subtitle: "All of them go back to your default colours"
            clickable: true
            onClicked: Wallpaper.forgetAll()
        }
    }

    Group {
        title: "My schemes"
        note: "Save what you see, use it anywhere"
        SettingRow {
            icon: "bookmarks"
            title: (Config.colors.saved?.length ?? 0) > 0 ? "Saved schemes" : "No saved schemes yet"
            subtitle: "A saved scheme keeps its colour, variant, mode and tuning, so it works with any wallpaper"
            extra: Column {
                width: parent ? parent.width : 400
                spacing: 12
                Flow {
                    width: parent.width
                    spacing: 8
                    visible: (Config.colors.saved?.length ?? 0) > 0
                    Repeater {
                        model: Config.colors.saved ?? []
                        delegate: Rectangle {
                            id: sv
                            required property var modelData
                            required property int index
                            width: svRow.implicitWidth + 24
                            height: 48
                            radius: 24
                            color: svMouse.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainer
                            Row {
                                id: svRow
                                anchors {
                                    left: parent.left
                                    leftMargin: 10
                                    verticalCenter: parent.verticalCenter
                                }
                                spacing: 10
                                Row {
                                    anchors.verticalCenter: parent.verticalCenter
                                    spacing: -6
                                    Repeater {
                                        model: sv.modelData.swatch ?? []
                                        Rectangle {
                                            required property var modelData
                                            required property int index
                                            width: 22
                                            height: 22
                                            radius: 11
                                            color: modelData
                                            border.width: 2
                                            border.color: sv.color
                                            z: 10 - index
                                        }
                                    }
                                }
                                Txt {
                                    anchors.verticalCenter: parent.verticalCenter
                                    text: sv.modelData.name
                                    font.weight: Font.Medium
                                }
                                IconButton {
                                    anchors.verticalCenter: parent.verticalCenter
                                    icon: "close"
                                    size: 28
                                    iconSize: 16
                                    onClicked: Wallpaper.dropScheme(sv.index)
                                }
                            }
                            MouseArea {
                                id: svMouse
                                anchors.fill: parent
                                anchors.rightMargin: 40
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: Wallpaper.useScheme(sv.index)
                            }
                        }
                    }
                }
                Rectangle {
                    width: Math.min(parent.width, 420)
                    height: 40
                    radius: 20
                    color: Colors.surfaceContainer
                    border.width: nameIn.activeFocus ? 2 : 0
                    border.color: Colors.primary
                    Input {
                        id: nameIn
                        anchors {
                            left: parent.left
                            leftMargin: 16
                            right: saveBtn.left
                            rightMargin: 8
                            verticalCenter: parent.verticalCenter
                        }
                        color: Colors.textOnSurface
                        font.family: Theme.font.family
                        font.pixelSize: Theme.font.normal
                        clip: true
                        onAccepted: saveBtn.save()
                        Txt {
                            visible: !nameIn.text
                            text: "Name the current colours, e.g. Night sakura"
                            color: Colors.textOnSurfaceVariant
                            opacity: 0.7
                        }
                    }
                    IconButton {
                        id: saveBtn
                        anchors {
                            right: parent.right
                            rightMargin: 4
                            verticalCenter: parent.verticalCenter
                        }
                        size: 32
                        iconSize: 18
                        icon: "bookmark_add"
                        kind: "tonal"
                        function save() {
                            Wallpaper.saveScheme(nameIn.text.trim());
                            nameIn.text = "";
                        }
                        onClicked: save()
                    }
                }
            }
        }
    }
}
