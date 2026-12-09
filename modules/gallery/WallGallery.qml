import QtQuick
import QtQuick.Effects
import QtQuick.Layouts
import M3Shapes
import Quickshell
import Quickshell.Wayland
import Quickshell.Widgets
import "../../components"
import "../../services"
import "../../theme"

PanelWindow {
    id: win
    signal finished

    screen: Quickshell.screens.find(s => s.name === Hypr.focusedOutput) ?? Quickshell.screens[0]
    anchors {
        top: true
        bottom: true
        left: true
        right: true
    }
    exclusionMode: ExclusionMode.Ignore
    color: "transparent"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "quickshell:gallery"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive

    Component.onCompleted: Wallpaper.wanted += 1
    Component.onDestruction: {
        Wallpaper.wanted -= 1;
        Wallpaper.preview = "";
    }

    property string kind: ""
    property string tone: ""
    property string search: ""
    readonly property var tones: [
        {
            key: "red",
            color: "#ef5350",
            test: h => h >= 345 || h < 15
        },
        {
            key: "orange",
            color: "#ffa726",
            test: h => h >= 15 && h < 45
        },
        {
            key: "yellow",
            color: "#ffee58",
            test: h => h >= 45 && h < 75
        },
        {
            key: "green",
            color: "#66bb6a",
            test: h => h >= 75 && h < 165
        },
        {
            key: "blue",
            color: "#42a5f5",
            test: h => h >= 165 && h < 255
        },
        {
            key: "purple",
            color: "#ab47bc",
            test: h => h >= 255 && h < 300
        },
        {
            key: "pink",
            color: "#f06292",
            test: h => h >= 300 && h < 345
        },
        {
            key: "mono",
            color: "#9e9e9e",
            test: h => h === null || h === undefined
        }
    ]
    readonly property var toneNow: tones.find(t => t.key === tone) ?? null
    readonly property var items: {
        const t = toneNow, q = search.toLowerCase().trim();
        return Wallpaper.list.filter(w => (!kind || w.kind === kind) && (!t || t.test(w.hue)) && (!q || w.name.toLowerCase().includes(q)));
    }
    readonly property int pictures: Wallpaper.list.filter(w => w.kind === "image").length
    readonly property int lives: Wallpaper.list.filter(w => w.kind === "video").length

    property int index: 0
    readonly property var focused: items[index] ?? null
    property color accent: Wallpaper.palette[0] ?? Colors.primary
    Behavior on accent {
        ColorAnimation {
            duration: Theme.anim.slow
        }
    }

    onItemsChanged: {
        const i = items.findIndex(w => w.path === Wallpaper.path);
        index = Math.max(0, Math.min(items.length - 1, i >= 0 ? i : index));
        Qt.callLater(() => orbit.positionViewAtIndex(win.index, PathView.Center));
    }
    onIndexChanged: if (orbit.currentIndex !== index)
                        orbit.currentIndex = index
    function move(d) {
        const n = items.length;
        if (n)
            index = ((index + d) % n + n) % n;
    }
    function shuffle() {
        const n = items.length;
        if (n > 1) {
            let i = index;
            while (i === index)
                i = Math.floor(Math.random() * n);
            index = i;
        }
    }

    Connections {
        target: Config.colors
        function onModeChanged() {
            if (win.focused)
                Wallpaper.wantPalette(win.focused.path, win.focused.thumb);
        }
    }
    onFocusedChanged: {
        previewSoon.restart();
        if (focused)
            Wallpaper.wantPalette(focused.path, focused.thumb);
    }
    Timer {
        id: previewSoon
        interval: 220
        onTriggered: Wallpaper.preview = Config.launcher.wallPreview && win.focused && win.focused.path !== Wallpaper.path
                     ? win.focused.path : ""
    }

    property bool shown: false
    property bool leaving: false
    function apply() {
        if (!focused || leaving)
            return;
        previewSoon.stop();
        const it = orbit.currentItem;
        Wallpaper.set(focused.path);
        if (!it) {
            leave();
            return;
        }
        const p = it.mapToItem(stage, 0, 0);
        zoom.source = focused.thumb ? "file://" + focused.thumb : "";
        zoom.x = p.x;
        zoom.y = p.y;
        zoom.width = it.width * it.scale;
        zoom.height = it.height * it.scale;
        zoom.radius = 26;
        zoom.opacity = 1;
        zoom.visible = true;
        leaving = true;
        shown = false;
        zoomIn.start();
    }
    function cancel() {
        previewSoon.stop();
        Wallpaper.preview = "";
        leave();
    }
    function leave() {
        previewSoon.stop();
        leaving = true;
        shown = false;
        closeSoon.start();
    }
    Timer {
        running: !win.leaving
        interval: 30
        onTriggered: win.shown = true
    }
    Connections {
        target: Bus
        function onCloseGallery() {
            win.cancel();
        }
    }
    Timer {
        id: closeSoon
        interval: 420
        onTriggered: win.finished()
    }

    Item {
        id: stage
        anchors.fill: parent
        focus: true

        Keys.onPressed: e => {
            if (e.key === Qt.Key_Escape) {
                if (win.search)
                    win.search = "";
                else
                    win.cancel();
            } else if (e.key === Qt.Key_Left || e.key === Qt.Key_Up)
                win.move(-1);
            else if (e.key === Qt.Key_Right || e.key === Qt.Key_Down)
                win.move(1);
            else if (e.key === Qt.Key_Tab)
                win.kind = win.kind === "" ? "image" : win.kind === "image" ? "video" : "";
            else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter)
                win.apply();
            else if (e.key === Qt.Key_R && (e.modifiers & Qt.ControlModifier))
                win.shuffle();
            else if (e.key === Qt.Key_Backspace)
                win.search = win.search.slice(0, -1);
            else if (e.text && e.text.trim() !== "" && !(e.modifiers & Qt.ControlModifier))
                win.search += e.text;
            else
                return;
            e.accepted = true;
        }

        MouseArea {
            anchors.fill: parent
            onClicked: win.cancel()
            onWheel: w => wheel.take(w.angleDelta.y + w.angleDelta.x)
        }

        QtObject {
            id: wheel
            property real acc: 0
            function take(d) {
                acc += d;
                while (Math.abs(acc) >= 120) {
                    win.move(acc > 0 ? -1 : 1);
                    acc -= acc > 0 ? 120 : -120;
                }
            }
        }

        Item {
            id: deck
            width: parent.width
            height: 600
            y: parent.height - height - Theme.frame.size + (win.shown ? 0 : 140)
            opacity: win.shown ? 1 : 0
            Behavior on y {
                NumberAnimation {
                    duration: win.shown ? 680 * Theme.anim.k : 340 * Theme.anim.k
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: win.shown ? Theme.anim.expressiveSpatial : Theme.anim.emphasizedDecel
                }
            }
            Behavior on opacity {
                NumberAnimation {
                    duration: win.shown ? 260 * Theme.anim.k : 240 * Theme.anim.k
                }
            }

            PathView {
                id: orbit
                anchors {
                    left: parent.left
                    right: parent.right
                    top: parent.top
                }
                height: 360
                model: win.items
                interactive: false
                pathItemCount: Math.min(11, Math.max(1, win.items.length))
                preferredHighlightBegin: 0.5
                preferredHighlightEnd: 0.5
                highlightRangeMode: PathView.StrictlyEnforceRange
                highlightMoveDuration: 480 * Theme.anim.k
                cacheItemCount: 4
                onCurrentIndexChanged: if (currentIndex !== win.index && currentIndex >= 0)
                                           win.index = currentIndex

                path: Path {
                    startX: -120
                    startY: orbit.height * 0.86
                    PathAttribute {
                        name: "s"
                        value: 0.36
                    }
                    PathAttribute {
                        name: "o"
                        value: 0
                    }
                    PathAttribute {
                        name: "r"
                        value: -18
                    }
                    PathAttribute {
                        name: "zz"
                        value: 0
                    }
                    PathQuad {
                        x: orbit.width / 2
                        y: orbit.height * 0.44
                        controlX: orbit.width * 0.22
                        controlY: orbit.height * 0.36
                    }
                    PathAttribute {
                        name: "s"
                        value: 1
                    }
                    PathAttribute {
                        name: "o"
                        value: 1
                    }
                    PathAttribute {
                        name: "r"
                        value: 0
                    }
                    PathAttribute {
                        name: "zz"
                        value: 100
                    }
                    PathQuad {
                        x: orbit.width + 120
                        y: orbit.height * 0.86
                        controlX: orbit.width * 0.78
                        controlY: orbit.height * 0.36
                    }
                    PathAttribute {
                        name: "s"
                        value: 0.36
                    }
                    PathAttribute {
                        name: "o"
                        value: 0
                    }
                    PathAttribute {
                        name: "r"
                        value: 18
                    }
                    PathAttribute {
                        name: "zz"
                        value: 0
                    }
                }

                delegate: Item {
                    id: card
                    required property var modelData
                    required property int index
                    readonly property bool on: PathView.isCurrentItem
                    readonly property bool current: modelData.path === Wallpaper.path
                    width: 440
                    height: 262
                    scale: PathView.s ?? 0.36
                    opacity: Math.max(0, Math.min(1, (PathView.o ?? 0) * 1.5))
                    rotation: PathView.r ?? 0
                    z: PathView.zz ?? 0

                    Item {
                        id: body
                        anchors.fill: parent
                        layer.enabled: true
                        layer.effect: MultiEffect {
                            shadowEnabled: true
                            shadowColor: "black"
                            shadowOpacity: card.on ? 0.55 : 0.4
                            shadowBlur: 1.0
                            shadowVerticalOffset: card.on ? 18 : 10
                            blurMax: 48
                        }

                        ClippingRectangle {
                            id: frame
                            anchors.fill: parent
                            radius: 28
                            color: Colors.surfaceContainerHigh
                            border.width: card.on ? 3 : 0
                            border.color: win.accent

                            Image {
                                readonly property real px: card.on && look.hovered ? (look.point.position.x / card.width - 0.5) * -22 : 0
                                readonly property real py: card.on && look.hovered ? (look.point.position.y / card.height - 0.5) * -14 : 0
                                x: -14 + px
                                y: -9 + py
                                width: parent.width + 28
                                height: parent.height + 18
                                source: card.modelData.thumb ? "file://" + card.modelData.thumb : ""
                                sourceSize: Qt.size(600, 360)
                                fillMode: Image.PreserveAspectCrop
                                asynchronous: true
                                cache: false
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
                            }

                            Rectangle {
                                anchors {
                                    left: parent.left
                                    right: parent.right
                                    bottom: parent.bottom
                                }
                                height: 70
                                visible: card.modelData.kind === "video"
                                gradient: Gradient {
                                    GradientStop {
                                        position: 0
                                        color: "transparent"
                                    }
                                    GradientStop {
                                        position: 1
                                        color: Qt.alpha("black", 0.5)
                                    }
                                }
                            }
                            Row {
                                visible: card.modelData.kind === "video"
                                anchors {
                                    left: parent.left
                                    bottom: parent.bottom
                                    margins: 14
                                }
                                spacing: 5
                                Icon {
                                    anchors.verticalCenter: parent.verticalCenter
                                    name: "play_circle"
                                    fill: 1
                                    font.pixelSize: 20
                                    color: "white"
                                }
                                Txt {
                                    anchors.verticalCenter: parent.verticalCenter
                                    text: "Live"
                                    font.weight: Font.Bold
                                    color: "white"
                                }
                            }
                        }
                    }

                    MaterialShape {
                        visible: card.current
                        anchors {
                            right: parent.right
                            top: parent.top
                            margins: 12
                        }
                        width: 38
                        height: 38
                        implicitSize: 38
                        shape: MaterialShape.SoftBurst
                        color: win.accent
                        rotation: card.on ? 24 : 0
                        Behavior on rotation {
                            Anim {
                                type: "island"
                            }
                        }
                        Icon {
                            anchors.centerIn: parent
                            name: "star"
                            fill: 1
                            font.pixelSize: 18
                            color: Colors.surface
                        }
                    }

                    HoverHandler {
                        id: look
                        cursorShape: Qt.PointingHandCursor
                    }
                    TapHandler {
                        gesturePolicy: TapHandler.ReleaseWithinBounds
                        onTapped: win.index = card.index
                        onDoubleTapped: {
                            win.index = card.index;
                            win.apply();
                        }
                    }
                }
            }

            Txt {
                anchors.centerIn: orbit
                visible: win.items.length === 0
                text: Wallpaper.listing ? "Looking through your wallpapers…" : win.search || win.tone || win.kind
                                                                              ? "Nothing matches. Esc clears it." :
                                                                                "No wallpapers yet. Add a folder in Settings → Wallpaper"
                font.pixelSize: Theme.font.large
                font.weight: Font.DemiBold
            }

            /*
            Capsule {
                id: info
                visible: !!win.focused
                anchors.horizontalCenter: parent.horizontalCenter
                y: orbit.y + orbit.height * 0.44 + 262 / 2 + 22
                implicitWidth: Math.min(560, infoRow.implicitWidth + 36)
                implicitHeight: 52
                accent: win.accent
                RowLayout {
                    id: infoRow
                    anchors.centerIn: parent
                    width: Math.min(implicitWidth, info.width - 36)
                    spacing: 12
                    Txt {
                        Layout.maximumWidth: 260
                        text: win.focused ? win.focused.name : ""
                        font.pixelSize: Theme.font.large
                        font.weight: Font.Bold
                        elide: Text.ElideRight
                    }
                    Txt {
                        text: (win.index + 1) + " / " + win.items.length
                        font.pixelSize: Theme.font.small
                        font.features: {
                            "tnum": 1
                        }
                        color: Colors.textOnSurfaceVariant
                    }
                    Row {
                        spacing: 4
                        Repeater {
                            model: 6
                            delegate: MaterialShape {
                                id: blob
                                required property int index
                                readonly property var forms: [MaterialShape.Cookie9Sided, MaterialShape.Clover4Leaf, MaterialShape.Sunny,
                                    MaterialShape.Puffy, MaterialShape.Gem, MaterialShape.Flower]
                                width: 22
                                height: 22
                                implicitSize: 22
                                shape: forms[index]
                                color: Wallpaper.palette[index] ?? Colors.surfaceContainerHighest
                                rotation: Wallpaper.palette.length ? index * 24 : 0
                                scale: Wallpaper.palette.length > index ? 1 : 0.55
                                Behavior on color {
                                    SequentialAnimation {
                                        PauseAnimation {
                                            duration: blob.index * 40
                                        }
                                        ColorAnimation {
                                            duration: Theme.anim.medium
                                        }
                                    }
                                }
                                Behavior on scale {
                                    Anim {
                                        type: "island"
                                    }
                                }
                                Behavior on rotation {
                                    Anim {
                                        type: "island"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            */

            RowLayout {
                anchors {
                    horizontalCenter: parent.horizontalCenter
                    bottom: parent.bottom
                    bottomMargin: 24
                }
                spacing: 12

                Capsule {
                    implicitWidth: filters.implicitWidth + 16
                    implicitHeight: 52
                    accent: win.accent
                    RowLayout {
                        id: filters
                        anchors.centerIn: parent
                        spacing: 4
                        Repeater {
                            model: [
                                {
                                    key: "",
                                    icon: "apps",
                                    n: Wallpaper.list.length,
                                    name: "All"
                                },
                                {
                                    key: "image",
                                    icon: "image",
                                    n: win.pictures,
                                    name: "Pictures"
                                },
                                {
                                    key: "video",
                                    icon: "play_circle",
                                    n: win.lives,
                                    name: "Live"
                                }
                            ]
                            delegate: Rectangle {
                                id: chip
                                required property var modelData
                                readonly property bool on: win.kind === modelData.key
                                implicitWidth: chipRow.implicitWidth + 22
                                implicitHeight: 38
                                radius: 19
                                color: on ? win.accent : chipHover.hovered ? Colors.surfaceContainerHighest : "transparent"
                                Behavior on color {
                                    ColorAnimation {
                                        duration: Theme.anim.fast
                                    }
                                }
                                Row {
                                    id: chipRow
                                    anchors.centerIn: parent
                                    spacing: 6
                                    Icon {
                                        anchors.verticalCenter: parent.verticalCenter
                                        name: chip.modelData.icon
                                        fill: chip.on ? 1 : 0
                                        font.pixelSize: 17
                                        color: chip.on ? Colors.surface : Colors.textOnSurfaceVariant
                                    }
                                    Txt {
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: chip.on ? chip.modelData.name + "  " + chip.modelData.n : chip.modelData.n
                                        font.weight: chip.on ? Font.Bold : Font.Normal
                                        color: chip.on ? Colors.surface : Colors.textOnSurface
                                    }
                                }
                                HoverHandler {
                                    id: chipHover
                                    cursorShape: Qt.PointingHandCursor
                                }
                                TapHandler {
                                    gesturePolicy: TapHandler.ReleaseWithinBounds
                                    onTapped: win.kind = chip.modelData.key
                                }
                            }
                        }
                        Rectangle {
                            implicitWidth: 1
                            implicitHeight: 22
                            color: Colors.surfaceContainerHighest
                            Layout.leftMargin: 4
                            Layout.rightMargin: 4
                        }
                        Repeater {
                            model: win.tones
                            delegate: Item {
                                id: dot
                                required property var modelData
                                readonly property bool on: win.tone === modelData.key
                                implicitWidth: 22
                                implicitHeight: 38
                                Rectangle {
                                    anchors.centerIn: parent
                                    width: dot.on ? 22 : dotHover.hovered ? 18 : 13
                                    height: width
                                    radius: width / 2
                                    color: dot.modelData.color
                                    border.width: dot.on ? 2 : 0
                                    border.color: Colors.textOnSurface
                                    Behavior on width {
                                        Anim {
                                            type: "fast"
                                        }
                                    }
                                }
                                HoverHandler {
                                    id: dotHover
                                    cursorShape: Qt.PointingHandCursor
                                }
                                TapHandler {
                                    gesturePolicy: TapHandler.ReleaseWithinBounds
                                    onTapped: win.tone = dot.on ? "" : dot.modelData.key
                                }
                            }
                        }
                    }
                }

                Capsule {
                    implicitWidth: Math.max(300, searchRow.implicitWidth + 36)
                    implicitHeight: 52
                    accent: win.accent
                    highlight: win.search !== ""
                    Row {
                        id: searchRow
                        anchors.centerIn: parent
                        spacing: 10
                        Icon {
                            anchors.verticalCenter: parent.verticalCenter
                            name: win.search ? "search" : "keyboard"
                            font.pixelSize: 18
                            color: win.accent
                        }
                        Txt {
                            anchors.verticalCenter: parent.verticalCenter
                            text: win.search || "Type to search"
                            font.weight: win.search ? Font.Bold : Font.Normal
                            color: win.search ? Colors.textOnSurface : Colors.textOnSurfaceVariant
                        }
                        Txt {
                            anchors.verticalCenter: parent.verticalCenter
                            text: win.search ? win.items.length + (win.items.length === 1 ? " match" : " matches") : "←  →    Enter    Esc"
                            font.pixelSize: Theme.font.small
                            color: Colors.textOnSurfaceVariant
                        }
                    }
                }

                Capsule {
                    implicitWidth: actions.implicitWidth + 16
                    implicitHeight: 52
                    accent: win.accent
                    RowLayout {
                        id: actions
                        anchors.centerIn: parent
                        spacing: 4
                        Rectangle {
                            implicitWidth: modes.implicitWidth + 8
                            implicitHeight: 40
                            radius: 20
                            color: Colors.surfaceContainerHigh
                            Row {
                                id: modes
                                anchors.centerIn: parent
                                spacing: 2
                                Repeater {
                                    model: [
                                        {
                                            key: "auto",
                                            icon: "brightness_auto",
                                            tip: "Auto"
                                        },
                                        {
                                            key: "dark",
                                            icon: "dark_mode",
                                            tip: "Dark"
                                        },
                                        {
                                            key: "light",
                                            icon: "light_mode",
                                            tip: "Light"
                                        }
                                    ]
                                    delegate: Rectangle {
                                        id: mode
                                        required property var modelData
                                        readonly property bool on: Config.colors.mode === modelData.key
                                        width: on ? modeLabel.implicitWidth + 44 : 32
                                        height: 32
                                        radius: 16
                                        clip: true
                                        color: on ? win.accent : modeHover.hovered ? Colors.surfaceContainerHighest : "transparent"
                                        Behavior on width {
                                            Anim {
                                                type: "island"
                                            }
                                        }
                                        Behavior on color {
                                            ColorAnimation {
                                                duration: Theme.anim.medium
                                            }
                                        }
                                        Icon {
                                            x: mode.on ? 9 : (mode.width - width) / 2
                                            anchors.verticalCenter: parent.verticalCenter
                                            name: mode.modelData.icon
                                            fill: mode.on ? 1 : 0
                                            font.pixelSize: 17
                                            color: mode.on ? Colors.surface : Colors.textOnSurfaceVariant
                                            Behavior on x {
                                                Anim {
                                                    type: "island"
                                                }
                                            }
                                        }
                                        Txt {
                                            id: modeLabel
                                            x: 32
                                            anchors.verticalCenter: parent.verticalCenter
                                            text: mode.modelData.tip
                                            font.pixelSize: Theme.font.small
                                            font.weight: Font.Bold
                                            color: Colors.surface
                                            opacity: mode.on ? 1 : 0
                                            Behavior on opacity {
                                                Anim {
                                                    type: "fast"
                                                }
                                            }
                                        }
                                        HoverHandler {
                                            id: modeHover
                                            cursorShape: Qt.PointingHandCursor
                                        }
                                        TapHandler {
                                            gesturePolicy: TapHandler.ReleaseWithinBounds
                                            onTapped: Config.colors.mode = mode.modelData.key
                                        }
                                    }
                                }
                            }
                        }
                        Orb {
                            icon: "shuffle"
                            tip: "Shuffle"
                            accent: win.accent
                            onClicked: win.shuffle()
                        }
                        Orb {
                            icon: "folder_open"
                            tip: "Folders"
                            accent: win.accent
                            onClicked: {
                                win.cancel();
                                Bus.openSettings("wallpaper");
                            }
                        }
                        Rectangle {
                            id: setBtn
                            readonly property bool same: win.focused?.path === Wallpaper.path
                            implicitWidth: setRow.implicitWidth + 30
                            implicitHeight: 40
                            radius: 20
                            color: setHover.hovered ? Qt.lighter(win.accent, 1.1) : win.accent
                            scale: setTap.pressed ? 0.94 : 1
                            Behavior on scale {
                                Anim {
                                    type: "fast"
                                }
                            }
                            Row {
                                id: setRow
                                anchors.centerIn: parent
                                spacing: 6
                                Icon {
                                    anchors.verticalCenter: parent.verticalCenter
                                    name: setBtn.same ? "star" : "wallpaper"
                                    fill: 1
                                    font.pixelSize: 18
                                    color: Colors.surface
                                }
                                Txt {
                                    anchors.verticalCenter: parent.verticalCenter
                                    text: setBtn.same ? "Current" : "Set wallpaper"
                                    font.weight: Font.Bold
                                    color: Colors.surface
                                }
                            }
                            HoverHandler {
                                id: setHover
                                cursorShape: Qt.PointingHandCursor
                            }
                            TapHandler {
                                id: setTap
                                gesturePolicy: TapHandler.ReleaseWithinBounds
                                onTapped: win.apply()
                            }
                        }
                    }
                }
            }
        }

        ClippingRectangle {
            id: zoom
            property alias source: zoomPic.source
            visible: false
            color: "transparent"
            Image {
                id: zoomPic
                anchors.fill: parent
                fillMode: Image.PreserveAspectCrop
                sourceSize: Qt.size(960, 540)
                cache: false
            }
        }
        SequentialAnimation {
            id: zoomIn
            ParallelAnimation {
                NumberAnimation {
                    target: zoom
                    properties: "x,y"
                    to: 0
                    duration: 520 * Theme.anim.k
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: Theme.anim.emphasizedDecel
                }
                NumberAnimation {
                    target: zoom
                    property: "width"
                    to: stage.width
                    duration: 520 * Theme.anim.k
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: Theme.anim.emphasizedDecel
                }
                NumberAnimation {
                    target: zoom
                    property: "height"
                    to: stage.height
                    duration: 520 * Theme.anim.k
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: Theme.anim.emphasizedDecel
                }
                NumberAnimation {
                    target: zoom
                    property: "radius"
                    to: 0
                    duration: 520 * Theme.anim.k
                }
            }
            PauseAnimation {
                duration: 180
            }
            NumberAnimation {
                target: zoom
                property: "opacity"
                to: 0
                duration: 420 * Theme.anim.k
                easing.type: Easing.InOutQuad
            }
            ScriptAction {
                script: win.finished()
            }
        }
    }

    component Capsule: Item {
        id: cap
        property color accent
        property bool highlight: false
        default property alias content: holder.data
        Rectangle {
            anchors.fill: parent
            radius: height / 2
            color: Colors.barPanel
            border.width: 1
            border.color: Qt.alpha(cap.accent, cap.highlight ? 0.9 : 0.35)
            layer.enabled: true
            layer.effect: MultiEffect {
                shadowEnabled: true
                shadowColor: "black"
                shadowOpacity: 0.35
                shadowBlur: 0.8
                shadowVerticalOffset: 6
                blurMax: 32
            }
        }
        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.AllButtons
        }
        Item {
            id: holder
            anchors.fill: parent
        }
    }

    component Orb: Item {
        id: rb
        property string icon
        property string tip
        property color accent
        signal clicked
        implicitWidth: 42
        implicitHeight: 42
        Rectangle {
            anchors.centerIn: parent
            width: rbHover.hovered ? 40 : 36
            height: width
            radius: width / 2
            color: rbHover.hovered ? Qt.alpha(rb.accent, 0.3) : "transparent"
            scale: rbTap.pressed ? 0.88 : 1
            Behavior on width {
                Anim {
                    type: "fast"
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
                name: rb.icon
                fill: rbHover.hovered ? 1 : 0
                font.pixelSize: 20
                color: Colors.textOnSurface
            }
        }
        Rectangle {
            opacity: rbHover.hovered ? 1 : 0
            visible: opacity > 0
            anchors.horizontalCenter: parent.horizontalCenter
            y: -height - 14
            width: tipText.implicitWidth + 14
            height: 22
            radius: 11
            color: Colors.textOnSurface
            Behavior on opacity {
                Anim {
                    type: "fast"
                }
            }
            Txt {
                id: tipText
                anchors.centerIn: parent
                text: rb.tip
                font.pixelSize: 11
                font.weight: Font.DemiBold
                color: Colors.surface
            }
        }
        HoverHandler {
            id: rbHover
            cursorShape: Qt.PointingHandCursor
        }
        TapHandler {
            id: rbTap
            gesturePolicy: TapHandler.ReleaseWithinBounds
            onTapped: rb.clicked()
        }
    }
}
