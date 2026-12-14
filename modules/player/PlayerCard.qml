import QtQuick
import QtQuick.Layouts
import QtQuick.Effects
import M3Shapes
import "../../components"
import "../../services"
import "../../theme"

Item {
    id: root
    Component.onCompleted: Media.wanted += 1
    Component.onDestruction: Media.wanted -= 1

    property bool active: false
    property bool pinned: false
    signal pinToggled
    signal closeRequested
    readonly property color cardColor: pal.card
    readonly property bool busy: progress.pressed || volume.pressed
    property bool lyrics: true

    readonly property int pad: Theme.player.padding
    readonly property int artSize: Theme.player.art
    readonly property real stageY: pad + 44
    readonly property real stageH: artSize + 60

    implicitWidth: Theme.player.width
    implicitHeight: Theme.player.height

    QtObject {
        id: pal
        property color card: Media.tone("surfaceContainer")
        property color high: Media.tone("surfaceContainerHigh")
        property color highest: Media.tone("surfaceContainerHighest")
        property color primary: Media.tone("primary")
        property color inkPrimary: Media.tone("textOnPrimary")
        property color primaryContainer: Media.tone("primaryContainer")
        property color inkPrimaryContainer: Media.tone("textOnPrimaryContainer")
        property color secondaryContainer: Media.tone("secondaryContainer")
        property color inkSecondaryContainer: Media.tone("textOnSecondaryContainer")
        property color tertiaryContainer: Media.tone("tertiaryContainer")
        property color inkTertiaryContainer: Media.tone("textOnTertiaryContainer")
        property color text: Media.tone("textOnSurface")
        property color sub: Media.tone("textOnSurfaceVariant")
        property color line: Media.tone("outlineVariant")
        Behavior on card {
            ColorAnimation {
                duration: Theme.anim.slow
            }
        }
        Behavior on high {
            ColorAnimation {
                duration: Theme.anim.slow
            }
        }
        Behavior on highest {
            ColorAnimation {
                duration: Theme.anim.slow
            }
        }
        Behavior on primary {
            ColorAnimation {
                duration: Theme.anim.slow
            }
        }
        Behavior on inkPrimary {
            ColorAnimation {
                duration: Theme.anim.slow
            }
        }
        Behavior on primaryContainer {
            ColorAnimation {
                duration: Theme.anim.slow
            }
        }
        Behavior on inkPrimaryContainer {
            ColorAnimation {
                duration: Theme.anim.slow
            }
        }
        Behavior on secondaryContainer {
            ColorAnimation {
                duration: Theme.anim.slow
            }
        }
        Behavior on inkSecondaryContainer {
            ColorAnimation {
                duration: Theme.anim.slow
            }
        }
        Behavior on tertiaryContainer {
            ColorAnimation {
                duration: Theme.anim.slow
            }
        }
        Behavior on inkTertiaryContainer {
            ColorAnimation {
                duration: Theme.anim.slow
            }
        }
        Behavior on text {
            ColorAnimation {
                duration: Theme.anim.slow
            }
        }
        Behavior on sub {
            ColorAnimation {
                duration: Theme.anim.slow
            }
        }
        Behavior on line {
            ColorAnimation {
                duration: Theme.anim.slow
            }
        }
    }

    property real spin: 0
    NumberAnimation on spin {
        from: 0
        to: 360
        duration: Theme.player.spinTurn
        loops: Animation.Infinite
        running: root.active && Media.playing
    }

    Item {
        id: outline
        anchors.fill: parent
        visible: false
        layer.enabled: true
        layer.smooth: true
        layer.samples: 8

        Rectangle {
            anchors {
                fill: parent
                topMargin: 1
                bottomMargin: 1
                rightMargin: 1
            }
            topRightRadius: Theme.player.radius - 1
            bottomRightRadius: Theme.player.radius - 1
            color: "white"
        }
    }

    Item {
        anchors.fill: parent
        layer.enabled: true
        layer.effect: MultiEffect {
            maskEnabled: true
            maskSource: outline
            maskThresholdMin: 0.5
            maskSpreadAtMin: 1
        }
        Rectangle {
            anchors.fill: parent
            color: pal.card
        }
        Image {
            id: glowSrc
            anchors.fill: parent
            source: Media.artUrl
            sourceSize.width: 96
            sourceSize.height: 96
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            cache: false
            visible: false
        }
        MultiEffect {
            anchors.fill: parent
            source: glowSrc
            visible: glowSrc.status === Image.Ready
            autoPaddingEnabled: false
            blurEnabled: true
            blur: 1
            blurMax: 64
            saturation: 0.3
            opacity: 0.55
        }
        Rectangle {
            anchors.fill: parent
            color: Qt.alpha(pal.card, 0.72)
        }
    }

    component Glass: Rectangle {
        id: glass
        property string icon
        property bool on: false
        signal clicked
        width: 34
        height: 34
        radius: mouse.pressed ? 11 : 17
        color: on ? pal.primary : mouse.containsMouse ? pal.highest : Qt.alpha(pal.high, 0.8)
        Behavior on radius {
            Anim {
                type: "fast"
            }
        }
        Behavior on color {
            ColorAnimation {
                duration: Theme.anim.fast
            }
        }
        Icon {
            anchors.centerIn: parent
            name: glass.icon
            fill: glass.on ? 1 : 0
            font.pixelSize: 19
            color: glass.on ? pal.inkPrimary : pal.text
        }
        MouseArea {
            id: mouse
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: glass.clicked()
        }
    }

    RowLayout {
        id: header
        x: root.pad
        y: root.pad - 4
        width: root.width - root.pad * 2
        height: 34
        spacing: 6

        Flickable {
            SmoothWheel {
                horizontal: true
                takeOver: false
            }
            Layout.fillWidth: true
            Layout.preferredHeight: 34
            contentWidth: chips.implicitWidth
            interactive: contentWidth > width
            clip: true
            Row {
                id: chips
                spacing: 4
                Repeater {
                    model: Media.entries
                    Rectangle {
                        id: chip
                        required property var modelData
                        required property int index
                        readonly property bool on: index === Media.playerIndex
                        width: chipRow.implicitWidth + 24
                        height: 34
                        radius: on ? 12 : 17
                        color: on ? pal.secondaryContainer : chipMouse.containsMouse ? pal.highest : Qt.alpha(pal.high, 0.7)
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
                        Row {
                            id: chipRow
                            anchors.centerIn: parent
                            spacing: 7
                            Item {
                                width: 18
                                height: 18
                                anchors.verticalCenter: parent.verticalCenter
                                Image {
                                    id: appIcon
                                    anchors.fill: parent
                                    source: chip.modelData.icon
                                    sourceSize: Qt.size(36, 36)
                                    visible: status === Image.Ready
                                }
                                Icon {
                                    anchors.centerIn: parent
                                    visible: appIcon.status !== Image.Ready
                                    name: chip.modelData.glyph
                                    fill: 1
                                    font.pixelSize: 17
                                    color: chip.on ? pal.inkSecondaryContainer : pal.text
                                }
                            }
                            Txt {
                                anchors.verticalCenter: parent.verticalCenter
                                width: Math.min(implicitWidth, 130)
                                elide: Text.ElideRight
                                text: chip.modelData.name
                                font.pixelSize: Theme.font.small
                                font.weight: Font.DemiBold
                                color: chip.on ? pal.inkSecondaryContainer : pal.text
                            }
                            Rectangle {
                                anchors.verticalCenter: parent.verticalCenter
                                visible: chip.modelData.playing
                                width: 6
                                height: 6
                                radius: 3
                                color: chip.on ? pal.inkSecondaryContainer : pal.primary
                            }
                        }
                        MouseArea {
                            id: chipMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: Media.select(chip.index)
                        }
                    }
                }
            }
        }
        Glass {
            icon: "push_pin"
            on: root.pinned
            onClicked: root.pinToggled()
        }
        Glass {
            icon: "close"
            onClicked: root.closeRequested()
        }
    }

    Item {
        id: cover
        x: root.pad
        y: root.stageY
        width: root.artSize
        height: width
        property real drop: 0
        transform: Translate {
            y: cover.drop
        }
        scale: 1 + spectrum.bass * 0.025

        Rectangle {
            anchors.fill: parent
            radius: 26
            color: pal.primaryContainer
            layer.enabled: true
            layer.effect: MultiEffect {
                shadowEnabled: true
                shadowBlur: 1
                shadowVerticalOffset: 8
                shadowColor: Qt.rgba(0, 0, 0, 0.5)
            }
            Icon {
                anchors.centerIn: parent
                visible: coverImg.status !== Image.Ready
                name: "music_note"
                fill: 1
                font.pixelSize: 72
                color: pal.inkPrimaryContainer
            }
        }
        Image {
            id: coverImg
            anchors.fill: parent
            source: Media.artUrl
            sourceSize: Qt.size(width * 2, height * 2)
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            cache: false
            visible: false
        }
        MultiEffect {
            anchors.fill: parent
            source: coverImg
            visible: coverImg.status === Image.Ready
            maskEnabled: true
            maskSource: coverMask
            maskThresholdMin: 0.5
            maskSpreadAtMin: 1
        }
        Rectangle {
            id: coverMask
            anchors.fill: parent
            radius: 26
            visible: false
            layer.enabled: true
        }
        Rectangle {
            anchors.fill: parent
            radius: 26
            gradient: Gradient {
                GradientStop {
                    position: 0.0
                    color: Qt.alpha("white", 0.12)
                }
                GradientStop {
                    position: 0.4
                    color: Qt.alpha("white", 0)
                }
            }
        }

        Rectangle {
            anchors {
                left: parent.left
                bottom: parent.bottom
                margins: 12
            }
            width: stateRow.implicitWidth + 18
            height: 28
            radius: 14
            color: Qt.alpha(pal.card, 0.85)
            Row {
                id: stateRow
                anchors.centerIn: parent
                spacing: 6
                Row {
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 2
                    height: 12
                    Repeater {
                        model: 3
                        Rectangle {
                            id: eqBar
                            required property int index
                            width: 3
                            radius: 1.5
                            anchors.bottom: parent.bottom
                            color: pal.primary
                            property real level: 0.35
                            height: 12 * level
                            SequentialAnimation on level {
                                running: root.active && Media.playing
                                loops: Animation.Infinite
                                NumberAnimation {
                                    to: 1
                                    duration: 260 + eqBar.index * 90
                                    easing.type: Easing.InOutSine
                                }
                                NumberAnimation {
                                    to: 0.3
                                    duration: 300 + eqBar.index * 70
                                    easing.type: Easing.InOutSine
                                }
                            }
                        }
                    }
                }
                Txt {
                    anchors.verticalCenter: parent.verticalCenter
                    text: !Media.active ? "Idle" : Media.playing ? "Playing" : "Paused"
                    font.pixelSize: 11
                    font.weight: Font.Bold
                    font.capitalization: Font.AllUppercase
                    font.letterSpacing: 0.6
                    color: pal.text
                }
            }
        }

        Connections {
            target: Media
            function onTrackKeyChanged() {
                if (root.active) {
                    change.restart();
                    slideIn.restart();
                }
            }
        }
        SequentialAnimation {
            id: change
            NumberAnimation {
                target: cover
                property: "drop"
                to: 14
                duration: Theme.anim.fast
                easing.type: Easing.InCubic
            }
            PropertyAction {
                target: cover
                property: "drop"
                value: -22
            }
            NumberAnimation {
                target: cover
                property: "drop"
                to: 0
                duration: Theme.anim.island
                easing.type: Easing.OutBack
                easing.overshoot: 2
            }
        }
    }

    Column {
        id: titles
        x: root.pad
        y: cover.y + cover.height + 14
        width: root.artSize
        spacing: 2
        property real slide: 0
        transform: Translate {
            x: titles.slide
        }
        SequentialAnimation {
            id: slideIn
            NumberAnimation {
                target: titles
                property: "slide"
                to: -14
                duration: 90
            }
            PropertyAction {
                target: titles
                property: "slide"
                value: 24
            }
            NumberAnimation {
                target: titles
                property: "slide"
                to: 0
                duration: Theme.anim.slow
                easing.type: Easing.BezierSpline
                easing.bezierCurve: Theme.anim.emphasizedDecel
            }
        }
        Txt {
            width: parent.width
            text: !Media.active ? "Nothing playing" : (Media.title || "Unknown track")
            font.pixelSize: 18
            font.weight: Font.Bold
            color: pal.text
            elide: Text.ElideRight
        }
        Txt {
            width: parent.width
            text: !Media.active ? "Play something in any app" : (Media.artist || "Unknown artist")
            font.pixelSize: Theme.font.normal
            font.weight: Font.DemiBold
            color: pal.primary
            elide: Text.ElideRight
        }
    }

    Rectangle {
        id: lyricsPanel
        x: cover.x + cover.width + 20
        y: root.stageY
        width: volumeBar.x - x - 14
        height: root.stageH
        radius: 24
        color: Qt.alpha(pal.highest, 0.55)
        clip: true

        Spectrum {
            id: spectrum
            anchors {
                left: parent.left
                right: parent.right
                bottom: parent.bottom
                margins: 14
            }
            height: parent.height * 0.42
            count: 36
            color: Qt.alpha(pal.primary, 0.35)
            running: root.active
        }
        Item {
            anchors {
                fill: parent
                margins: 10
            }
            layer.enabled: true
            layer.effect: MultiEffect {
                maskEnabled: true
                maskSource: fade
                maskThresholdMin: 0.5
                maskSpreadAtMin: 1
            }
            LyricsView {
                anchors.fill: parent
                shown: root.active
                accent: pal.primary
                text: pal.text
                sub: pal.sub
                chip: pal.high
            }
        }
        Item {
            id: fade
            anchors {
                fill: parent
                margins: 10
            }
            visible: false
            layer.enabled: true
            Rectangle {
                anchors.fill: parent
                gradient: Gradient {
                    GradientStop {
                        position: 0
                        color: "transparent"
                    }
                    GradientStop {
                        position: 0.12
                        color: "white"
                    }
                    GradientStop {
                        position: 0.88
                        color: "white"
                    }
                    GradientStop {
                        position: 1
                        color: "transparent"
                    }
                }
            }
        }
    }

    Item {
        id: volumeBar
        x: root.width - root.pad - width
        y: root.stageY
        width: 52
        height: root.stageH
        opacity: Media.volumeSupported ? 1 : 0.4
        enabled: Media.volumeSupported

        Txt {
            id: pct
            anchors.horizontalCenter: parent.horizontalCenter
            y: 0
            height: 22
            text: Media.volumeSupported ? Math.round((volume.pressed && volume.held >= 0 ? volume.held : (Media.muted ? 0 : Media.volume))
                                                     * 100) : "—"
            font.pixelSize: 13
            font.weight: Font.Bold
            font.features: {
                "tnum": 1
            }
            color: volume.pressed ? pal.primary : pal.text
            Behavior on color {
                ColorAnimation {
                    duration: Theme.anim.fast
                }
            }
        }
        VSlider {
            id: volume
            anchors.horizontalCenter: parent.horizontalCenter
            y: pct.height + 8
            width: 44
            height: parent.height - y - mute.height - 10
            value: Media.muted ? 0 : Media.volume
            trackWidth: 24
            tint: pal.primary
            track: pal.highest
            onMoved: v => Media.setVolume(v)
        }
        Rectangle {
            id: mute
            anchors {
                horizontalCenter: parent.horizontalCenter
                bottom: parent.bottom
            }
            width: 40
            height: 40
            radius: Media.muted ? 13 : muteMouse.pressed ? 12 : 20
            color: Media.muted ? pal.tertiaryContainer : muteMouse.containsMouse ? pal.highest : Qt.alpha(pal.high, 0.8)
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
            Icon {
                anchors.centerIn: parent
                name: Media.muted || Media.volume <= 0.001 ? "volume_off" : Media.volume < 0.5 ? "volume_down" : "volume_up"
                fill: 1
                font.pixelSize: 20
                color: Media.muted ? pal.inkTertiaryContainer : pal.text
            }
            MouseArea {
                id: muteMouse
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: Media.toggleMute()
            }
        }
    }

    RowLayout {
        id: progressRow
        x: root.pad
        y: root.stageY + root.stageH + 16
        width: root.width - root.pad * 2
        height: 26
        spacing: 12
        readonly property real at: progress.pressed || progress.holdValue >= 0 ? progress.target * Media.length : Media.position
        Txt {
            text: Media.time(progressRow.at)
            font.pixelSize: Theme.font.small
            font.weight: Font.DemiBold
            font.features: {
                "tnum": 1
            }
            color: progress.pressed ? pal.primary : pal.sub
        }
        WavyProgress {
            id: progress
            Layout.fillWidth: true
            implicitHeight: 26
            value: Media.progress
            playing: Media.playing && root.active
            interactive: Media.canSeek
            played: pal.primary
            rest: pal.line
            onSeek: f => Media.seek(f * Media.length)
        }
        Txt {
            text: Media.length > 0 ? "-" + Media.time(Media.length - progressRow.at) : "live"
            font.pixelSize: Theme.font.small
            font.weight: Font.DemiBold
            font.features: {
                "tnum": 1
            }
            color: pal.sub
        }
    }

    component Toggle: Rectangle {
        id: tg
        property string icon
        property bool on: false
        signal clicked
        width: 52
        height: 52
        radius: on ? 16 : mouse.pressed ? 14 : 26
        color: on ? pal.tertiaryContainer : mouse.containsMouse ? pal.highest : "transparent"
        opacity: enabled ? 1 : 0.35
        scale: mouse.pressed ? 0.92 : 1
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
        Icon {
            anchors.centerIn: parent
            name: tg.icon
            fill: tg.on ? 1 : 0
            font.pixelSize: 24
            color: tg.on ? pal.inkTertiaryContainer : pal.text
        }
        Rectangle {
            anchors {
                horizontalCenter: parent.horizontalCenter
                bottom: parent.bottom
                bottomMargin: 6
            }
            width: tg.on ? 5 : 0
            height: width
            radius: width / 2
            color: pal.inkTertiaryContainer
            Behavior on width {
                Anim {
                    type: "island"
                }
            }
        }
        MouseArea {
            id: mouse
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: tg.clicked()
        }
    }

    component Skip: Rectangle {
        id: sk
        property string icon
        property int dir: 1
        signal clicked
        width: mouse.pressed ? 92 : 80
        height: 52
        radius: mouse.pressed ? 16 : 26
        color: mouse.containsMouse ? Qt.lighter(pal.secondaryContainer, 1.08) : pal.secondaryContainer
        opacity: enabled ? 1 : 0.35
        Behavior on width {
            Anim {
                type: "island"
            }
        }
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
        Icon {
            anchors.centerIn: parent
            anchors.horizontalCenterOffset: mouse.pressed ? sk.dir * 6 : 0
            name: sk.icon
            fill: 1
            font.pixelSize: 28
            color: pal.inkSecondaryContainer
            Behavior on anchors.horizontalCenterOffset {
                Anim {
                    type: "island"
                }
            }
        }
        MouseArea {
            id: mouse
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: sk.clicked()
        }
    }

    Rectangle {
        id: dock
        x: root.pad
        y: progressRow.y + progressRow.height + 12
        width: root.width - root.pad * 2
        height: root.height - y - 18
        radius: height / 2
        color: Qt.alpha(pal.high, 0.75)

        Row {
            anchors.centerIn: parent
            spacing: 12

            Toggle {
                anchors.verticalCenter: parent.verticalCenter
                icon: "shuffle"
                on: Media.shuffle
                enabled: Media.shuffleSupported
                onClicked: Media.toggleShuffle()
            }
            Skip {
                anchors.verticalCenter: parent.verticalCenter
                icon: "skip_previous"
                dir: -1
                enabled: Media.canPrevious
                onClicked: Media.previous()
            }

            Item {
                anchors.verticalCenter: parent.verticalCenter
                width: Theme.player.play
                height: width
                scale: 1 + spectrum.bass * 0.1
                MaterialShape {
                    id: play
                    anchors.fill: parent
                    implicitSize: width
                    shape: playHover.hovered ? MaterialShape.Sunny : Media.playing ? MaterialShape.Cookie9Sided : MaterialShape.Square
                    color: pal.primary
                    rotation: Media.playing ? root.spin * 2 : 0
                    scale: playTap.pressed ? 0.86 : 1
                    animationDuration: Theme.anim.island
                    animationEasing.type: Easing.OutBack
                    animationEasing.overshoot: Theme.anim.overshoot
                    Behavior on scale {
                        Anim {
                            type: "island"
                        }
                    }
                }
                Icon {
                    anchors.centerIn: parent
                    anchors.horizontalCenterOffset: Media.playing ? 0 : 2
                    name: Media.playing ? "pause" : "play_arrow"
                    fill: 1
                    font.pixelSize: 34
                    scale: play.scale
                    color: pal.inkPrimary
                }
                HoverHandler {
                    id: playHover
                    cursorShape: Qt.PointingHandCursor
                }
                TapHandler {
                    id: playTap
                    onTapped: Media.togglePlaying()
                }
            }

            Skip {
                anchors.verticalCenter: parent.verticalCenter
                icon: "skip_next"
                dir: 1
                enabled: Media.canNext
                onClicked: Media.next()
            }
            Toggle {
                anchors.verticalCenter: parent.verticalCenter
                icon: Media.loop === 2 ? "repeat_one" : "repeat"
                on: Media.loop !== 0
                enabled: Media.loopSupported
                onClicked: Media.cycleLoop()
            }
        }
    }
}
