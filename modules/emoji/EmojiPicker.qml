import QtQuick
import QtQuick.Layouts
import M3Shapes
import Quickshell
import Quickshell.Widgets
import "../../components"
import "../../services"
import "../../theme"

// Super + . : every emoji, with skin tones and recents, and a GIF search. Rises from the bottom like the clipboard.
Item {
    id: root

    property bool here: true
    readonly property bool shown: Emoji.open && here
    readonly property bool gif: Emoji.tab === "gif"
    function close() {
        Emoji.open = false;
    }

    readonly property int w: Math.min(width - 160, 860)
    readonly property int h: Math.min(height - 140, 540)
    readonly property var shape: !panel.visible ? null : {
        x: panel.x,
        y: panel.y,
        w: w,
        h: h,
        radius: 30,
        m: jelly.m
    }

    property real offsetScale: shown ? 0 : 1
    Behavior on offsetScale {
        NumberAnimation {
            duration: 520 * Theme.anim.k
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Theme.anim.expressiveSpatial
        }
    }
    JellyBody {
        id: jelly
        amount: 0.1
        running: panel.visible
        px: panel.x + panel.width / 2
        py: panel.y + panel.height / 2
    }
    property real spin: 0
    NumberAnimation on spin {
        from: 0
        to: 360
        duration: 24000
        loops: Animation.Infinite
        running: panel.visible
    }

    readonly property Item panelItem: panel
    Item {
        id: panel
        x: (root.width - root.w) / 2
        y: root.height - Theme.frame.size - root.h + (root.h + 20) * root.offsetScale
        width: root.w
        height: root.h
        visible: root.offsetScale < 1

        Item {
            id: body
            anchors.fill: parent
            opacity: 1 - root.offsetScale
            transform: Matrix4x4 {
                matrix: jelly.matrixAround(root.w / 2, root.h / 2)
            }

            ColumnLayout {
                anchors {
                    fill: parent
                    margins: 18
                }
                spacing: 12

                // ── Search · Emoji/GIFs · skin tone ──────────────────────
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10

                    Rectangle {
                        Layout.fillWidth: true
                        implicitHeight: 46
                        radius: 23
                        color: Colors.surfaceContainerHigh
                        RowLayout {
                            anchors {
                                fill: parent
                                leftMargin: 16
                                rightMargin: 12
                            }
                            spacing: 10
                            Icon {
                                name: root.gif ? "gif_box" : "search"
                                font.pixelSize: 20
                                color: Colors.primary
                            }
                            Input {
                                id: search
                                Layout.fillWidth: true
                                focus: root.shown
                                color: Colors.textOnSurface
                                font.family: Theme.font.family
                                font.pixelSize: Theme.font.normal
                                clip: true
                                text: Emoji.query
                                onTextChanged: Emoji.query = text
                                Txt {
                                    anchors.verticalCenter: parent.verticalCenter
                                    visible: search.text === ""
                                    text: root.gif ? (Emoji.gifReady ? "Search GIFs" : "GIF search needs a key, see below") :
                                                     "Search " + Emoji.all.length + " emoji, or :shortcode"
                                    color: Colors.textOnSurfaceVariant
                                    font.pixelSize: Theme.font.normal
                                }
                                Connections {
                                    target: Emoji
                                    function onOpenChanged() {
                                        if (Emoji.open) {
                                            search.text = "";
                                            Qt.callLater(() => search.forceActiveFocus());
                                        }
                                    }
                                }
                                Keys.onPressed: e => root.key(e)
                            }
                            Txt {
                                visible: !root.gif && Emoji.query !== ""
                                text: Emoji.count
                                font.pixelSize: Theme.font.small
                                color: Colors.textOnSurfaceVariant
                            }
                        }
                    }

                    // Emoji | GIFs
                    Rectangle {
                        implicitWidth: tabs.implicitWidth + 8
                        implicitHeight: 46
                        radius: 23
                        color: Colors.surfaceContainerHigh
                        Row {
                            id: tabs
                            anchors.centerIn: parent
                            spacing: 2
                            Repeater {
                                model: [["emoji", "Emoji", "mood"], ["gif", "GIFs", "gif"]]
                                Rectangle {
                                    id: tb
                                    required property var modelData
                                    readonly property bool on: Emoji.tab === modelData[0]
                                    width: tbRow.implicitWidth + 28
                                    height: 38
                                    radius: 19
                                    color: on ? Colors.primary : tbMouse.containsMouse ? Colors.surfaceContainerHighest : "transparent"
                                    Behavior on color {
                                        ColorAnimation {
                                            duration: Theme.anim.fast
                                        }
                                    }
                                    Row {
                                        id: tbRow
                                        anchors.centerIn: parent
                                        spacing: 6
                                        Icon {
                                            name: tb.modelData[2]
                                            fill: tb.on ? 1 : 0
                                            font.pixelSize: 18
                                            color: tb.on ? Colors.textOnPrimary : Colors.textOnSurface
                                        }
                                        Txt {
                                            text: tb.modelData[1]
                                            font.weight: Font.DemiBold
                                            color: tb.on ? Colors.textOnPrimary : Colors.textOnSurface
                                        }
                                    }
                                    MouseArea {
                                        id: tbMouse
                                        anchors.fill: parent
                                        hoverEnabled: true
                                        cursorShape: Qt.PointingHandCursor
                                        onClicked: {
                                            Emoji.tab = tb.modelData[0];
                                            search.forceActiveFocus();
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Skin tone: default + five
                    Rectangle {
                        visible: !root.gif
                        implicitWidth: tones.implicitWidth + 12
                        implicitHeight: 46
                        radius: 23
                        color: Colors.surfaceContainerHigh
                        Row {
                            id: tones
                            anchors.centerIn: parent
                            spacing: 3
                            Repeater {
                                model: ["#f7c843", "#f7dcc3", "#e3b993", "#c18a64", "#93603f", "#5a3c2c"]
                                Item {
                                    id: tone
                                    required property string modelData
                                    required property int index
                                    readonly property bool on: Config.emoji.skin === index
                                    width: 30
                                    height: 36
                                    MaterialShape {
                                        anchors.centerIn: parent
                                        implicitSize: tone.on ? 26 : 18
                                        width: implicitSize
                                        height: implicitSize
                                        shape: tone.on ? MaterialShape.Cookie6Sided : MaterialShape.Circle
                                        rotation: tone.on ? root.spin : 0
                                        color: tone.modelData
                                        animationDuration: Theme.anim.island
                                        Behavior on implicitSize {
                                            Anim {
                                                type: "island"
                                            }
                                        }
                                    }
                                    MouseArea {
                                        anchors.fill: parent
                                        cursorShape: Qt.PointingHandCursor
                                        onClicked: {
                                            Config.emoji.skin = tone.index;
                                            search.forceActiveFocus();
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // ── Emoji: category rail · grid · preview ──────────────────
                RowLayout {
                    visible: !root.gif
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 12

                    // Categories
                    Rectangle {
                        Layout.fillHeight: true
                        implicitWidth: 52
                        radius: 26
                        color: Colors.surfaceContainer
                        Column {
                            anchors.centerIn: parent
                            spacing: 2
                            Repeater {
                                model: Emoji.sections
                                Item {
                                    id: sec
                                    required property var modelData
                                    readonly property bool on: grid.atKey === modelData.key
                                    readonly property bool usable: Emoji.firstOf(modelData.key) >= 0
                                    width: 44
                                    height: Math.min(40, (panel.height - 140) / Emoji.sections.length)
                                    opacity: usable ? 1 : 0.35
                                    Rectangle {
                                        anchors.centerIn: parent
                                        width: 38
                                        height: Math.min(38, parent.height)
                                        radius: height / 2
                                        color: sec.on ? Colors.secondaryContainer : secMouse.containsMouse ? Colors.surfaceContainerHighest :
                                                                                                        "transparent"
                                        Behavior on color {
                                            ColorAnimation {
                                                duration: Theme.anim.fast
                                            }
                                        }
                                    }
                                    Icon {
                                        anchors.centerIn: parent
                                        name: sec.modelData.icon
                                        fill: sec.on ? 1 : 0
                                        font.pixelSize: 20
                                        color: sec.on ? Colors.textOnSecondaryContainer : Colors.textOnSurfaceVariant
                                    }
                                    MouseArea {
                                        id: secMouse
                                        anchors.fill: parent
                                        hoverEnabled: true
                                        enabled: sec.usable && Emoji.query === ""
                                        cursorShape: Qt.PointingHandCursor
                                        onClicked: {
                                            Emoji.current = Emoji.firstOf(sec.modelData.key);
                                            grid.jumpTo(sec.modelData.key);
                                            search.forceActiveFocus();
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Grid
                    Item {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        clip: true

                        Binding {
                            target: Emoji
                            property: "columns"
                            value: Math.max(6, Math.floor(grid.width / 52))
                        }
                        ListView {
                            id: grid
                            anchors.fill: parent
                            model: Emoji.rows
                            cacheBuffer: 600
                            boundsBehavior: Flickable.StopAtBounds
                            readonly property real cell: width / Emoji.columns
                            // The section at the top, for the rail
                            readonly property string atKey: {
                                const i = indexAt(10, contentY + 12);
                                return i >= 0 ? (Emoji.rows[i]?.key ?? "") : (Emoji.rows[0]?.key ?? "");
                            }
                            function jumpTo(key) {
                                const i = Emoji.rows.findIndex(r => r.head !== undefined && r.key === key);
                                if (i >= 0)
                                    positionViewAtIndex(i, ListView.Beginning);
                            }
                            Connections {
                                target: Emoji
                                function onCurrentChanged() {
                                    grid.positionViewAtIndex(Emoji.rowOf(Emoji.current), ListView.Contain);
                                }
                            }
                            SmoothWheel {}

                            delegate: Item {
                                id: rowItem
                                required property var modelData
                                required property int index
                                width: grid.width
                                height: modelData.head !== undefined ? (modelData.head === "" ? 0 : 34) : grid.cell

                                Txt {
                                    visible: rowItem.modelData.head !== undefined
                                    anchors {
                                        left: parent.left
                                        leftMargin: 6
                                        bottom: parent.bottom
                                        bottomMargin: 6
                                    }
                                    text: rowItem.modelData.head ?? ""
                                    font.pixelSize: Theme.font.small
                                    font.weight: Font.Bold
                                    color: Colors.primary
                                }
                                Row {
                                    visible: rowItem.modelData.items !== undefined
                                    Repeater {
                                        model: rowItem.modelData.items ?? []
                                        Item {
                                            id: cellItem
                                            required property var modelData
                                            required property int index
                                            readonly property int at: rowItem.modelData.start + index
                                            readonly property bool on: Emoji.current === at
                                            width: grid.cell
                                            height: grid.cell
                                            MaterialShape {
                                                anchors.centerIn: parent
                                                implicitSize: grid.cell - 4
                                                width: implicitSize
                                                height: implicitSize
                                                shape: cellItem.on ? MaterialShape.Cookie9Sided : MaterialShape.Circle
                                                rotation: cellItem.on ? root.spin : 0
                                                color: cellItem.on ? Colors.primaryContainer : cellMouse.containsMouse ?
                                                                         Colors.surfaceContainerHighest : "transparent"
                                                animationDuration: Theme.anim.island
                                            }
                                            Text {
                                                anchors.centerIn: parent
                                                text: Emoji.glyph(cellItem.modelData)
                                                font.family: Emoji.font
                                                font.pixelSize: Math.round(grid.cell * 0.56)
                                                renderType: Text.QtRendering
                                                scale: cellMouse.pressed ? 0.85 : cellItem.on || cellMouse.containsMouse ? 1.18 : 1
                                                Behavior on scale {
                                                    Anim {
                                                        type: "island"
                                                    }
                                                }
                                            }
                                            MouseArea {
                                                id: cellMouse
                                                anchors.fill: parent
                                                hoverEnabled: true
                                                cursorShape: Qt.PointingHandCursor
                                                acceptedButtons: Qt.LeftButton | Qt.RightButton
                                                onEntered: Emoji.current = cellItem.at
                                                onClicked: m => Emoji.pick(cellItem.modelData, m.button === Qt.RightButton || (m.modifiers
                                                                                                                                & Qt.ShiftModifier))
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        Txt {
                            anchors.centerIn: parent
                            visible: Emoji.loaded && Emoji.count === 0
                            text: "No emoji for “" + Emoji.query + "”"
                            color: Colors.textOnSurfaceVariant
                        }
                    }

                    // Preview
                    Rectangle {
                        id: prev
                        Layout.fillHeight: true
                        implicitWidth: 200
                        radius: 24
                        color: Colors.surfaceContainer
                        readonly property var e: Emoji.focused
                        ColumnLayout {
                            anchors {
                                fill: parent
                                margins: 16
                            }
                            spacing: 8
                            Item {
                                Layout.fillWidth: true
                                implicitHeight: 112
                                Text {
                                    anchors.centerIn: parent
                                    text: Emoji.glyph(prev.e)
                                    font.family: Emoji.font
                                    font.pixelSize: 84
                                    renderType: Text.QtRendering
                                }
                            }
                            Txt {
                                Layout.fillWidth: true
                                text: prev.e ? prev.e.n.charAt(0).toUpperCase() + prev.e.n.slice(1) : ""
                                wrapMode: Text.WordWrap
                                horizontalAlignment: Text.AlignHCenter
                                font.weight: Font.DemiBold
                            }
                            Txt {
                                Layout.fillWidth: true
                                visible: text !== ""
                                text: (prev.e?.c ?? []).map(c => ":" + c + ":").join("  ")
                                horizontalAlignment: Text.AlignHCenter
                                elide: Text.ElideRight
                                font.pixelSize: Theme.font.small
                                color: Colors.textOnSurfaceVariant
                            }
                            // The five tones of this one, to pick straight away
                            Row {
                                Layout.alignment: Qt.AlignHCenter
                                visible: !!prev.e?.s
                                spacing: 0
                                Repeater {
                                    model: prev.e?.s ?? []
                                    Item {
                                        id: sk
                                        required property string modelData
                                        required property int index
                                        width: 32
                                        height: 34
                                        Rectangle {
                                            anchors.fill: parent
                                            anchors.margins: 1
                                            radius: 10
                                            color: Config.emoji.skin === sk.index + 1 ? Colors.secondaryContainer : skMouse.containsMouse ?
                                                                                           Colors.surfaceContainerHighest : "transparent"
                                        }
                                        Text {
                                            anchors.centerIn: parent
                                            text: sk.modelData
                                            font.family: Emoji.font
                                            font.pixelSize: 20
                                            renderType: Text.QtRendering
                                        }
                                        MouseArea {
                                            id: skMouse
                                            anchors.fill: parent
                                            hoverEnabled: true
                                            cursorShape: Qt.PointingHandCursor
                                            onClicked: {
                                                Emoji.copyText(sk.modelData);
                                                Emoji.done();
                                            }
                                        }
                                    }
                                }
                            }
                            Item {
                                Layout.fillHeight: true
                            }
                            Keys_ {
                                rows: [["↵", "copy"], ["⇧↵", "copy, stay"], ["Tab", "GIFs"], ["^T", "skin tone"]]
                            }
                        }
                    }
                }

                // ── GIFs ──────────────────────────────────────────────
                Item {
                    visible: root.gif
                    Layout.fillWidth: true
                    Layout.fillHeight: true

                    // No key yet
                    ColumnLayout {
                        visible: !Emoji.gifReady
                        anchors.centerIn: parent
                        width: Math.min(parent.width - 40, 460)
                        spacing: 12
                        MaterialShape {
                            Layout.alignment: Qt.AlignHCenter
                            implicitSize: 72
                            width: 72
                            height: 72
                            shape: MaterialShape.Cookie9Sided
                            rotation: root.spin
                            color: Colors.primaryContainer
                            Icon {
                                anchors.centerIn: parent
                                rotation: -parent.rotation
                                name: "gif"
                                font.pixelSize: 36
                                color: Colors.textOnPrimaryContainer
                            }
                        }
                        Txt {
                            Layout.fillWidth: true
                            horizontalAlignment: Text.AlignHCenter
                            text: "GIF search needs a free key"
                            font.pixelSize: Theme.font.large
                            font.weight: Font.DemiBold
                        }
                        Txt {
                            Layout.fillWidth: true
                            horizontalAlignment: Text.AlignHCenter
                            wrapMode: Text.WordWrap
                            text: "Google closed Tenor's API in 2026. Make a free key at Klipy (or GIPHY), then paste it in Settings › Emoji & GIFs."
                            color: Colors.textOnSurfaceVariant
                        }
                        Row {
                            Layout.alignment: Qt.AlignHCenter
                            spacing: 8
                            Pill {
                                icon: "key"
                                text: "Get a Klipy key"
                                onClicked: Qt.openUrlExternally("https://partner.klipy.com/api-keys")
                            }
                            Pill {
                                icon: "tune"
                                text: "Settings"
                                strong: true
                                onClicked: {
                                    root.close();
                                    Bus.openSettings("emoji");
                                }
                            }
                        }
                    }

                    // Masonry: each GIF drops into the shortest column
                    Flickable {
                        id: gifs
                        visible: Emoji.gifReady
                        anchors.fill: parent
                        clip: true
                        contentWidth: width
                        contentHeight: layout.height + 20
                        boundsBehavior: Flickable.StopAtBounds
                        readonly property int cols: Math.max(2, Math.round(width / 210))
                        readonly property real gap: 8
                        readonly property real colW: (width - gap * (cols - 1)) / cols
                        readonly property var layout: {
                            const hs = new Array(cols).fill(0), pos = [];
                            for (const g of Emoji.gifs) {
                                let c = 0;
                                for (let i = 1; i < cols; i++)
                                    if (hs[i] < hs[c] - 0.5)
                                        c = i;
                                const hh = Math.max(60, Math.min(colW * 1.6, colW * g.h / Math.max(1, g.w)));
                                pos.push({
                                             x: c * (colW + gap),
                                             y: hs[c],
                                             w: colW,
                                             h: hh,
                                             col: c
                                         });
                                hs[c] += hh + gap;
                            }
                            return {
                                pos,
                                height: Math.max(0, ...hs)
                            };
                        }
                        onContentYChanged: if (contentY + height > contentHeight - 400)
                                               Emoji.gifMore()
                        SmoothWheel {}
                        function show(i) {
                            const p = layout.pos[i];
                            if (!p)
                                return;
                            if (p.y < contentY)
                                contentY = p.y;
                            else if (p.y + p.h > contentY + height)
                                contentY = Math.min(contentHeight - height, p.y + p.h - height + 8);
                        }
                        Connections {
                            target: Emoji
                            function onGifCurrentChanged() {
                                gifs.show(Emoji.gifCurrent);
                            }
                            function onGifsChanged() {
                                if (Emoji.gifCurrent === 0)
                                    gifs.contentY = 0;
                            }
                        }

                        Repeater {
                            model: Emoji.gifs
                            Item {
                                id: gcell
                                required property var modelData
                                required property int index
                                readonly property var p: gifs.layout.pos[index] ?? ({
                                                                                        x: 0,
                                                                                        y: 0,
                                                                                        w: 0,
                                                                                        h: 0
                                                                                    })
                                readonly property bool on: Emoji.gifCurrent === index
                                readonly property bool seen: p.y + p.h > gifs.contentY - 200 && p.y < gifs.contentY + gifs.height + 200
                                x: p.x
                                y: p.y
                                width: p.w
                                height: p.h
                                scale: gcMouse.pressed ? 0.96 : 1
                                Behavior on scale {
                                    Anim {
                                        type: "island"
                                    }
                                }
                                Rectangle {
                                    anchors.fill: parent
                                    radius: 16
                                    color: Colors.surfaceContainerHigh
                                }
                                ClippingRectangle {
                                    anchors.fill: parent
                                    radius: 16
                                    color: "transparent"
                                    AnimatedImage {
                                        anchors.fill: parent
                                        source: gcell.seen ? gcell.modelData.thumb : ""
                                        fillMode: Image.PreserveAspectCrop
                                        playing: gcell.seen && root.shown
                                        asynchronous: true
                                        cache: true
                                    }
                                }
                                Rectangle {
                                    anchors.fill: parent
                                    radius: 16
                                    color: "transparent"
                                    border.width: gcell.on ? 3 : 0
                                    border.color: Colors.primary
                                }
                                // Making it / done
                                Rectangle {
                                    readonly property bool busy: Emoji.gifBusy === String(gcell.modelData.id)
                                    readonly property bool done: Emoji.gifDone === String(gcell.modelData.id)
                                    anchors.fill: parent
                                    radius: 16
                                    color: Qt.alpha(Colors.surface, 0.72)
                                    opacity: busy || done ? 1 : 0
                                    visible: opacity > 0
                                    Behavior on opacity {
                                        NumberAnimation {
                                            duration: Theme.anim.fast
                                        }
                                    }
                                    MaterialShape {
                                        anchors.centerIn: parent
                                        implicitSize: 56
                                        width: 56
                                        height: 56
                                        shape: parent.done ? MaterialShape.Cookie9Sided : MaterialShape.SoftBurst
                                        rotation: root.spin * 4
                                        color: parent.done ? Colors.primary : Colors.primaryContainer
                                        animationDuration: Theme.anim.island
                                        Icon {
                                            anchors.centerIn: parent
                                            rotation: -parent.rotation
                                            name: parent.parent.done ? "check" : "hourglass_top"
                                            fill: 1
                                            font.pixelSize: 26
                                            color: parent.parent.done ? Colors.textOnPrimary : Colors.textOnPrimaryContainer
                                        }
                                    }
                                }
                                MouseArea {
                                    id: gcMouse
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    cursorShape: Qt.PointingHandCursor
                                    acceptedButtons: Qt.LeftButton | Qt.RightButton
                                    onEntered: if (root.menuFor < 0)
                                                   Emoji.gifCurrent = gcell.index
                                    onClicked: m => {
                                        Emoji.gifCurrent = gcell.index;
                                        if (m.button === Qt.RightButton)
                                            root.openMenu(gcell.index);
                                        else
                                            Emoji.gifPick(gcell.modelData, m.modifiers & Qt.ShiftModifier);
                                    }
                                }
                                // More ways to copy it
                                Rectangle {
                                    anchors {
                                        top: parent.top
                                        right: parent.right
                                        margins: 8
                                    }
                                    width: 34
                                    height: 34
                                    radius: 17
                                    color: moreMouse.containsMouse ? Colors.primary : Qt.alpha(Colors.surface, 0.85)
                                    opacity: gcMouse.containsMouse || moreMouse.containsMouse || root.menuFor === gcell.index ? 1 : 0
                                    visible: opacity > 0
                                    Behavior on opacity {
                                        NumberAnimation {
                                            duration: Theme.anim.fast
                                        }
                                    }
                                    Icon {
                                        anchors.centerIn: parent
                                        name: "more_horiz"
                                        font.pixelSize: 20
                                        color: moreMouse.containsMouse ? Colors.textOnPrimary : Colors.textOnSurface
                                    }
                                    MouseArea {
                                        id: moreMouse
                                        anchors.fill: parent
                                        hoverEnabled: true
                                        cursorShape: Qt.PointingHandCursor
                                        onClicked: {
                                            Emoji.gifCurrent = gcell.index;
                                            root.openMenu(gcell.index);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Txt {
                        anchors.centerIn: parent
                        visible: Emoji.gifReady && Emoji.gifs.length === 0
                        text: Emoji.gifLoading ? "Looking…" : Emoji.gifError !== "" ? Emoji.gifError : Emoji.query === "" ? "" :
                                                                                                                         "No GIFs for “"
                                                                                                                         + Emoji.query + "”"
                        color: Emoji.gifError !== "" ? Colors.error : Colors.textOnSurfaceVariant
                    }
                    // Footer: what's happening, or what Enter does
                    Rectangle {
                        visible: Emoji.gifReady && (Emoji.gifs.length > 0 || Emoji.gifStatus !== "")
                        anchors {
                            bottom: parent.bottom
                            horizontalCenter: parent.horizontalCenter
                        }
                        width: Math.min(parent.width - 20, hint.implicitWidth + 28)
                        height: 32
                        radius: 16
                        color: Emoji.gifFailed ? Colors.errorContainer : Emoji.gifStatus !== "" ? Colors.primaryContainer : Qt.alpha(
                                                                                                         Colors.surfaceContainerHighest, 0.94)
                        Behavior on color {
                            ColorAnimation {
                                duration: Theme.anim.fast
                            }
                        }
                        Txt {
                            id: hint
                            anchors.centerIn: parent
                            width: Math.min(implicitWidth, parent.parent.width - 48)
                            elide: Text.ElideRight
                            text: Emoji.gifStatus !== "" ? Emoji.gifStatus : "↵ " + Emoji.actionOf(Emoji.gifDefault).name.toLowerCase()
                                                                           + "  ·  right-click or Alt+↵ for stickers, video, link…  ·  "
                                                                           + (Emoji.provider === "giphy" ? "Powered by GIPHY" :
                                                                                                           "Powered by KLIPY")
                            font.pixelSize: Theme.font.small
                            font.weight: Emoji.gifStatus !== "" ? Font.DemiBold : Font.Normal
                            color: Emoji.gifFailed ? Colors.textOnErrorContainer : Emoji.gifStatus !== "" ? Colors.textOnPrimaryContainer :
                                                                                                            Colors.textOnSurfaceVariant
                        }
                    }

                    // The menu: every way to copy the GIF
                    MouseArea {
                        anchors.fill: parent
                        visible: root.menuFor >= 0
                        onClicked: root.menuFor = -1
                        onWheel: w => root.menuFor = -1
                    }
                    Rectangle {
                        id: menu
                        visible: root.menuFor >= 0
                        readonly property var at: {
                            const pp = gifs.layout.pos[root.menuFor];
                            if (!pp)
                                return Qt.point(0, 0);
                            let x = pp.x + pp.w + 8, y = pp.y - gifs.contentY;
                            if (x + width > parent.width)
                                x = pp.x - width - 8;
                            if (x < 0)
                                x = Math.max(0, Math.min(parent.width - width, pp.x + (pp.w - width) / 2));
                            return Qt.point(x, Math.max(0, Math.min(parent.height - height, y)));
                        }
                        x: at.x
                        y: at.y
                        width: 290
                        height: menuCol.implicitHeight + 12
                        radius: 22
                        color: Colors.surfaceContainerHighest
                        scale: visible ? 1 : 0.9
                        transformOrigin: Item.TopLeft
                        Behavior on scale {
                            Anim {
                                type: "island"
                            }
                        }
                        Column {
                            id: menuCol
                            anchors {
                                fill: parent
                                margins: 6
                            }
                            spacing: 2
                            Repeater {
                                model: Emoji.gifActions
                                Rectangle {
                                    id: act
                                    required property var modelData
                                    required property int index
                                    readonly property bool on: root.menuIndex === index
                                    width: menuCol.width
                                    height: 46
                                    radius: 16
                                    color: on ? Colors.secondaryContainer : "transparent"
                                    Icon {
                                        id: actIcon
                                        x: 12
                                        anchors.verticalCenter: parent.verticalCenter
                                        name: act.modelData.icon
                                        fill: act.on ? 1 : 0
                                        font.pixelSize: 20
                                        color: act.on ? Colors.textOnSecondaryContainer : Colors.primary
                                    }
                                    Column {
                                        anchors {
                                            left: actIcon.right
                                            leftMargin: 12
                                            right: num.left
                                            verticalCenter: parent.verticalCenter
                                        }
                                        Txt {
                                            text: act.modelData.name + (act.modelData.key === Emoji.gifDefault ? "  ·  ↵" : "")
                                            font.weight: Font.DemiBold
                                            color: act.on ? Colors.textOnSecondaryContainer : Colors.textOnSurface
                                        }
                                        Txt {
                                            width: parent.width
                                            text: act.modelData.note
                                            elide: Text.ElideRight
                                            font.pixelSize: Theme.font.small - 1
                                            color: act.on ? Colors.textOnSecondaryContainer : Colors.textOnSurfaceVariant
                                        }
                                    }
                                    Txt {
                                        id: num
                                        anchors {
                                            right: parent.right
                                            rightMargin: 12
                                            verticalCenter: parent.verticalCenter
                                        }
                                        text: act.index + 1
                                        font.pixelSize: Theme.font.small
                                        color: Colors.textOnSurfaceVariant
                                    }
                                    MouseArea {
                                        anchors.fill: parent
                                        hoverEnabled: true
                                        cursorShape: Qt.PointingHandCursor
                                        onEntered: root.menuIndex = act.index
                                        onClicked: m => root.runAction(act.index, m.modifiers & Qt.ShiftModifier)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // GIF menu
    property int menuFor: -1
    property int menuIndex: 0
    onShownChanged: menuFor = -1
    onGifChanged: menuFor = -1
    function openMenu(i) {
        if (i < 0 || i >= Emoji.gifs.length)
            return;
        menuIndex = Math.max(0, Emoji.gifActions.findIndex(a => a.key === Emoji.gifDefault));
        menuFor = i;
    }
    function runAction(i, keep) {
        const g = Emoji.gifs[menuFor];
        const a = Emoji.gifActions[i];
        menuFor = -1;
        if (g && a)
            Emoji.gifDo(g, a.key, keep);
    }
    Connections {
        target: Emoji
        function onGifsChanged() {
            root.menuFor = -1;
        }
    }

    // Keys from the search box
    function key(e) {
        const shift = e.modifiers & Qt.ShiftModifier, ctrl = e.modifiers & Qt.ControlModifier, alt = e.modifiers & Qt.AltModifier;
        if (menuFor >= 0) {
            const n = Emoji.gifActions.length;
            if (e.key === Qt.Key_Escape || e.key === Qt.Key_Left)
                menuFor = -1;
            else if (e.key === Qt.Key_Down || e.key === Qt.Key_Tab)
                menuIndex = (menuIndex + 1) % n;
            else if (e.key === Qt.Key_Up || e.key === Qt.Key_Backtab)
                menuIndex = (menuIndex + n - 1) % n;
            else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Right)
                runAction(menuIndex, shift);
            else if (e.key >= Qt.Key_1 && e.key < Qt.Key_1 + n)
                runAction(e.key - Qt.Key_1, shift);
            e.accepted = true;
            return;
        }
        if (gif && alt && (e.key === Qt.Key_Return || e.key === Qt.Key_Enter || e.key === Qt.Key_Period)) {
            openMenu(Emoji.gifCurrent);
            e.accepted = true;
            return;
        }
        if (gif && e.key === Qt.Key_Menu) {
            openMenu(Emoji.gifCurrent);
            e.accepted = true;
            return;
        }
        if (e.key === Qt.Key_Escape) {
            if (Emoji.query !== "")
                search.text = "";
            else
                close();
        } else if (e.key === Qt.Key_Tab || e.key === Qt.Key_Backtab)
            Emoji.tab = gif ? "emoji" : "gif";
        else if (e.key === Qt.Key_T && ctrl)
            Config.emoji.skin = (Config.emoji.skin + 1) % 6;
        else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) {
            if (gif)
                Emoji.gifPick(Emoji.gifFocused, shift);
            else
                Emoji.pick(Emoji.focused, shift);
        } else if (gif) {
            // arrows move between GIFs; every other key is typing
            gifKey(e);
            return;
        } else if (e.key === Qt.Key_Right)
            Emoji.move(1, 0);
        else if (e.key === Qt.Key_Left)
            Emoji.move(-1, 0);
        else if (e.key === Qt.Key_Down)
            Emoji.move(0, 1);
        else if (e.key === Qt.Key_Up)
            Emoji.move(0, -1);
        else if (e.key === Qt.Key_PageDown)
            for (let i = 0; i < 5; i++)
                Emoji.move(0, 1);
        else if (e.key === Qt.Key_PageUp)
            for (let i = 0; i < 5; i++)
                Emoji.move(0, -1);
        else
            return;
        e.accepted = true;
    }
    function gifKey(e) {
        const L = gifs.layout.pos, n = L.length, i = Emoji.gifCurrent;
        if (!n)
            return;
        const p = L[i];
        // nearest item in the next column, or below/above in the same column
        const pick = test => {
            let best = -1, bd = 1e9;
            for (let j = 0; j < n; j++) {
                if (j === i || !test(L[j]))
                    continue;
                const d = Math.abs(L[j].y + L[j].h / 2 - (p.y + p.h / 2)) + Math.abs(L[j].x - p.x);
                if (d < bd) {
                    bd = d;
                    best = j;
                }
            }
            return best;
        };
        let t = -1;
        if (e.key === Qt.Key_Right)
            t = pick(q => q.col === p.col + 1);
        else if (e.key === Qt.Key_Left)
            t = pick(q => q.col === p.col - 1);
        else if (e.key === Qt.Key_Down)
            t = pick(q => q.col === p.col && q.y > p.y);
        else if (e.key === Qt.Key_Up)
            t = pick(q => q.col === p.col && q.y < p.y);
        else
            return;
        if (t >= 0)
            Emoji.gifCurrent = t;
        e.accepted = true;
    }

    component Pill: Rectangle {
        id: pill
        property string icon
        property string text
        property bool strong: false
        signal clicked
        implicitWidth: pr.implicitWidth + 28
        implicitHeight: 40
        radius: 20
        color: strong ? Colors.primary : pm.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainerHigh
        Row {
            id: pr
            anchors.centerIn: parent
            spacing: 8
            Icon {
                name: pill.icon
                font.pixelSize: 18
                color: pill.strong ? Colors.textOnPrimary : Colors.textOnSurface
            }
            Txt {
                text: pill.text
                font.weight: Font.DemiBold
                color: pill.strong ? Colors.textOnPrimary : Colors.textOnSurface
            }
        }
        MouseArea {
            id: pm
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: pill.clicked()
        }
    }
    component Keys_: Flow {
        id: kf
        property var rows: []
        Layout.fillWidth: true
        spacing: 6
        Repeater {
            model: kf.rows
            Row {
                id: kr
                required property var modelData
                spacing: 4
                Rectangle {
                    width: kt.implicitWidth + 10
                    height: 20
                    radius: 6
                    color: Colors.surfaceContainerHighest
                    Txt {
                        id: kt
                        anchors.centerIn: parent
                        text: kr.modelData[0]
                        font.pixelSize: Theme.font.small - 1
                        font.weight: Font.DemiBold
                    }
                }
                Txt {
                    anchors.verticalCenter: parent.verticalCenter
                    text: kr.modelData[1]
                    font.pixelSize: Theme.font.small - 1
                    color: Colors.textOnSurfaceVariant
                }
            }
        }
    }
}
