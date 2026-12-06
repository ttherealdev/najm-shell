import QtQuick
import M3Shapes
import Quickshell
import Quickshell.Wayland
import "../../components"
import "../../services"
import "../../theme"

Scope {
    id: root

    required property string startMode
    required property bool startVideo
    signal closed

    property string mode: startMode
    property bool video: startVideo
    property bool open: false
    property string monitor: Hypr.focusedOutput
    property var targetScreen: Quickshell.screens.find(s => s.name === monitor) ?? Quickshell.screens[0]
    property real scale: 1
    property real monX: 0
    property real monY: 0
    property var windows: []
    property real t: 0
    property string frozen: ""
    readonly property var cfg: Config.shot

    function setMode(m) {
        mode = m;
        Config.shot.mode = m;
    }
    function close() {
        open = false;
        Capture.overlayOpen = false;
        root.closed();
    }

    Component.onCompleted: {
        Capture.overlayOpen = true;
        Hypr.snapshot(s => {
            if (s) {
                root.scale = s.scale;
                root.monX = s.x;
                root.monY = s.y;
                root.windows = s.windows;
            }
            if (root.cfg.freeze || root.video)
                Capture.freeze(root.monitor, p => {
                    root.frozen = p;
                    root.show();
                });
            else
                root.show();
        });
    }
    Connections {
        target: Capture
        function onCancelRequested() {
            root.close();
        }
    }
    function show() {
        open = true;
        enter.restart();
    }

    function capture(x, y, w, h) {
        if (w < 2 || h < 2)
            return;
        const sc = scale;
        if (video) {
            const even = v => Math.max(2, Math.floor(v / 2) * 2);
            const target = mode === "screen" ? monitor : even(w * sc) + "x" + even(h * sc) + "+" + Math.round((monX + x) * sc) + "+"
                                               + Math.round((monY + y) * sc);
            close();
            Capture.record(target);
            return;
        }
        const live = !cfg.freeze || cfg.delay > 0;
        const mon = monitor;
        close();
        if (!live) {
            Capture.crop(x, y, w, h, sc);
            return;
        }

        Capture.later(Math.max(cfg.delay, 0), () => Qt.callLater(() => Capture.freeze(mon, () => Capture.crop(x, y, w, h, sc))));
    }

    NumberAnimation {
        id: enter
        target: root
        property: "t"
        from: 0
        to: 1
        duration: Theme.anim.island
        easing.type: Easing.OutBack
    }

    component Tool: Rectangle {
        id: tool
        property string icon
        property string label: ""
        property string tip: ""
        property bool on: false
        property bool wide: on && label !== ""
        signal clicked
        height: 44
        width: wide ? row.implicitWidth + 32 : 44
        radius: on ? 22 : toolMouse.pressed ? 10 : 14
        color: on ? Colors.primary : toolMouse.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainerHigh
        scale: toolMouse.pressed ? 0.94 : 1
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
        Behavior on scale {
            Anim {
                type: "fast"
            }
        }
        Row {
            id: row
            anchors.centerIn: parent
            spacing: 6
            Icon {
                anchors.verticalCenter: parent.verticalCenter
                name: tool.icon
                fill: tool.on ? 1 : 0
                font.pixelSize: 22
                color: tool.on ? Colors.textOnPrimary : Colors.textOnSurface
            }
            Txt {
                anchors.verticalCenter: parent.verticalCenter
                visible: tool.wide
                text: tool.label
                font.weight: Font.DemiBold
                color: Colors.textOnPrimary
            }
        }
        MouseArea {
            id: toolMouse
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: tool.clicked()
        }

        Rectangle {
            visible: toolMouse.containsMouse && tool.tip !== ""
            anchors {
                horizontalCenter: parent.horizontalCenter
                bottom: parent.top
                bottomMargin: 14
            }
            width: tipText.implicitWidth + 20
            height: 28
            radius: 14
            color: Colors.surfaceContainerHighest
            Txt {
                id: tipText
                anchors.centerIn: parent
                text: tool.tip
                font.pixelSize: Theme.font.small
            }
        }
    }

    PanelWindow {
        visible: root.open
        screen: root.targetScreen
        anchors {
            top: true
            bottom: true
            left: true
            right: true
        }
        exclusionMode: ExclusionMode.Ignore
        color: root.frozen ? "black" : "transparent"
        WlrLayershell.layer: WlrLayer.Overlay
        WlrLayershell.namespace: "bar-capture"
        WlrLayershell.keyboardFocus: root.open ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None

        Item {
            id: stage
            anchors.fill: parent
            focus: true
            Component.onCompleted: forceActiveFocus()

            property real sx: 0
            property real sy: 0
            property real sw: 0
            property real sh: 0
            readonly property bool hasSel: sw > 1 && sh > 1
            property int hovered: -1

            readonly property real ratio: ({
                                               "1:1": 1,
                                               "4:3": 4 / 3,
                                               "16:9": 16 / 9,
                                               "9:16": 9 / 16,
                                               "3:2": 3 / 2
                                           })[root.cfg.ratio] ?? 0

            readonly property var pick: root.mode === "screen" ? {
                                                                     x: 0,
                                                                     y: 0,
                                                                     w: width,
                                                                     h: height
                                                                 } : root.mode === "window" ? (hovered >= 0 ? root.windows[hovered] : null) : hasSel
            ? {

                x: sx,
                y: sy,
                w: sw,
                h: sh
            } : null

            function go() {
                if (pick)
                root.capture(Math.round(pick.x), Math.round(pick.y), Math.round(pick.w), Math.round(pick.h));
            }
                function windowAt(x, y) {
                    return root.windows.findIndex(w => x >= w.x && x < w.x + w.w && y >= w.y && y < w.y + w.h);
                }
                    function clampSel() {
                        sw = Math.min(sw, width);
                        sh = Math.min(sh, height);
                        sx = Math.max(0, Math.min(width - sw, sx));
                        sy = Math.max(0, Math.min(height - sh, sy));
                    }

                        function drag(ax, ay, px, py) {
                            let w = Math.abs(px - ax), h = Math.abs(py - ay);
                            if (ratio > 0) {
                                if (w / Math.max(h, 1) > ratio)
                                w = h * ratio;
                                else
                                h = w / ratio;
                            }
                                sx = px < ax ? ax - w : ax;
                                sy = py < ay ? ay - h : ay;
                                sw = w;
                                sh = h;
                                clampSel();
                            }

                                Keys.onPressed: e => {
                                    const k = e.key, step = (e.modifiers & Qt.ShiftModifier) ? 10 : 1, grow = e.modifiers & Qt.AltModifier;
                                    const arrows = {
                                        [Qt.Key_Left]: [-1, 0],
                                        [Qt.Key_Right]: [1, 0],
                                        [Qt.Key_Up]: [0, -1],
                                        [Qt.Key_Down]: [0, 1]
                                    };
                                    if (k === Qt.Key_Escape)
                                        root.close();
                                    else if (k === Qt.Key_Return || k === Qt.Key_Enter || k === Qt.Key_Space)
                                        stage.go();
                                    else if (k === Qt.Key_R)
                                        root.setMode("region");
                                    else if (k === Qt.Key_W)
                                        root.setMode("window");
                                    else if (k === Qt.Key_S)
                                        root.setMode("screen");
                                    else if (k === Qt.Key_V)
                                        root.video = !root.video;
                                    else if (k === Qt.Key_D)
                                        delayChip.cycle();
                                    else if (arrows[k] && root.mode === "region" && stage.hasSel) {
                                        const [dx, dy] = arrows[k];
                                        if (grow) {
                                            stage.sw = Math.max(2, stage.sw + dx * step);
                                            stage.sh = Math.max(2, stage.sh + dy * step);
                                        } else {
                                            stage.sx += dx * step;
                                            stage.sy += dy * step;
                                        }
                                        stage.clampSel();
                                    } else
                                        return;
                                    e.accepted = true;
                                }

                                Image {
                                    id: shot
                                    anchors.fill: parent
                                    visible: root.frozen !== ""
                                    source: root.frozen ? "file://" + root.frozen : ""
                                    cache: false
                                    smooth: false
                                    fillMode: Image.Stretch
                                }

                                Item {
                                    id: hole
                                    readonly property var r: stage.pick ?? {
                                                                 x: 0,
                                                                 y: 0,
                                                                 w: 0,
                                                                 h: 0
                                                             }
                                    property real x0: r.x
                                    property real y0: r.y
                                    property real x1: r.x + r.w
                                    property real y1: r.y + r.h
                                    Behavior on x0 {
                                        enabled: root.mode === "window"
                                        Anim {
                                            type: "standard"
                                        }
                                    }
                                    Behavior on y0 {
                                        enabled: root.mode === "window"
                                        Anim {
                                            type: "standard"
                                        }
                                    }
                                    Behavior on x1 {
                                        enabled: root.mode === "window"
                                        Anim {
                                            type: "standard"
                                        }
                                    }
                                    Behavior on y1 {
                                        enabled: root.mode === "window"
                                        Anim {
                                            type: "standard"
                                        }
                                    }
                                    readonly property bool none: x1 - x0 < 1 || y1 - y0 < 1
                                }
                                readonly property color dim: Qt.rgba(0, 0, 0, 0.5 * Math.min(1, root.t))
                                Rectangle {
                                    x: 0
                                    y: 0
                                    width: parent.width
                                    height: hole.none ? parent.height : hole.y0
                                    color: stage.dim
                                }
                                Rectangle {
                                    visible: !hole.none
                                    x: 0
                                    y: hole.y1
                                    width: parent.width
                                    height: parent.height - hole.y1
                                    color: stage.dim
                                }
                                Rectangle {
                                    visible: !hole.none
                                    x: 0
                                    y: hole.y0
                                    width: hole.x0
                                    height: hole.y1 - hole.y0
                                    color: stage.dim
                                }
                                Rectangle {
                                    visible: !hole.none
                                    x: hole.x1
                                    y: hole.y0
                                    width: parent.width - hole.x1
                                    height: hole.y1 - hole.y0
                                    color: stage.dim
                                }

                                Repeater {
                                    model: root.mode === "region" && stage.hasSel ? 4 : 0
                                    Rectangle {
                                        required property int index
                                        readonly property bool vert: index < 2
                                        x: vert ? hole.x0 + (hole.x1 - hole.x0) * (index % 2 + 1) / 3 : hole.x0
                                        y: vert ? hole.y0 : hole.y0 + (hole.y1 - hole.y0) * (index % 2 + 1) / 3
                                        width: vert ? 1 : hole.x1 - hole.x0
                                        height: vert ? hole.y1 - hole.y0 : 1
                                        color: Qt.alpha(Colors.textOnSurface, 0.25)
                                    }
                                }

                                Rectangle {
                                    visible: !hole.none && root.mode !== "screen"
                                    x: hole.x0 - 2
                                    y: hole.y0 - 2
                                    width: hole.x1 - hole.x0 + 4
                                    height: hole.y1 - hole.y0 + 4
                                    color: "transparent"
                                    border.width: 2
                                    border.color: root.video ? Colors.error : Colors.primary
                                    Behavior on border.color {
                                        ColorAnimation {
                                            duration: Theme.anim.medium
                                        }
                                    }
                                    radius: root.mode === "window" ? 10 : 2
                                }

                                Rectangle {
                                    visible: !hole.none && root.mode !== "screen"
                                    readonly property bool inside: hole.y0 < 48
                                    x: Math.max(8, Math.min(stage.width - width - 8, hole.x0 + (inside ? 10 : 0)))
                                    y: inside ? hole.y0 + 10 : hole.y0 - height - 10
                                    width: badge.implicitWidth + 20
                                    height: 30
                                    radius: 15
                                    color: root.video ? Colors.errorContainer : Colors.primary
                                    Txt {
                                        id: badge
                                        anchors.centerIn: parent
                                        text: Math.round((hole.x1 - hole.x0) * root.scale) + " × " + Math.round((hole.y1 - hole.y0)
                                                                                                                * root.scale) + (
                                                  stage.ratio > 0 && root.mode === "region" ? "  ·  " + root.cfg.ratio : "") + (root.mode === "window"
                                                                                                                                && stage.hovered
                                                                                                                                >= 0 ? "  ·  "
                                                                                                                                       + root.windows[stage.hovered].title :
                                                                                                                                       "")
                                        font.pixelSize: Theme.font.small
                                        font.weight: Font.DemiBold
                                        color: root.video ? Colors.textOnErrorContainer : Colors.textOnPrimary
                                        elide: Text.ElideRight
                                        width: Math.min(implicitWidth, 420)
                                    }
                                }

                                Rectangle {
                                    visible: root.mode === "region" && !stage.hasSel && pointer.containsMouse
                                    x: pointer.mouseX
                                    width: 1
                                    height: parent.height
                                    color: Qt.alpha(Colors.primary, 0.6)
                                }
                                Rectangle {
                                    visible: root.mode === "region" && !stage.hasSel && pointer.containsMouse
                                    y: pointer.mouseY
                                    height: 1
                                    width: parent.width
                                    color: Qt.alpha(Colors.primary, 0.6)
                                }

                                MouseArea {
                                    id: pointer
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    cursorShape: root.mode === "region" ? (inside(mouseX, mouseY) ? Qt.SizeAllCursor : Qt.CrossCursor) :
                                                                          Qt.PointingHandCursor

                                    property real ax: 0
                                    property real ay: 0
                                    property bool moving: false
                                    property real ox: 0
                                    property real oy: 0
                                    function inside(x, y) {
                                        return stage.hasSel && x >= stage.sx && x <= stage.sx + stage.sw && y >= stage.sy && y <= stage.sy
                                                + stage.sh;
                                    }
                                    onPositionChanged: e => {
                                        if (root.mode === "window") {
                                            stage.hovered = stage.windowAt(e.x, e.y);
                                            return;
                                        }
                                        if (root.mode !== "region" || !pressed)
                                            return;
                                        if (moving) {
                                            stage.sx = e.x - ox;
                                            stage.sy = e.y - oy;
                                            stage.clampSel();
                                        } else
                                            stage.drag(ax, ay, e.x, e.y);
                                    }
                                    onPressed: e => {
                                        if (root.mode !== "region")
                                            return;
                                        moving = inside(e.x, e.y);
                                        if (moving) {
                                            ox = e.x - stage.sx;
                                            oy = e.y - stage.sy;
                                        } else {
                                            ax = e.x;
                                            ay = e.y;
                                            stage.sx = e.x;
                                            stage.sy = e.y;
                                            stage.sw = 0;
                                            stage.sh = 0;
                                        }
                                    }
                                    onClicked: if (root.mode !== "region")
                                                   stage.go()
                                    onDoubleClicked: e => {
                                        if (root.mode === "region" && inside(e.x, e.y))
                                            stage.go();
                                    }
                                }

                                Repeater {
                                    model: root.mode === "region" && stage.hasSel ? 4 : 0
                                    Item {
                                        id: handle
                                        required property int index
                                        readonly property bool atRight: index === 1 || index === 3
                                        readonly property bool atBottom: index >= 2
                                        x: (atRight ? stage.sx + stage.sw : stage.sx) - 12
                                        y: (atBottom ? stage.sy + stage.sh : stage.sy) - 12
                                        width: 24
                                        height: 24
                                        Rectangle {
                                            anchors.centerIn: parent
                                            width: hMouse.containsMouse || hMouse.pressed ? 20 : 14
                                            height: width
                                            radius: width / 2
                                            color: Colors.primary
                                            border.width: 3
                                            border.color: Colors.textOnPrimary
                                            Behavior on width {
                                                Anim {
                                                    type: "island"
                                                }
                                            }
                                        }
                                        MouseArea {
                                            id: hMouse
                                            anchors.fill: parent
                                            hoverEnabled: true
                                            preventStealing: true
                                            cursorShape: (handle.atRight !== handle.atBottom) ? Qt.SizeBDiagCursor : Qt.SizeFDiagCursor
                                            property real fx: 0
                                            property real fy: 0
                                            onPressed: {
                                                fx = handle.atRight ? stage.sx : stage.sx + stage.sw;
                                                fy = handle.atBottom ? stage.sy : stage.sy + stage.sh;
                                            }
                                            onPositionChanged: e => {
                                                if (!pressed)
                                                    return;
                                                const p = mapToItem(stage, e.x, e.y);
                                                stage.drag(fx, fy, Math.max(0, Math.min(stage.width, p.x)), Math.max(0, Math.min(
                                                                                                                         stage.height,
                                                                                                                         p.y)));
                                            }
                                        }
                                    }
                                }

                                Rectangle {
                                    id: loupe
                                    readonly property int zoom: 6
                                    visible: root.cfg.loupe && root.frozen !== "" && root.mode === "region" && pointer.containsMouse
                                    width: 132
                                    height: 132
                                    radius: 66
                                    x: Math.min(stage.width - width - 8, pointer.mouseX + 28)
                                    y: Math.min(stage.height - height - 8, pointer.mouseY + 28)
                                    color: Colors.surface
                                    border.width: 3
                                    border.color: Colors.primary
                                    clip: true
                                    Image {
                                        source: shot.source
                                        cache: false
                                        smooth: false
                                        width: stage.width * loupe.zoom
                                        height: stage.height * loupe.zoom
                                        x: loupe.width / 2 - pointer.mouseX * loupe.zoom
                                        y: loupe.height / 2 - pointer.mouseY * loupe.zoom
                                    }
                                    Rectangle {
                                        anchors.centerIn: parent
                                        width: loupe.zoom
                                        height: loupe.zoom
                                        color: "transparent"
                                        border.width: 1
                                        border.color: Colors.primary
                                    }
                                    Rectangle {
                                        anchors {
                                            horizontalCenter: parent.horizontalCenter
                                            bottom: parent.bottom
                                            bottomMargin: 10
                                        }
                                        width: coord.implicitWidth + 12
                                        height: 20
                                        radius: 10
                                        color: Colors.surfaceContainerHighest
                                        Txt {
                                            id: coord
                                            anchors.centerIn: parent
                                            font.pixelSize: 10
                                            text: Math.round(pointer.mouseX * root.scale) + ", " + Math.round(pointer.mouseY * root.scale)
                                        }
                                    }
                                }

                                Rectangle {
                                    anchors {
                                        horizontalCenter: parent.horizontalCenter
                                        top: parent.top
                                        topMargin: 24 + (1 - root.t) * -40
                                    }
                                    width: hint.implicitWidth + 32
                                    height: 36
                                    radius: 18
                                    color: Colors.surfaceContainer
                                    opacity: Math.min(1, root.t) * (pointer.pressed ? 0 : 1)
                                    Behavior on opacity {
                                        Anim {
                                            type: "fast"
                                        }
                                    }
                                    Txt {
                                        id: hint
                                        anchors.centerIn: parent
                                        font.pixelSize: Theme.font.small
                                        color: Colors.textOnSurfaceVariant
                                        text: (root.video ? "Recording  ·  " : "") + (root.mode === "region" ? (stage.hasSel
                                                                                                                ? "Drag to move · corners resize · arrows nudge (Shift ×10, Alt resizes) · Enter to "
                                                                                                                  + (root.video ? "start" :
                                                                                                                                  "take") : "Drag to select an area") :
                                                                                                               root.mode === "window"
                                                                                                               ? "Click a window" :
                                                                                                                 "Click anywhere to " + (
                                                                                                                     root.video ? "record" :
                                                                                                                                  "take") + " the whole screen")
                                              + "   ·   V photo / video   ·   Esc cancel"
                                    }
                                }

                                Rectangle {
                                    id: bar
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    y: parent.height - height - 32 + (1 - root.t) * 80
                                    width: tools.implicitWidth + 16
                                    height: 64
                                    radius: 32
                                    color: Colors.surfaceContainer
                                    opacity: Math.min(1, root.t) * (pointer.pressed ? 0.25 : 1)
                                    Behavior on opacity {
                                        Anim {
                                            type: "fast"
                                        }
                                    }
                                    Behavior on width {
                                        Anim {
                                            type: "island"
                                        }
                                    }
                                    MouseArea {
                                        anchors.fill: parent
                                    }

                                    Row {
                                        id: tools
                                        anchors.centerIn: parent
                                        spacing: 4

                                        Rectangle {
                                            id: pv
                                            anchors.verticalCenter: parent.verticalCenter
                                            width: 96
                                            height: 44
                                            radius: 22
                                            color: Colors.surfaceContainerHigh
                                            Rectangle {
                                                x: root.video ? parent.width / 2 : 0
                                                width: parent.width / 2
                                                height: parent.height
                                                radius: 22
                                                color: root.video ? Colors.error : Colors.primary
                                                Behavior on x {
                                                    Anim {
                                                        type: "island"
                                                    }
                                                }
                                                Behavior on color {
                                                    ColorAnimation {
                                                        duration: Theme.anim.medium
                                                    }
                                                }
                                            }
                                            Row {
                                                anchors.fill: parent
                                                Repeater {
                                                    model: [
                                                        {
                                                            icon: "photo_camera",
                                                            vid: false
                                                        },
                                                        {
                                                            icon: "videocam",
                                                            vid: true
                                                        }
                                                    ]
                                                    Item {
                                                        required property var modelData
                                                        width: pv.width / 2
                                                        height: pv.height
                                                        Icon {
                                                            anchors.centerIn: parent
                                                            name: parent.modelData.icon
                                                            fill: root.video === parent.modelData.vid ? 1 : 0
                                                            font.pixelSize: 22
                                                            color: root.video === parent.modelData.vid ? Colors.surface :
                                                                                                         Colors.textOnSurfaceVariant
                                                        }
                                                        MouseArea {
                                                            anchors.fill: parent
                                                            cursorShape: Qt.PointingHandCursor
                                                            onClicked: root.video = parent.modelData.vid
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        Item {
                                            width: 6
                                            height: 1
                                        }

                                        Tool {
                                            anchors.verticalCenter: parent.verticalCenter
                                            icon: "screenshot_region"
                                            label: "Region"
                                            on: root.mode === "region"
                                            onClicked: root.setMode("region")
                                        }
                                        Tool {
                                            anchors.verticalCenter: parent.verticalCenter
                                            icon: "select_window"
                                            label: "Window"
                                            on: root.mode === "window"
                                            onClicked: root.setMode("window")
                                        }
                                        Tool {
                                            anchors.verticalCenter: parent.verticalCenter
                                            icon: "fullscreen"
                                            label: "Screen"
                                            on: root.mode === "screen"
                                            onClicked: root.setMode("screen")
                                        }

                                        Rectangle {
                                            anchors.verticalCenter: parent.verticalCenter
                                            width: 1
                                            height: 28
                                            color: Colors.outlineVariant
                                        }
                                        Item {
                                            width: 6
                                            height: 1
                                        }

                                        Tool {
                                            visible: root.mode === "region"
                                            anchors.verticalCenter: parent.verticalCenter
                                            readonly property var ratios: ["free", "1:1", "4:3", "3:2", "16:9", "9:16"]
                                            icon: "aspect_ratio"
                                            label: root.cfg.ratio
                                            on: root.cfg.ratio !== "free"
                                            tip: "Aspect ratio"
                                            onClicked: Config.shot.ratio = ratios[(ratios.indexOf(root.cfg.ratio) + 1) % ratios.length]
                                        }

                                        Tool {
                                            visible: !root.video
                                            anchors.verticalCenter: parent.verticalCenter
                                            icon: "content_copy"
                                            tip: "Copy"
                                            on: root.cfg.copy
                                            onClicked: Config.shot.copy = !Config.shot.copy
                                        }
                                        Tool {
                                            visible: !root.video
                                            anchors.verticalCenter: parent.verticalCenter
                                            icon: "save"
                                            tip: "Save"
                                            on: root.cfg.save
                                            onClicked: Config.shot.save = !Config.shot.save
                                        }
                                        Tool {
                                            visible: !root.video
                                            anchors.verticalCenter: parent.verticalCenter
                                            icon: "edit"
                                            tip: "Edit afterwards"
                                            on: root.cfg.edit
                                            onClicked: Config.shot.edit = !Config.shot.edit
                                        }
                                        Tool {
                                            id: delayChip
                                            visible: !root.video
                                            anchors.verticalCenter: parent.verticalCenter
                                            readonly property var steps: [0, 3, 5, 10]
                                            function cycle() {
                                                Config.shot.delay = steps[(steps.indexOf(root.cfg.delay) + 1) % steps.length];
                                            }
                                            icon: "timer"
                                            label: root.cfg.delay + " s"
                                            tip: "Delay"
                                            on: root.cfg.delay > 0
                                            onClicked: cycle()
                                        }
                                        Tool {
                                            visible: root.video
                                            anchors.verticalCenter: parent.verticalCenter
                                            icon: Config.record.desktop ? "volume_up" : "volume_off"
                                            tip: "PC sound"
                                            on: Config.record.desktop
                                            onClicked: Config.record.desktop = !Config.record.desktop
                                        }
                                        Tool {
                                            visible: root.video
                                            anchors.verticalCenter: parent.verticalCenter
                                            icon: Config.record.mic ? "mic" : "mic_off"
                                            tip: "Microphone"
                                            on: Config.record.mic
                                            onClicked: Config.record.mic = !Config.record.mic
                                        }
                                        Tool {
                                            visible: root.video
                                            anchors.verticalCenter: parent.verticalCenter
                                            readonly property var steps: [30, 60, 120]
                                            icon: "speed"
                                            label: Config.record.fps + " fps"
                                            on: true
                                            tip: "Frame rate"
                                            onClicked: Config.record.fps = steps[(steps.indexOf(Config.record.fps) + 1) % steps.length]
                                        }
                                        Tool {
                                            anchors.verticalCenter: parent.verticalCenter
                                            icon: "arrow_selector_tool"
                                            tip: "Show the pointer"
                                            on: root.video ? Config.record.cursor : root.cfg.cursor
                                            onClicked: root.video ? Config.record.cursor = !Config.record.cursor : Config.shot.cursor =
                                                                    !Config.shot.cursor
                                        }

                                        Item {
                                            width: 6
                                            height: 1
                                        }

                                        Item {
                                            anchors.verticalCenter: parent.verticalCenter
                                            width: 52
                                            height: 52
                                            MaterialShape {
                                                anchors.fill: parent
                                                implicitSize: 52
                                                shape: !stage.pick ? MaterialShape.Circle : takeMouse.containsMouse ? MaterialShape.Sunny :
                                                                                                                      MaterialShape.Cookie9Sided

                                                color: !stage.pick ? Colors.surfaceContainerHighest : root.video ? Colors.error :
                                                                                                                   Colors.primary

                                                scale: takeMouse.pressed ? 0.86 : 1
                                                animationDuration: Theme.anim.island
                                                Behavior on scale {
                                                    Anim {
                                                        type: "island"
                                                    }
                                                }
                                                Behavior on color {
                                                    ColorAnimation {
                                                        duration: Theme.anim.fast
                                                    }
                                                }
                                            }
                                            Icon {
                                                anchors.centerIn: parent
                                                name: root.video ? "fiber_manual_record" : "photo_camera"
                                                fill: 1
                                                font.pixelSize: 24
                                                color: !stage.pick ? Colors.textOnSurfaceVariant : Colors.surface
                                            }
                                            MouseArea {
                                                id: takeMouse
                                                anchors.fill: parent
                                                hoverEnabled: true
                                                cursorShape: Qt.PointingHandCursor
                                                onClicked: stage.go()
                                            }
                                        }
                                        IconButton {
                                            anchors.verticalCenter: parent.verticalCenter
                                            size: 44
                                            icon: "close"
                                            onClicked: root.close()
                                        }
                                    }
                                }
                            }
                        }
                    }
