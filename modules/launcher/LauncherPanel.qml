import QtQuick
import QtQuick.Layouts
import QtQuick.Effects
import M3Shapes
import Quickshell
import Quickshell.Widgets
import "../../components"
import "../../components/Wheel.js" as W
import "../../services"
import "../../theme"

Item {
    id: root

    property bool active: false
    signal closeRequested

    readonly property var results: Launcher.results
    readonly property bool walls: Launcher.wallMode
    readonly property bool commands: Launcher.listMode && !walls
    readonly property int columns: walls ? 3 : commands ? 1 : Theme.launcher.columns
    property int current: 0

    property string armedId: ""
    property int launchingIndex: -1
    property bool settled: false

    property real spin: 0
    NumberAnimation on spin {
        from: 0
        to: 360
        duration: 24000
        loops: Animation.Infinite
        running: root.active
    }

    implicitWidth: Theme.launcher.width
    implicitHeight: Theme.launcher.height

    function focusField() {
        field.forceActiveFocus();
    }
    function opened() {
        settled = false;
        armedId = "";
        launchingIndex = -1;
        current = 0;
        Launcher.reset();
        settleTimer.restart();
        Qt.callLater(focusField);
    }
    Timer {
        id: settleTimer
        interval: 600
        onTriggered: root.settled = true
    }

    property string resultsKey: ""
    onResultsChanged: {
        const key = results.map(r => r.id).join("|");
        if (key === resultsKey)
            return;
        resultsKey = key;
        current = 0;
        grid.scrollTo(0, false);
    }

    property real mx: -1
    property real my: -1
    function pointed(index, gx, gy) {
        if (gx === mx && gy === my)
            return;
        mx = gx;
        my = gy;
        current = index;
    }
    function move(d) {
        if (!results.length)
            return;
        current = Math.max(0, Math.min(results.length - 1, current + d));
    }

    function launch(i) {
        const item = results[i];
        if (!item || launchingIndex >= 0)
            return;
        if (item.confirm && armedId !== item.id) {
            armedId = item.id;
            disarm.restart();
            return;
        }
        current = i;
        launchingIndex = i;
        go.item = item;
        go.restart();
    }
    Timer {
        id: disarm
        interval: 3000
        onTriggered: root.armedId = ""
    }
    Timer {
        id: go
        property var item
        interval: 240
        onTriggered: {
            Launcher.activate(item);
            root.launchingIndex = -1;
        }
    }

    ColumnLayout {
        anchors {
            fill: parent
            margins: Theme.launcher.padding
        }
        spacing: Theme.spacing.md

        RowLayout {
            Layout.fillWidth: true
            spacing: Theme.spacing.sm
            Txt {
                text: root.walls ? "Wallpapers" : Launcher.schemeMode ? "Colour schemes" : Launcher.calcMode ? "Calculator" : Launcher.emojiMode ?
                                                                                                                       "Emoji" : Launcher.fileMode ?
                                                                                                                       "Files" : root.commands ?
                                                                                                                       "Commands" : Launcher.query
                                                                                                                       === "" ? "Apps" : "Results"
                font.pixelSize: 20
                font.weight: Font.Bold
            }
            Rectangle {
                implicitWidth: countTxt.implicitWidth + 16
                implicitHeight: 24
                radius: 12
                color: Colors.surfaceContainerHighest
                Txt {
                    id: countTxt
                    anchors.centerIn: parent
                    text: root.results.length
                    font.pixelSize: Theme.font.small
                    font.weight: Font.DemiBold
                    color: Colors.textOnSurfaceVariant
                }
            }
            Item {
                Layout.fillWidth: true
            }
            Repeater {
                model: root.walls ? [["← →", "browse"], ["Home End", "first · last"], ["↵", "set it"], ["Esc", "back"]] : root.commands
                                    ? (Launcher.calcMode || Launcher.emojiMode ? [["↵", "copy"], ["Esc", "back"]] : Launcher.fileMode ? [["↵", "open"], ["Esc", "back"]] : [["↵", "run"], ["Esc", "back"]]) : [["↵", "open"], [">", "commands"], [":", "emoji"], ["/", "files"], ["=", "maths"]]
                Row {
                    required property var modelData
                    spacing: 5
                    Rectangle {
                        anchors.verticalCenter: parent.verticalCenter
                        width: keyTxt.implicitWidth + 12
                        height: 22
                        radius: 7
                        color: Colors.surfaceContainerHighest
                        Txt {
                            id: keyTxt
                            anchors.centerIn: parent
                            text: modelData[0]
                            font.pixelSize: 11
                            font.weight: Font.Bold
                            color: Colors.textOnSurfaceVariant
                        }
                    }
                    Txt {
                        anchors.verticalCenter: parent.verticalCenter
                        text: modelData[1]
                        font.pixelSize: Theme.font.small
                        color: Colors.textOnSurfaceVariant
                        rightPadding: 6
                    }
                }
            }
        }

        GridView {
            id: grid
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            interactive: false
            model: root.walls ? [] : root.results
            visible: !root.walls
            cellWidth: width / root.columns
            cellHeight: root.walls ? Math.round(cellWidth * 0.62) + 34 : root.commands ? Theme.launcher.rowHeight + 4 :
                                                                                         Theme.launcher.cellHeight

            currentIndex: root.current
            onCurrentIndexChanged: reveal(currentIndex)

            NumberAnimation {
                id: scroller
                target: grid
                property: "contentY"
                duration: Theme.anim.slow
                easing.type: Easing.BezierSpline
                easing.bezierCurve: Theme.anim.emphasizedDecel
            }
            function scrollTo(y, animate) {
                const to = Math.max(0, Math.min(y, contentHeight - height));
                scroller.stop();
                if (!animate) {
                    contentY = to;
                    return;
                }
                if (Math.abs(to - contentY) < 1)
                    return;
                scroller.to = to;
                scroller.start();
            }
            function reveal(i) {
                const top = Math.floor(i / root.columns) * cellHeight;
                const bottom = top + cellHeight;
                const view = scroller.running ? scroller.to : contentY;
                if (top < view)
                    scrollTo(top, true);
                else if (bottom > view + height)
                    scrollTo(bottom - height, true);
            }
            function wheelBy(angle, pixels) {
                if (pixels !== 0) {
                    scroller.stop();
                    contentY = Math.max(0, Math.min(contentHeight - height, contentY - pixels));
                } else
                    scrollTo((scroller.running ? scroller.to : contentY) - angle / 120 * cellHeight, true);
            }
            WheelHandler {
                target: null
                onWheel: e => {
                    grid.wheelBy(e.angleDelta.y, W.touch(e) ? e.pixelDelta.y : 0);
                    e.accepted = true;
                }
            }

            highlightFollowsCurrentItem: false
            highlight: Rectangle {
                id: glide
                property real l: 0
                property real t: 0
                property real r: 0
                property real b: 0
                x: l
                y: t
                width: Math.max(0, r - l)
                height: Math.max(0, b - t)
                radius: root.commands ? height / 2 : Theme.radius.large + 4
                color: Colors.secondaryContainer
                visible: grid.count > 0

                function go(animate) {
                    const it = grid.currentItem;
                    if (!it)
                        return;
                    const ix = root.commands ? 0 : 6, iy = root.commands ? 0 : 2;
                    const tl = it.x + ix, tt = it.y + iy;
                    const tr = it.x + it.width - ix, tb = it.y + it.height - iy - (root.commands ? 4 : 0);
                    if (!animate || r - l <= 0) {
                        edges.stop();
                        l = tl;
                        t = tt;
                        r = tr;
                        b = tb;
                        return;
                    }
                    const lead = Theme.anim.medium, trail = Theme.anim.medium * 1.7;
                    aL.duration = tl < l ? lead : trail;
                    aR.duration = tr > r ? lead : trail;
                    aT.duration = tt < t ? lead : trail;
                    aB.duration = tb > b ? lead : trail;
                    aL.to = tl;
                    aR.to = tr;
                    aT.to = tt;
                    aB.to = tb;
                    edges.restart();
                }
                ParallelAnimation {
                    id: edges
                    NumberAnimation {
                        id: aL
                        target: glide
                        property: "l"
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: Theme.anim.emphasizedDecel
                    }
                    NumberAnimation {
                        id: aR
                        target: glide
                        property: "r"
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: Theme.anim.emphasizedDecel
                    }
                    NumberAnimation {
                        id: aT
                        target: glide
                        property: "t"
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: Theme.anim.emphasizedDecel
                    }
                    NumberAnimation {
                        id: aB
                        target: glide
                        property: "b"
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: Theme.anim.emphasizedDecel
                    }
                }
                Connections {
                    target: grid
                    function onCurrentItemChanged() {
                        glide.go(true);
                    }
                    function onCellWidthChanged() {
                        Qt.callLater(glide.go, false);
                    }
                    function onCellHeightChanged() {
                        Qt.callLater(glide.go, false);
                    }
                }
                Component.onCompleted: go(false)
            }

            delegate: Loader {
                id: cell
                required property var modelData
                required property int index
                width: grid.cellWidth
                height: grid.cellHeight
                sourceComponent: root.walls ? wallView : root.commands ? rowView : tileView

                Component {
                    id: wallView
                    WallTile {
                        modelData: cell.modelData
                        index: cell.index
                        selected: cell.index === root.current
                        launching: cell.index === root.launchingIndex
                        stagger: !root.settled
                        onHovered: (gx, gy) => root.pointed(cell.index, gx, gy)
                        onActivated: root.launch(cell.index)
                    }
                }

                Component {
                    id: tileView
                    AppTile {
                        modelData: cell.modelData
                        index: cell.index
                        selected: cell.index === root.current
                        armed: cell.modelData.id === root.armedId
                        launching: cell.index === root.launchingIndex
                        spin: root.spin
                        stagger: !root.settled
                        animate: Config.launcher.popIn
                        onHovered: (gx, gy) => root.pointed(cell.index, gx, gy)
                        onActivated: root.launch(cell.index)
                        onWheeled: (a, p) => grid.wheelBy(a, p)
                    }
                }
                Component {
                    id: rowView
                    Item {
                        id: row
                        readonly property bool on: cell.index === root.current
                        readonly property bool armed: cell.modelData.id === root.armedId
                        property real pop: Config.launcher.popIn ? 0 : 1
                        Component.onCompleted: if (Config.launcher.popIn)
                                                   rowIn.start()
                        SequentialAnimation {
                            id: rowIn
                            PauseAnimation {
                                duration: Math.min(cell.index, 16) * 18
                            }
                            NumberAnimation {
                                target: row
                                property: "pop"
                                to: 1
                                duration: Theme.anim.medium
                                easing.type: Easing.OutBack
                                easing.overshoot: 1.4
                            }
                        }
                        opacity: row.pop
                        transform: Translate {
                            x: (1 - row.pop) * -24
                        }

                        MaterialShape {
                            id: badge
                            x: 12
                            anchors.verticalCenter: parent.verticalCenter
                            anchors.verticalCenterOffset: -2
                            width: 40
                            height: 40
                            implicitSize: 40
                            shape: row.armed ? MaterialShape.Burst : row.on ? MaterialShape.Cookie9Sided : MaterialShape.Circle
                            rotation: row.on ? root.spin * 1.5 : 0
                            color: row.armed ? Colors.error : row.on ? Colors.primary : Colors.surfaceContainerHighest
                            scale: cell.index === root.launchingIndex ? 1.3 : 1
                            animationDuration: Theme.anim.island
                            animationEasing.type: Easing.OutBack
                            Behavior on color {
                                ColorAnimation {
                                    duration: Theme.anim.fast
                                }
                            }
                            Behavior on scale {
                                Anim {
                                    type: "island"
                                }
                            }
                            Icon {
                                visible: !cell.modelData.glyph
                                anchors.centerIn: parent
                                rotation: -parent.rotation
                                name: cell.modelData.icon
                                fill: row.on ? 1 : 0
                                font.pixelSize: 20
                                color: row.armed ? Colors.surface : row.on ? Colors.textOnPrimary : Colors.textOnSurface
                            }
                            Text {
                                visible: !!cell.modelData.glyph
                                anchors.centerIn: parent
                                rotation: -parent.rotation
                                text: cell.modelData.glyph ?? ""
                                font.family: Emoji.font
                                font.pixelSize: 24
                                renderType: Text.QtRendering
                            }
                        }
                        Column {
                            x: badge.x + badge.width + 14
                            anchors.verticalCenter: parent.verticalCenter
                            anchors.verticalCenterOffset: -2
                            width: parent.width - x - 40
                            Txt {
                                width: parent.width
                                text: row.armed ? "Press again to " + cell.modelData.name.toLowerCase() : cell.modelData.name
                                elide: Text.ElideRight
                                font.pixelSize: Theme.font.large
                                font.weight: row.on ? Font.DemiBold : Font.Medium
                                color: row.armed ? Colors.error : row.on ? Colors.textOnSecondaryContainer : Colors.textOnSurface
                            }
                            Txt {
                                width: parent.width
                                visible: text !== ""
                                text: cell.modelData.subtitle
                                elide: Text.ElideRight
                                font.pixelSize: Theme.font.small
                                color: row.on ? Colors.textOnSecondaryContainer : Colors.textOnSurfaceVariant
                            }
                        }
                        Icon {
                            anchors {
                                right: parent.right
                                rightMargin: 16
                                verticalCenter: parent.verticalCenter
                                verticalCenterOffset: -2
                            }
                            name: "keyboard_return"
                            font.pixelSize: 20
                            color: Colors.textOnSecondaryContainer
                            opacity: row.on ? 1 : 0
                            Behavior on opacity {
                                Anim {
                                    type: "fast"
                                }
                            }
                        }
                        MouseArea {
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onPositionChanged: m => {
                                const p = mapToGlobal(m.x, m.y);
                                root.pointed(cell.index, p.x, p.y);
                            }
                            onClicked: root.launch(cell.index)
                            onWheel: w => grid.wheelBy(w.angleDelta.y, W.touch(w) ? w.pixelDelta.y : 0)
                        }
                    }
                }
            }

            Column {
                anchors.centerIn: parent
                visible: grid.count === 0
                spacing: Theme.spacing.md
                MaterialShape {
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: 88
                    height: 88
                    implicitSize: 88
                    shape: MaterialShape.Ghostish
                    color: Colors.surfaceContainerHighest
                    rotation: root.spin
                    Icon {
                        anchors.centerIn: parent
                        rotation: -parent.rotation
                        name: "search_off"
                        font.pixelSize: 36
                        color: Colors.textOnSurfaceVariant
                    }
                }
                Txt {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: root.walls ? (Wallpaper.listing ? "Looking through your wallpapers…" :
                                                            "No wallpapers here. Folders: Settings → Wallpaper") : "No stars here for “"
                                       + Launcher.search + "”"
                    color: Colors.textOnSurfaceVariant
                }
            }
        }

        WallStrip {
            visible: root.walls
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.topMargin: 4
            clip: true
            dock: true
            itemW: 150
            itemH: 88
        }

        Item {
            Layout.fillWidth: true
            readonly property bool shown: Config.launcher.categories && !root.commands && !root.walls
            Layout.preferredHeight: shown ? 40 : 0
            opacity: shown ? 1 : 0
            clip: true
            Behavior on Layout.preferredHeight {
                Anim {
                    type: "standard"
                }
            }
            Behavior on opacity {
                Anim {
                    type: "fast"
                }
            }

            Flickable {
                id: chipFlick
                anchors.fill: parent
                contentWidth: chips.implicitWidth
                interactive: contentWidth > width
                flickableDirection: Flickable.HorizontalFlick
                clip: true
                readonly property real maxX: Math.max(0, contentWidth - width)
                function glide(x) {
                    chipGlide.stop();
                    chipGlide.to = Math.max(0, Math.min(maxX, x));
                    chipGlide.start();
                }
                NumberAnimation {
                    id: chipGlide
                    target: chipFlick
                    property: "contentX"
                    duration: 260
                    easing.type: Easing.OutCubic
                }
                WheelHandler {
                    acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
                    onWheel: e => {
                        const d = e.angleDelta.x !== 0 ? e.angleDelta.x : e.angleDelta.y;
                        chipFlick.glide((chipGlide.running ? chipGlide.to : chipFlick.contentX) - d * 0.9);
                    }
                }
                Connections {
                    target: Launcher
                    function onCategoryChanged() {
                        const i = Launcher.categories.findIndex(c => c.key === Launcher.category);
                        const it = chips.children[i];
                        if (!it)
                            return;
                        if (it.x < chipFlick.contentX + 8)
                            chipFlick.glide(it.x - 24);
                        else if (it.x + it.width > chipFlick.contentX + chipFlick.width - 8)
                            chipFlick.glide(it.x + it.width - chipFlick.width + 24);
                    }
                }
                Row {
                    id: chips
                    spacing: 6
                    Repeater {
                        model: Launcher.categories
                        Rectangle {
                            id: chip
                            required property var modelData
                            readonly property bool on: Launcher.category === modelData.key
                            width: chipRow.implicitWidth + 26
                            height: 36
                            radius: on ? 12 : 18
                            color: on ? Colors.primary : chipMouse.containsMouse ? Colors.surfaceContainerHighest :
                                                                                   Colors.surfaceContainerHigh

                            scale: chipMouse.pressed ? 0.94 : 1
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
                            Behavior on width {
                                Anim {
                                    type: "island"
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
                                    font.pixelSize: 18
                                    color: chip.on ? Colors.textOnPrimary : Colors.primary
                                }
                                Txt {
                                    anchors.verticalCenter: parent.verticalCenter
                                    text: chip.modelData.name
                                    font.weight: chip.on ? Font.Bold : Font.Medium
                                    color: chip.on ? Colors.textOnPrimary : Colors.textOnSurface
                                }
                            }
                            MouseArea {
                                id: chipMouse
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: {
                                    Launcher.category = chip.modelData.key;
                                    root.focusField();
                                }
                            }
                        }
                    }
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: Theme.launcher.fieldHeight
            radius: height / 2
            color: Colors.surfaceContainerHigh
            border.width: field.activeFocus ? 2 : 0
            border.color: Qt.alpha(Colors.primary, 0.5)

            MaterialShape {
                id: lens
                x: 8
                anchors.verticalCenter: parent.verticalCenter
                width: 44
                height: 44
                implicitSize: 44
                readonly property bool none: Launcher.search !== "" && root.results.length === 0
                shape: none ? MaterialShape.Ghostish : root.commands ? MaterialShape.Cookie6Sided : Launcher.query ? MaterialShape.Cookie9Sided :
                                                                                                                     MaterialShape.SoftBurst
                color: none ? Colors.errorContainer : root.commands ? Colors.tertiary : Colors.primary
                rotation: Launcher.query.length * 24
                animationDuration: Theme.anim.island
                animationEasing.type: Easing.OutBack
                Behavior on color {
                    ColorAnimation {
                        duration: Theme.anim.medium
                    }
                }
                Behavior on rotation {
                    Anim {
                        type: "island"
                    }
                }
                Icon {
                    anchors.centerIn: parent
                    rotation: -parent.rotation
                    name: lens.none ? "search_off" : root.commands ? "chevron_right" : "search"
                    fill: 1
                    font.pixelSize: 22
                    color: lens.none ? Colors.textOnErrorContainer : root.commands ? Colors.surface : Colors.textOnPrimary
                }
            }

            Input {
                id: field
                anchors {
                    left: lens.right
                    leftMargin: 14
                    right: modeChip.left
                    rightMargin: 10
                    verticalCenter: parent.verticalCenter
                }
                onTextChanged: if (text !== Launcher.query)
                                   Launcher.query = text
                Connections {
                    target: Launcher
                    function onQueryChanged() {
                        if (field.text !== Launcher.query)
                            field.text = Launcher.query;
                    }
                }
                color: Colors.textOnSurface
                font.family: Theme.font.family
                font.pixelSize: 19
                selectionColor: Colors.primary
                selectedTextColor: Colors.textOnPrimary
                clip: true
                Txt {
                    anchors.verticalCenter: parent.verticalCenter
                    visible: !field.text
                    text: "Search apps, or > for commands"
                    font.pixelSize: 19
                    color: Colors.textOnSurfaceVariant
                    opacity: 0.7
                }
                Keys.onPressed: e => {
                    if (root.walls) {
                        switch (e.key) {
                        case Qt.Key_Right:
                        case Qt.Key_Up:
                            Launcher.wallMove(1);
                            break;
                        case Qt.Key_Left:
                        case Qt.Key_Down:
                            Launcher.wallMove(-1);
                            break;
                        case Qt.Key_Home:
                            Launcher.wallJump(0);
                            break;
                        case Qt.Key_End:
                            Launcher.wallJump(Launcher.wallResults.length - 1);
                            break;
                        case Qt.Key_PageDown:
                            Launcher.wallJump(Launcher.wallIndex + 10);
                            break;
                        case Qt.Key_PageUp:
                            Launcher.wallJump(Launcher.wallIndex - 10);
                            break;
                        case Qt.Key_Return:
                        case Qt.Key_Enter:
                            Launcher.wallApply();
                            break;
                        case Qt.Key_Escape:
                            field.text = "";
                            break;
                        default:
                            return;
                        }
                        e.accepted = true;
                        return;
                    }
                    switch (e.key) {
                    case Qt.Key_Right:
                        if (field.cursorPosition < field.text.length)
                            return;
                        root.move(1);
                        break;
                    case Qt.Key_Left:
                        if (field.cursorPosition > 0)
                            return;
                        root.move(-1);
                        break;
                    case Qt.Key_Down:
                        root.walls ? root.move(-1) : root.move(root.columns);
                        break;
                    case Qt.Key_Up:
                        root.walls ? root.move(1) : root.move(-root.columns);
                        break;
                    case Qt.Key_PageDown:
                        root.move(root.columns * 3);
                        break;
                    case Qt.Key_PageUp:
                        root.move(-root.columns * 3);
                        break;
                    case Qt.Key_Tab:
                        Launcher.cycleCategory(1);
                        break;
                    case Qt.Key_Backtab:
                        Launcher.cycleCategory(-1);
                        break;
                    case Qt.Key_Return:
                    case Qt.Key_Enter:
                        root.launch(root.current);
                        break;
                    case Qt.Key_Escape:
                        if (field.text)
                            field.text = "";
                        else
                            root.closeRequested();
                        break;
                    default:
                        return;
                    }
                    e.accepted = true;
                }
            }

            Rectangle {
                id: modeChip
                anchors {
                    right: parent.right
                    rightMargin: 10
                    verticalCenter: parent.verticalCenter
                }
                width: modeRow.implicitWidth + 22
                height: 40
                radius: root.commands ? 12 : 20
                color: root.commands ? Colors.tertiary : modeMouse.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainer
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
                Behavior on width {
                    Anim {
                        type: "island"
                    }
                }
                Row {
                    id: modeRow
                    anchors.centerIn: parent
                    spacing: 6
                    Txt {
                        anchors.verticalCenter: parent.verticalCenter
                        text: ">"
                        font.pixelSize: 17
                        font.weight: Font.Black
                        color: root.commands ? Colors.surface : Colors.tertiary
                    }
                    Txt {
                        anchors.verticalCenter: parent.verticalCenter
                        text: root.commands ? "Commands" : "Commands"
                        font.weight: Font.DemiBold
                        color: root.commands ? Colors.surface : Colors.textOnSurface
                    }
                }
                MouseArea {
                    id: modeMouse
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: {
                        Launcher.query = root.commands ? Launcher.query.slice(1) : ">" + Launcher.query;
                        root.focusField();
                    }
                }
            }
        }
    }
}
