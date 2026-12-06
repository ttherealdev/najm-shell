import QtQuick
import QtQuick.Effects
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
            name: "Red",
            color: "#f4511e",
            test: h => h >= 345 || h < 15
        },
        {
            key: "orange",
            name: "Orange",
            color: "#ffa000",
            test: h => h >= 15 && h < 45
        },
        {
            key: "yellow",
            name: "Yellow",
            color: "#fdd835",
            test: h => h >= 45 && h < 75
        },
        {
            key: "green",
            name: "Green",
            color: "#43a047",
            test: h => h >= 75 && h < 165
        },
        {
            key: "blue",
            name: "Blue",
            color: "#42a5f5",
            test: h => h >= 165 && h < 255
        },
        {
            key: "purple",
            name: "Purple",
            color: "#8e24aa",
            test: h => h >= 255 && h < 300
        },
        {
            key: "pink",
            name: "Pink",
            color: "#f06292",
            test: h => h >= 300 && h < 345
        },
        {
            key: "grey",
            name: "Mono",
            color: "#9e9e9e",
            test: h => h === null || h === undefined
        }
    ]
    readonly property var toneNow: tones.find(t => t.key === tone) ?? null
    readonly property var items: {
        const t = toneNow, q = search.toLowerCase().trim();
        return Wallpaper.list.filter(w => (!kind || w.kind === kind) && (!t || t.test(w.hue)) && (!q || w.name.toLowerCase().includes(q)));
    }
        property int index: 0
        readonly property var focused: items[index] ?? null

        onItemsChanged: {
        const i = items.findIndex(w => w.path === Wallpaper.path);
        index = Math.max(0, i);
        Qt.callLater(win.snap);
    }

        function snap() {
        view.currentIndex = index;
        view.positionViewAtIndex(index, ListView.SnapPosition);
    }
        onIndexChanged: view.currentIndex = index
        function move(d) {
        const n = items.length;
        if (n)
        index = ((index + d) % n + n) % n;
    }

        onFocusedChanged: previewSoon.restart()
        Timer {
        id: previewSoon
        interval: 200
        onTriggered: Wallpaper.preview = Config.launcher.wallPreview && win.focused && win.focused.path !== Wallpaper.path
        ? win.focused.path : ""
    }

        function apply() {
        if (focused) {
        Wallpaper.set(focused.path);
        leave();
    }
    }
        function cancel() {
        Wallpaper.preview = "";
        leave();
    }
        function leave() {
        leaving = true;
        shown = false;
        closeSoon.start();
    }
        property bool shown: false
        Component.onCompleted: Wallpaper.wanted += 1

        Timer {
        running: win.items.length > 0 && !win.leaving
        interval: 40
        onTriggered: win.shown = true
    }
        property bool leaving: false
        Timer {
        id: closeSoon
        interval: Theme.anim.medium
        onTriggered: win.finished()
    }

        Item {
        id: stage
        anchors.fill: parent
        focus: true
        opacity: win.shown ? 1 : 0
        Behavior on opacity {
        Anim {
        type: "fast"
    }
    }

        Keys.onPressed: e => {
        if (e.key === Qt.Key_Escape) {
        if (win.search)
        win.search = "";
        else
        win.cancel();
    } else if (e.key === Qt.Key_Left || e.key === Qt.Key_Up)
        win.move(-1);
        else if (e.key === Qt.Key_Right || e.key === Qt.Key_Down || e.key === Qt.Key_Tab)
        win.move(1);
        else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter)
        win.apply();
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
    }
        WheelHandler {
        property real acc: 0
        onWheel: e => {
        acc += e.angleDelta.y + e.angleDelta.x;
        if (Math.abs(acc) < 120)
        return;
        win.move(acc < 0 ? 1 : -1);
        acc = 0;
    }
    }

        readonly property real itemWidth: 400
        readonly property real itemHeight: 420
        readonly property real skew: -0.35
        readonly property real centreOffset: skew * itemHeight / 2

        ListView {
        id: view
        anchors.fill: parent
        orientation: ListView.Horizontal
        spacing: 0
        clip: false
        interactive: false
        model: win.items
        Component.onCompleted: Qt.callLater(win.snap)
        cacheBuffer: stage.itemWidth * 3
        highlightRangeMode: ListView.StrictlyEnforceRange
        preferredHighlightBegin: width / 2 - (stage.itemWidth * 1.5 + 4) / 2 + stage.centreOffset
        preferredHighlightEnd: width / 2 + (stage.itemWidth * 1.5 + 4) / 2 + stage.centreOffset
        highlightMoveDuration: 400
        header: Item {
        width: Math.max(0, view.width / 2 - stage.itemWidth * 1.5 / 2 + stage.centreOffset)
    }
        footer: Item {
        width: Math.max(0, view.width / 2 - stage.itemWidth * 1.5 / 2 - stage.centreOffset)
    }

        delegate: Item {
        id: card
        required property var modelData
        required property int index
        readonly property bool big: index === win.index
        readonly property int rawDist: Math.abs(index - win.index)
        readonly property int dist: Math.min(6, rawDist)
        readonly property real sideScale: Math.max(0.58, Math.pow(0.88, Math.max(0, dist - 1)))
        readonly property real radius: {
        const r = 18, k = Math.min(1, Math.pow(r / 48, 2)), decay = Math.max(0.45, Math.pow(0.85, dist));
        return r * (1 - k * (1 - decay));
    }
        width: big ? stage.itemWidth * 1.5 + 4 : stage.itemWidth * 0.48 * sideScale
        height: big ? stage.itemHeight + 30 : stage.itemHeight * Math.max(0.62, Math.pow(0.90, Math.max(0, dist - 1)))
        anchors.verticalCenter: parent ? parent.verticalCenter : undefined
        anchors.verticalCenterOffset: 25
        z: big ? 100 : Math.max(1, 50 - rawDist)
        Behavior on width {
        NumberAnimation {
        duration: 400
        easing.type: Easing.OutCubic
    }
    }
        Behavior on height {
        NumberAnimation {
        duration: 400
        easing.type: Easing.OutCubic
    }
    }

        Item {
        id: slanted
        anchors.centerIn: parent
        anchors.horizontalCenterOffset: -(stage.skew * height) / 2
        width: parent.width
        height: parent.height
        transform: Matrix4x4 {
        matrix: Qt.matrix4x4(1, stage.skew, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1)
    }

        opacity: win.shown ? 1 : 0
        scale: !win.shown ? 0.9 : hover.containsMouse && !card.big ? 1.05 : 1
        anchors.verticalCenterOffset: win.shown ? (hover.containsMouse && !card.big ? -10 : 0) : 60
        Behavior on opacity {
        SequentialAnimation {
        PauseAnimation {
        duration: Math.min(card.rawDist, 6) * 35
    }
        NumberAnimation {
        duration: 320
        easing.type: Easing.OutCubic
    }
    }
    }
        Behavior on scale {
        NumberAnimation {
        duration: 260
        easing.type: Easing.OutCubic
    }
    }
        Behavior on anchors.verticalCenterOffset {
        SequentialAnimation {
        PauseAnimation {
        duration: hover.containsMouse ? 0 : Math.min(card.rawDist, 6) * 35
    }
        NumberAnimation {
        duration: 420
        easing.type: Easing.OutBack
        easing.overshoot: 1.2
    }
    }
    }

        MouseArea {
        id: hover
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: {
        win.index = card.index;
        win.apply();
    }
    }
        Item {
        anchors.fill: parent
        anchors.margins: 3
        Rectangle {
        id: mask
        anchors.fill: parent
        radius: card.radius
        visible: false
        layer.enabled: true
    }
        Item {
        anchors.fill: parent
        layer.enabled: true
        layer.effect: MultiEffect {
        maskEnabled: true
        maskSource: mask
    }
        Image {
        anchors.centerIn: parent
        anchors.horizontalCenterOffset: -50
        width: stage.itemWidth * 1.5 + (stage.itemHeight + 30) * Math.abs(stage.skew) + 50
        height: stage.itemHeight + 30
        fillMode: Image.PreserveAspectCrop

        source: card.big && card.modelData.kind !== "video" ? "file://" + card.modelData.path : card.modelData.thumb ? "file://"
        + card.modelData.thumb : ""
        sourceSize.width: Math.round(width)
        sourceSize.height: Math.round(height)
        asynchronous: true
        cache: true
        opacity: status === Image.Ready ? 1 : 0
        Behavior on opacity {
        NumberAnimation {
        duration: 250
        easing.type: Easing.OutCubic
    }
    }
        transform: Matrix4x4 {
        matrix: Qt.matrix4x4(1, -stage.skew, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1)
    }
    }

        Rectangle {
        anchors.fill: parent
        color: "black"
        opacity: card.big || hover.containsMouse ? 0 : Math.min(0.5, 0.12 * card.dist)
        Behavior on opacity {
        NumberAnimation {
        duration: 250
    }
    }
    }
        Icon {
        visible: card.modelData.kind === "video"
        anchors.centerIn: parent
        name: "play_arrow"
        font.pixelSize: card.big ? 30 : 20
        color: "white"
        transform: Matrix4x4 {
        matrix: Qt.matrix4x4(1, -stage.skew, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1)
    }
    }
    }
    }
    }
    }
    }

        Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: win.shown ? parent.height * 0.1 : parent.height * 0.1 - 30
        Behavior on anchors.bottomMargin {
        NumberAnimation {
        duration: 420
        easing.type: Easing.OutCubic
    }
    }
        width: info.implicitWidth + 36
        height: info.implicitHeight + 18
        radius: height / 2
        color: Colors.surfaceContainer
        Behavior on width {
        NumberAnimation {
        duration: 250
        easing.type: Easing.OutCubic
    }
    }
        Row {
        id: info
        anchors.centerIn: parent
        spacing: 10
        Icon {
        anchors.verticalCenter: parent.verticalCenter
        name: win.search ? "search" : win.focused?.kind === "video" ? "movie" : "image"
        font.pixelSize: 18
        color: Colors.primary
    }
        Txt {
        anchors.verticalCenter: parent.verticalCenter
        text: win.search ? "“" + win.search + "”  ·  " + (win.focused?.name ?? "nothing") : win.focused?.name ?? (Wallpaper.listing
        ? "Looking…" : "No wallpapers")
        font.weight: Font.Bold
    }
        Txt {
        anchors.verticalCenter: parent.verticalCenter
        visible: win.items.length > 0
        text: (win.index + 1) + " / " + win.items.length
        font.pixelSize: Theme.font.small
        color: Colors.textOnSurfaceVariant
    }
        Icon {
        anchors.verticalCenter: parent.verticalCenter
        visible: win.focused?.path === Wallpaper.path
        name: "check_circle"
        font.pixelSize: 16
        color: Colors.primary
    }
    }
    }
    }
    }
