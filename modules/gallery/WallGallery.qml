// Slice view adapted from skwd-launch by liixini (MIT): https://github.com/liixini/skwd
import QtQuick
import QtQuick.Shapes
import QtQuick.Effects
import Quickshell
import Quickshell.Wayland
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
    property string search: ""
    readonly property var items: {
        const q = search.toLowerCase().trim();
        return Wallpaper.list.filter(w => (!kind || w.kind === kind) && (!q || w.name.toLowerCase().includes(q)));
    }

    property int index: 0
    readonly property var focused: items[index] ?? null
    property color accent: Wallpaper.palette[0] ?? Colors.primary
    Behavior on accent {
        ColorAnimation {
            duration: Theme.anim.slow
        }
    }

    readonly property string layoutMode: ["slices", "skewed", "grid"].includes(Config.wallpaper.pickerLayout) ? Config.wallpaper.pickerLayout :
                                                                                                         "slices"
    readonly property bool sliceMode: layoutMode !== "grid"
    readonly property real sliceH: Math.min(height * 0.42, 470)
    readonly property real expandedW: Math.round(sliceH * 16 / 9)
    readonly property real sliceW: Math.round(sliceH * 0.26)
    readonly property real sliceGap: 10
    readonly property int skew: layoutMode === "skewed" ? Math.round(sliceH * 0.09) : 0
    readonly property int stripCount: Math.max(1, Math.min(items.length, Math.floor((width * 0.94 - expandedW) / (sliceW + sliceGap)) + 1))
    readonly property real stripW: expandedW + (stripCount - 1) * (sliceW + sliceGap)
    readonly property int cols: items.length <= 4 ? Math.max(1, items.length) : items.length <= 9 ? 3 : 4
    readonly property real gap: 8
    readonly property real tileW: Math.min(340, (width * 0.68 - gap * (cols - 1)) / cols)
    readonly property real tileH: tileW * 9 / 16
    readonly property int rowsShown: Math.max(1, Math.min(Math.ceil(items.length / cols), Math.floor((height * 0.74 + gap) / (tileH + gap))))
    readonly property real gridW: cols * tileW + (cols - 1) * gap
    readonly property real gridH: rowsShown * tileH + (rowsShown - 1) * gap

    property real pos: 0
    property int target: 0
    property bool placed: false
    function wrap(i) {
        const n = items.length;
        return n ? ((i % n) + n) % n : 0;
    }
    function delta(i) {
        const n = items.length;
        let d = wrap(i - index);
        if (d > n / 2)
            d -= n;
        return d;
    }
    function goTo(t, instant) {
        target = t;
        index = wrap(t);
        if (instant) {
            slide.stop();
            pos = t;
        } else {
            slide.from = pos;
            slide.to = t;
            slide.restart();
        }
    }
    function select(i) {
        if (sliceMode)
            goTo(target + delta(i), false);
        else
            index = i;
    }
    NumberAnimation {
        id: slide
        target: win
        property: "pos"
        duration: 420
        easing.type: Easing.OutQuint
    }
    onItemsChanged: {
        const n = items.length;
        if (!n)
            return;
        const cur = items.findIndex(w => w.path === Wallpaper.path);
        const i = cur >= 0 && (!placed || search === "" && kind === "") ? cur : Math.min(index, n - 1);
        placed = true;
        goTo(i, true);
    }
    function move(d) {
        const n = items.length;
        if (!n)
            return;
        if (sliceMode)
            goTo(target + d, false);
        else
            index = Math.max(0, Math.min(n - 1, index + d));
    }
    function shuffle() {
        const n = items.length;
        if (n > 1) {
            let i = index;
            while (i === index)
                i = Math.floor(Math.random() * n);
            select(i);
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
        if (focused)
            Wallpaper.wantPalette(focused.path, focused.thumb);
    }
    Timer {
        id: previewSoon
        interval: 260
        onTriggered: Wallpaper.preview = ""
    }

    property bool shown: false
    property bool leaving: false
    function apply() {
        if (!focused || leaving)
            return;
        previewSoon.stop();
        const it = sliceMode ? strip.focusedCard() : view.tileAt(index);
        const c = it ? it.mapToItem(stage, it.width / 2, it.height / 2) : Qt.point(stage.width / 2, stage.height / 2);
        Wallpaper.set(focused.path, Qt.point(c.x / stage.width, c.y / stage.height));
        leave();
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
        interval: 380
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
            } else if (e.key === Qt.Key_L && (e.modifiers & Qt.ControlModifier))
                Config.wallpaper.pickerLayout = win.layoutMode === "slices" ? "skewed" : win.layoutMode === "skewed" ? "grid" : "slices";
            else if (e.key === Qt.Key_Left)
                win.move(-1);
            else if (e.key === Qt.Key_Right)
                win.move(1);
            else if (e.key === Qt.Key_Up)
                win.move(win.sliceMode ? -1 : -win.cols);
            else if (e.key === Qt.Key_Down)
                win.move(win.sliceMode ? 1 : win.cols);
            else if (e.key === Qt.Key_Home)
                win.index = 0;
            else if (e.key === Qt.Key_End)
                win.index = Math.max(0, win.items.length - 1);
            else if (e.key === Qt.Key_PageDown)
                win.move(win.cols * win.rowsShown);
            else if (e.key === Qt.Key_PageUp)
                win.move(-win.cols * win.rowsShown);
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

        Rectangle {
            anchors.fill: parent
            color: "black"
            opacity: win.shown ? 0.18 : 0
            Behavior on opacity {
                NumberAnimation {
                    duration: 300
                }
            }
        }
        MouseArea {
            anchors.fill: parent
            onClicked: win.cancel()
        }

        Item {
            id: board
            visible: !win.sliceMode
            width: win.gridW
            height: win.gridH
            anchors.centerIn: parent
            anchors.verticalCenterOffset: 14
            opacity: win.shown ? 1 : 0
            scale: win.shown ? 1 : 0.96
            Behavior on opacity {
                NumberAnimation {
                    duration: 260
                }
            }
            Behavior on scale {
                NumberAnimation {
                    duration: 380
                    easing.type: Easing.OutCubic
                }
            }

            MouseArea {
                anchors.fill: parent
                anchors.margins: -20
            }

            Flickable {
                id: view
                anchors.fill: parent
                anchors.margins: -6
                contentWidth: width
                contentHeight: Math.ceil(win.items.length / win.cols) * (win.tileH + win.gap) - win.gap + 12
                clip: true
                interactive: false
                function tileAt(i) {
                    for (const c of tiles.children)
                        if (c.idx === i)
                            return c;
                    return null;
                }
                function follow() {
                    const row = Math.floor(win.index / win.cols);
                    const top = row * (win.tileH + win.gap), bottom = top + win.tileH + 12;
                    let to = contentY;
                    if (top < contentY)
                        to = top;
                    else if (bottom > contentY + height)
                        to = bottom - height;
                    to = Math.max(0, Math.min(Math.max(0, contentHeight - height), to));
                    if (Math.abs(to - contentY) > 0.5) {
                        glide.from = contentY;
                        glide.to = to;
                        glide.restart();
                    }
                }
                NumberAnimation {
                    id: glide
                    target: view
                    property: "contentY"
                    duration: 340
                    easing.type: Easing.OutCubic
                }
                Connections {
                    target: win
                    function onIndexChanged() {
                        view.follow();
                    }
                    function onItemsChanged() {
                        Qt.callLater(view.follow);
                    }
                }
                SmoothWheel {
                    step: win.tileH + win.gap
                }

                Item {
                    id: tiles
                    x: 6
                    y: 6
                    width: win.gridW
                    height: view.contentHeight
                    Repeater {
                        model: win.items
                        Item {
                            id: tile
                            required property var modelData
                            required property int index
                            readonly property int idx: index
                            readonly property int col: index % win.cols
                            readonly property int row: Math.floor(index / win.cols)
                            readonly property bool on: index === win.index
                            readonly property bool current: modelData.path === Wallpaper.path
                            readonly property bool near: (row + 1) * (win.tileH + win.gap) > view.contentY - 300
                                                         && row * (win.tileH + win.gap) < view.contentY + view.height + 300
                            x: col * (win.tileW + win.gap)
                            y: row * (win.tileH + win.gap)
                            width: win.tileW
                            height: win.tileH
                            z: on ? 5 : 1

                            property real enter: 0
                            SequentialAnimation {
                                running: true
                                PauseAnimation {
                                    duration: Math.min(14, tile.col + Math.max(0, tile.row - Math.floor(view.contentY / (win.tileH + win.gap))))
                                              * 38
                                }
                                NumberAnimation {
                                    target: tile
                                    property: "enter"
                                    from: 0
                                    to: 1
                                    duration: 380
                                    easing.type: Easing.OutCubic
                                }
                            }
                            opacity: enter
                            transform: Translate {
                                y: (1 - tile.enter) * 26
                            }

                            Rectangle {
                                anchors.fill: parent
                                color: Qt.alpha("black", 0.4)
                            }
                            Image {
                                anchors.fill: parent
                                fillMode: Image.PreserveAspectCrop
                                source: tile.near && tile.modelData.thumb ? "file://" + tile.modelData.thumb : ""
                                sourceSize.width: 360
                                asynchronous: true
                            }
                            Rectangle {
                                anchors.fill: parent
                                color: "black"
                                opacity: tile.on ? 0 : hov.containsMouse ? 0.05 : 0.22
                                Behavior on opacity {
                                    NumberAnimation {
                                        duration: 180
                                    }
                                }
                            }
                            Rectangle {
                                visible: tile.modelData.kind === "video"
                                anchors {
                                    left: parent.left
                                    bottom: parent.bottom
                                    margins: 6
                                }
                                width: vidTxt.implicitWidth + 10
                                height: 16
                                color: Qt.alpha("black", 0.55)
                                border.width: 1
                                border.color: Qt.alpha("white", 0.35)
                                Txt {
                                    id: vidTxt
                                    anchors.centerIn: parent
                                    text: "VID"
                                    font.pixelSize: 9
                                    font.weight: Font.Bold
                                    font.letterSpacing: 1
                                    color: "white"
                                }
                            }
                            Rectangle {
                                visible: tile.current
                                anchors {
                                    right: parent.right
                                    top: parent.top
                                    margins: 7
                                }
                                width: 8
                                height: 8
                                radius: 4
                                color: win.accent
                                border.width: 1
                                border.color: Qt.alpha("black", 0.4)
                            }
                            Rectangle {
                                anchors.fill: parent
                                anchors.margins: -3
                                color: "transparent"
                                border.width: 2
                                border.color: "white"
                                opacity: tile.on ? 1 : 0
                                Behavior on opacity {
                                    NumberAnimation {
                                        duration: 140
                                    }
                                }
                            }
                            MouseArea {
                                id: hov
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: tile.on ? win.apply() : win.select(tile.index)
                                onDoubleClicked: {
                                    win.index = tile.index;
                                    win.apply();
                                }
                            }
                        }
                    }
                }
            }
        }

        Item {
            id: strip
            visible: win.sliceMode
            width: parent.width
            height: win.sliceH
            y: Math.round(parent.height * 0.56 - height / 2) + (win.shown ? 0 : 60)
            opacity: win.shown ? 1 : 0
            Behavior on y {
                NumberAnimation {
                    duration: 420
                    easing.type: Easing.OutCubic
                }
            }
            Behavior on opacity {
                NumberAnimation {
                    duration: 260
                }
            }
            readonly property int reach: Math.ceil((width / 2 - win.expandedW / 2) / (win.sliceW + win.sliceGap)) + 2
            property real lastMouseX: -1
            property real lastMouseY: -1
            function focusedCard() {
                for (const c of children)
                    if (c.idx === win.index)
                        return c;
                return null;
            }
            function widthAt(t) {
                return win.sliceW + (win.expandedW - win.sliceW) * Math.max(0, 1 - Math.abs(t));
            }
            function centerOf(d) {
                const f = win.pos - Math.floor(win.pos), S = win.sliceW, g = win.sliceGap;
                const w0 = widthAt(-f), w1 = widthAt(1 - f);
                const c0 = width / 2 - f * ((w0 + w1) / 2 + g);
                const c1 = c0 + (w0 + w1) / 2 + g;
                const j = Math.round(d + f);
                if (j === 0)
                    return c0;
                if (j === 1)
                    return c1;
                if (j >= 2)
                    return c1 + (w1 + S) / 2 + g + (j - 2) * (S + g);
                return c0 - (w0 + S) / 2 - g + (j + 1) * (S + g);
            }
            WheelHandler {
                property real acc: 0
                onWheel: e => {
                    acc += e.angleDelta.y + e.angleDelta.x;
                    while (Math.abs(acc) >= 120) {
                        win.move(acc > 0 ? -1 : 1);
                        acc -= acc > 0 ? 120 : -120;
                    }
                }
            }
            Repeater {
                model: win.sliceMode ? win.items : []
                delegate: Item {
                id: d
                required property var modelData
                required property int index
                readonly property int idx: index
                readonly property real dist: {
                    const n = win.items.length;
                    let d = ((index - win.pos) % n + n) % n;
                    if (d > n / 2)
                        d -= n;
                    return d;
                }
                readonly property real focusAmt: Math.max(0, 1 - Math.abs(dist))
                readonly property bool isCurrent: index === win.index
                readonly property bool isHovered: ma.containsMouse
                readonly property bool current: modelData.path === Wallpaper.path
                readonly property real sk: win.skew
                readonly property real radius: win.layoutMode === "skewed" ? 10 : 18

                readonly property real tl: sk
                readonly property real tr: width
                readonly property real br: width - sk
                readonly property real bl: 0
                readonly property real slantSx: bl - tl
                readonly property real slantLen: Math.max(0.001, Math.sqrt(slantSx * slantSx + height * height))
                readonly property real rEff: Math.max(0, Math.min(radius, (tr - tl) / 2 - 1, slantLen / 2 - 1))
                readonly property real rUx: rEff * slantSx / slantLen
                readonly property real rUy: rEff * height / slantLen

                readonly property bool inReach: Math.abs(dist) <= strip.reach
                visible: inReach && opacity > 0.005
                width: strip.widthAt(dist)
                height: strip.height
                x: strip.centerOf(dist) - width / 2
                z: 100 - Math.min(99, Math.round(Math.abs(dist) * 4)) + (isHovered ? 2 : 0)

                readonly property real halfView: strip.width / 2
                readonly property real fullZone: Math.min(0.6, (win.expandedW / 2 + 2 * (win.sliceW + win.sliceGap)) / halfView)
                readonly property real edge: Math.abs(x + width / 2 - halfView) / halfView
                opacity: edge <= fullZone ? 1 : Math.max(0, 1 - (edge - fullZone) / (1.0 - fullZone))
                readonly property bool near: inReach && opacity > 0.01

                Item {
                    id: mask
                    anchors.fill: parent
                    visible: false
                    layer.enabled: d.near
                    layer.smooth: true
                    Shape {
                        anchors.fill: parent
                        antialiasing: true
                        preferredRendererType: Shape.CurveRenderer
                        Outline {
                            g: d
                            fillColor: "white"
                            strokeColor: "transparent"
                        }
                    }
                }

                Shape {
                    z: -1
                    x: 2 + 2 * d.focusAmt
                    y: 5 + 5 * d.focusAmt
                    width: d.width
                    height: d.height
                    opacity: 0.3 + 0.2 * d.focusAmt
                    Outline {
                        g: d
                        fillColor: "black"
                        strokeColor: "transparent"
                    }
                }

                Item {
                    id: pic
                    anchors.fill: parent
                    layer.enabled: d.near
                    layer.smooth: true
                    layer.effect: MultiEffect {
                        maskEnabled: true
                        maskSource: mask
                        maskThresholdMin: 0.3
                        maskSpreadAtMin: 0.3
                    }
                    Rectangle {
                        anchors.fill: parent
                        color: Qt.alpha(Colors.surfaceContainerHigh, 0.85)
                    }
                    Image {
                        anchors.fill: parent
                        source: d.near && d.modelData.thumb ? "file://" + d.modelData.thumb : ""
                        fillMode: Image.PreserveAspectCrop
                        asynchronous: true
                        sourceSize.width: 360
                    }
                    Image {
                        anchors.fill: parent
                        visible: status === Image.Ready
                        source: d.isCurrent && d.modelData.kind === "image" ? "file://" + d.modelData.path : ""
                        fillMode: Image.PreserveAspectCrop
                        asynchronous: true
                        sourceSize.width: Math.ceil(win.expandedW * 1.25)
                    }
                    Rectangle {
                        anchors.fill: parent
                        color: Qt.rgba(0, 0, 0, d.isHovered && !d.isCurrent ? 0.15 : 0.4 * (1 - d.focusAmt))
                    }
                }

                Shape {
                    anchors.fill: parent
                    antialiasing: true
                    preferredRendererType: Shape.CurveRenderer
                    Outline {
                        g: d
                        fillColor: "transparent"
                        strokeWidth: d.isCurrent ? 3 : 1
                        strokeColor: d.isCurrent ? Qt.alpha("white", 0.85) : d.isHovered ? Qt.alpha(win.accent, 0.5) : Qt.rgba(0, 0, 0, 0.6)
                    }
                }

                Rectangle {
                    anchors {
                        right: parent.right
                        rightMargin: 10 + d.sk * 0.1
                        bottom: parent.bottom
                        bottomMargin: 10
                    }
                    width: tag.implicitWidth + 10
                    height: 16
                    radius: 4
                    color: Qt.alpha("black", 0.55)
                    border.width: 1
                    border.color: Qt.alpha("white", 0.3)
                    Txt {
                        id: tag
                        anchors.centerIn: parent
                        text: d.modelData.kind === "video" ? "VID" : "PIC"
                        font.pixelSize: 9
                        font.weight: Font.Bold
                        font.letterSpacing: 1
                        color: "white"
                    }
                }
                Rectangle {
                    visible: d.current
                    anchors {
                        right: parent.right
                        rightMargin: 12
                        top: parent.top
                        topMargin: 12
                    }
                    width: 10
                    height: 10
                    radius: 5
                    color: win.accent
                    border.width: 1
                    border.color: Qt.alpha("black", 0.4)
                }

                Item {
                    anchors.bottom: parent.bottom
                    anchors.bottomMargin: 16
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: nameLbl.implicitWidth + 24
                    height: 24
                    z: 10
                    visible: d.isCurrent || d.isHovered
                    Rectangle {
                        anchors.fill: parent
                        radius: 12
                        color: Qt.rgba(0, 0, 0, 0.75)
                        border.width: 1
                        border.color: Qt.alpha(win.accent, 0.45)
                    }
                    Txt {
                        id: nameLbl
                        anchors.centerIn: parent
                        text: d.modelData.name.toUpperCase()
                        width: Math.min(implicitWidth, d.width - 48)
                        elide: Text.ElideRight
                        font.pixelSize: 11
                        font.weight: Font.Bold
                        font.letterSpacing: 0.5
                        color: Qt.lighter(win.accent, 1.35)
                    }
                }

                MouseArea {
                    id: ma
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onPositionChanged: m => {
                        const g = mapToItem(strip, m.x, m.y);
                        if (Math.abs(g.x - strip.lastMouseX) > 2 || Math.abs(g.y - strip.lastMouseY) > 2) {
                            strip.lastMouseX = g.x;
                            strip.lastMouseY = g.y;
                            if (!d.isCurrent && !slide.running)
                                win.select(d.index);
                        }
                    }
                    onClicked: d.isCurrent ? win.apply() : win.select(d.index)
                }
            }
            }
        }

        Row {
            visible: win.sliceMode && (win.search !== "" || win.kind !== "")
            anchors.horizontalCenter: strip.horizontalCenter
            anchors.top: strip.bottom
            anchors.topMargin: 22
            Rectangle {
                width: fRow.implicitWidth + 20
                height: 28
                radius: 14
                color: Qt.alpha("black", 0.6)
                Row {
                    id: fRow
                    anchors.centerIn: parent
                    spacing: 6
                    Icon {
                        anchors.verticalCenter: parent.verticalCenter
                        name: win.search ? "search" : win.kind === "video" ? "movie" : "image"
                        font.pixelSize: 15
                        color: "white"
                    }
                    Txt {
                        anchors.verticalCenter: parent.verticalCenter
                        text: [win.kind === "video" ? "Live" : win.kind === "image" ? "Pictures" : "", win.search].filter(x => x).join(" · ")
                            + "  ·  " + win.items.length
                        font.weight: Font.DemiBold
                        color: "white"
                    }
                }
            }
        }

        Txt {
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.verticalCenter: parent.verticalCenter
            visible: win.items.length === 0
            text: Wallpaper.listing ? "Looking through your folders…" : win.search ? "Nothing called “" + win.search + "”" :
                                                                                 "No wallpapers here yet"
            color: "white"
            font.pixelSize: Theme.font.large
            style: Text.Outline
            styleColor: Qt.alpha("black", 0.4)
        }

        Row {
            visible: !win.sliceMode
            anchors.horizontalCenter: board.horizontalCenter
            anchors.top: board.bottom
            anchors.topMargin: 20
            spacing: 10
            opacity: win.shown && win.items.length ? 1 : 0
            Behavior on opacity {
                NumberAnimation {
                    duration: 300
                }
            }
            Rectangle {
                visible: win.search !== "" || win.kind !== ""
                anchors.verticalCenter: parent.verticalCenter
                width: sRow.implicitWidth + 20
                height: 28
                radius: 14
                color: Qt.alpha("black", 0.55)
                Row {
                    id: sRow
                    anchors.centerIn: parent
                    spacing: 6
                    Icon {
                        anchors.verticalCenter: parent.verticalCenter
                        name: win.search ? "search" : win.kind === "video" ? "movie" : "image"
                        font.pixelSize: 15
                        color: "white"
                    }
                    Txt {
                        anchors.verticalCenter: parent.verticalCenter
                        text: [win.kind === "video" ? "Live" : win.kind === "image" ? "Pictures" : "", win.search].filter(x => x).join(" · ")
                        font.weight: Font.DemiBold
                        color: "white"
                    }
                }
            }
            Txt {
                anchors.verticalCenter: parent.verticalCenter
                text: win.focused ? win.focused.name : ""
                font.weight: Font.DemiBold
                color: "white"
                style: Text.Outline
                styleColor: Qt.alpha("black", 0.35)
            }
            Txt {
                anchors.verticalCenter: parent.verticalCenter
                text: (win.index + 1) + " / " + win.items.length
                font.pixelSize: Theme.font.small
                font.features: {
                    "tnum": 1
                }
                color: Qt.alpha("white", 0.75)
                style: Text.Outline
                styleColor: Qt.alpha("black", 0.35)
            }
        }
    }


    component Outline: ShapePath {
        property Item g
        startX: g.tl + g.rEff
        startY: 0
        PathLine {
            x: g.tr - g.rEff
            y: 0
        }
        PathQuad {
            x: g.tr + g.rUx
            y: g.rUy
            controlX: g.tr
            controlY: 0
        }
        PathLine {
            x: g.br - g.rUx
            y: g.height - g.rUy
        }
        PathQuad {
            x: g.br - g.rEff
            y: g.height
            controlX: g.br
            controlY: g.height
        }
        PathLine {
            x: g.bl + g.rEff
            y: g.height
        }
        PathQuad {
            x: g.bl - g.rUx
            y: g.height - g.rUy
            controlX: g.bl
            controlY: g.height
        }
        PathLine {
            x: g.tl + g.rUx
            y: g.rUy
        }
        PathQuad {
            x: g.tl + g.rEff
            y: 0
            controlX: g.tl
            controlY: 0
        }
    }

}
