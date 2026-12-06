import QtQuick
import M3Shapes
import Quickshell
import Quickshell.Io
import "../../components"
import "../../theme"

Item {
    id: root

    property var pages: []
    property rect from: Qt.rect(0, 0, 0, 0)
    property rect to: Qt.rect(0, 0, 0, 0)
    property real toRadius: Theme.radius.large
    signal jump(string key, string title)
    signal closed

    readonly property bool shown: t > 0.001
    property bool open: false
    property real t: 0
    visible: shown

    function show(seed) {
        open = true;
        field.text = seed ?? "";
        field.cursorPosition = field.text.length;
        field.forceActiveFocus();
        grow.restart();
    }
    function hide() {
        if (!open)
            return;
        open = false;
        shrink.restart();
        root.closed();
    }
    NumberAnimation {
        id: grow
        target: root
        property: "t"
        to: 1
        duration: 560 * Theme.anim.k
        easing.type: Easing.BezierSpline
        easing.bezierCurve: [0.3, 1.18, 0.4, 1, 1, 1]
    }
    NumberAnimation {
        id: shrink
        target: root
        property: "t"
        to: 0
        duration: 300 * Theme.anim.k
        easing.type: Easing.BezierSpline
        easing.bezierCurve: [0.4, 0, 0.6, 1, 1, 1]
    }

    property var index: ({})
    Instantiator {
        model: root.pages
        delegate: FileView {
            required property var modelData
            path: Quickshell.shellDir + "/modules/settings/" + modelData.source
            onLoaded: {
                const src = text(), out = [], seen = {};
                const re = /\btitle:\s*"([^"\n]{2,60})"(?:\s*\n?\s*subtitle:\s*"([^"\n]{0,140})")?/g;
                let m;
                while ((m = re.exec(src))) {
                    if (seen[m[1]])
                        continue;
                    seen[m[1]] = true;
                    const before = src.slice(Math.max(0, m.index - 260), m.index);
                    const icons = before.match(/icon:\s*"([a-z0-9_]+)"/g);
                    out.push({
                                 title: m[1],
                                 sub: m[2] ?? "",
                                 icon: icons ? icons[icons.length - 1].replace(/icon:\s*"|"/g, "") : "tune"
                             });
                }
                const ix = Object.assign({}, root.index);
                ix[modelData.key] = out;
                root.index = ix;
            }
        }
    }

    readonly property string q: field.text.trim().toLowerCase()
    function score(text, loose) {
        const t = (text ?? "").toLowerCase();
        if (!t || !q)
            return 0;
        if (t.startsWith(q))
            return 4;
        if (t.split(/[\s\-_&·,/]+/).some(w => w.startsWith(q)))
            return 3;
        if (t.includes(q))
            return 2;
        let i = 0;
        for (const ch of t)
            if (ch === q[i])
                i++;
        return loose && i === q.length && q.length > 2 ? 1 : 0;
    }

    readonly property var results: {
        if (!q)
            return [];
        const groups = [];
        for (const p of pages) {
            const rows = [];
            const ps = Math.max(score(p.title, true) * 2, score(p.subtitle));
            if (ps > 0)
                rows.push({
                              s: ps + 9,
                              uid: "p:" + p.key,
                              kind: "page",
                              key: p.key,
                              title: p.title,
                              sub: p.subtitle,
                              icon: p.icon,
                              page: p.title
                          });
            for (const r of index[p.key] ?? []) {
                if (r.title === p.title)
                    continue;
                const rs = Math.max(score(r.title, true) * 2, score(r.sub));
                if (rs > 0)
                    rows.push({
                                  s: rs,
                                  uid: "s:" + p.key + ":" + r.title,
                                  kind: "setting",
                                  key: p.key,
                                  title: r.title,
                                  sub: r.sub,
                                  icon: r.icon,
                                  page: p.title
                              });
            }
            if (rows.length) {
                rows.sort((a, b) => b.s - a.s);
                groups.push({
                                best: rows[0].s,
                                rows: rows.slice(0, 8)
                            });
            }
        }
        groups.sort((a, b) => b.best - a.best);
        return [].concat(...groups.map(g => g.rows)).slice(0, 40);
    }

    onResultsChanged: {
        const keep = {};
        for (const r of results)
            keep[r.uid] = true;
        for (let i = found.count - 1; i >= 0; i--)
            if (!keep[found.get(i).uid])
                found.remove(i);
        for (let i = 0; i < results.length; i++) {
            const r = results[i], row = {
                uid: r.uid,
                kind: r.kind,
                key: r.key,
                title: r.title,
                sub: r.sub,
                icon: r.icon,
                page: r.page
            };
            let j = -1;
            for (let k = i; k < found.count; k++)
                if (found.get(k).uid === r.uid) {
                    j = k;
                    break;
                }
            if (j < 0)
                found.insert(i, row);
            else {
                if (j !== i)
                    found.move(j, i, 1);
                found.set(i, row);
            }
        }
        list.currentIndex = found.count ? 0 : -1;
        list.positionViewAtBeginning();
    }
    ListModel {
        id: found
    }

    function pick(i) {
        if (i < 0 || i >= found.count)
            return;
        const r = found.get(i);
        hide();
        root.jump(r.key, r.kind === "setting" ? r.title : "");
    }
    function marked(text, on) {
        const esc = x => x.replace(/&/g, "&amp;").replace(/</g, "&lt;");
        const i = text.toLowerCase().indexOf(q);
        if (!q || i < 0)
            return esc(text);
        return esc(text.slice(0, i)) + "<b><font color='" + (on ? Colors.textOnSecondaryContainer : Colors.primary) + "'>" + esc(text.slice(
                                                                                                                                     i, i + q.length))
                + "</font></b>" + esc(text.slice(i + q.length));
    }

    MouseArea {
        anchors.fill: parent
        enabled: root.open
        onClicked: root.hide()
    }

    Rectangle {
        x: root.to.x
        y: root.to.y
        width: root.to.width
        height: root.to.height
        radius: root.toRadius
        color: "black"
        opacity: 0.35 * Math.min(1, root.t)
    }

    Rectangle {
        id: sheet
        readonly property real k: root.t
        x: root.from.x + (root.to.x - root.from.x) * k
        y: root.from.y + (root.to.y - root.from.y) * k
        width: Math.max(root.from.width, root.from.width + (root.to.width - root.from.width) * k)
        height: Math.max(root.from.height, root.from.height + (root.to.height - root.from.height) * k)
        radius: Math.min(height / 2, root.from.height / 2 + (root.toRadius - root.from.height / 2) * Math.min(1, k))
        color: Colors.surfaceContainer
        border.width: 1
        border.color: Qt.alpha(Colors.outlineVariant, 0.6)
        clip: true
        MouseArea {
            anchors.fill: parent
        }

        Item {
            id: head
            width: parent.width
            height: 76
            opacity: Math.max(0, (root.t - 0.25) / 0.5)

            MaterialShape {
                id: lens
                x: 16
                anchors.verticalCenter: parent.verticalCenter
                width: 48
                height: 48
                implicitSize: 48
                readonly property bool none: root.q !== "" && found.count === 0
                shape: none ? MaterialShape.Ghostish : root.q ? MaterialShape.Cookie9Sided : MaterialShape.SoftBurst
                color: none ? Colors.errorContainer : Colors.primary
                animationDuration: Theme.anim.island
                animationEasing.type: Easing.OutBack
                Behavior on color {
                    ColorAnimation {
                        duration: Theme.anim.medium
                    }
                }
                rotation: root.q.length * 24
                Behavior on rotation {
                    Anim {
                        type: "island"
                    }
                }
                Icon {
                    anchors.centerIn: parent
                    rotation: -parent.rotation
                    name: lens.none ? "search_off" : "search"
                    fill: 1
                    font.pixelSize: 24
                    color: lens.none ? Colors.textOnErrorContainer : Colors.textOnPrimary
                }
            }
            TextInput {
                id: field
                anchors {
                    left: lens.right
                    leftMargin: 16
                    right: tally.left
                    rightMargin: 12
                    verticalCenter: parent.verticalCenter
                }
                color: Colors.textOnSurface
                font.family: Theme.font.family
                font.pixelSize: 22
                selectionColor: Colors.primary
                selectedTextColor: Colors.textOnPrimary
                clip: true
                Txt {
                    anchors.verticalCenter: parent.verticalCenter
                    visible: !field.text
                    text: "Search settings"
                    font.pixelSize: 22
                    color: Colors.textOnSurfaceVariant
                    opacity: 0.7
                }
                Keys.onPressed: e => {
                    const n = found.count;
                    if (e.key === Qt.Key_Escape) {
                        if (text)
                            text = "";
                        else
                            root.hide();
                    } else if (e.key === Qt.Key_Down || e.key === Qt.Key_Tab) {
                        if (n)
                            list.currentIndex = (list.currentIndex + 1) % n;
                    } else if (e.key === Qt.Key_Up || e.key === Qt.Key_Backtab) {
                        if (n)
                            list.currentIndex = (list.currentIndex - 1 + n) % n;
                    } else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter)
                        root.pick(list.currentIndex);
                    else if (e.key === Qt.Key_Backspace && !text)
                        root.hide();
                    else
                        return;
                    e.accepted = true;
                }
            }
            Row {
                id: tally
                anchors {
                    right: parent.right
                    rightMargin: 16
                    verticalCenter: parent.verticalCenter
                }
                spacing: 8
                Txt {
                    anchors.verticalCenter: parent.verticalCenter
                    visible: root.q !== ""
                    text: found.count ? found.count + (found.count === 1 ? " match" : " matches") : "no match"
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                }
                Rectangle {
                    anchors.verticalCenter: parent.verticalCenter
                    width: escTxt.implicitWidth + 16
                    height: 26
                    radius: 8
                    color: escMouse.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainerHigh
                    Behavior on color {
                        ColorAnimation {
                            duration: Theme.anim.fast
                        }
                    }
                    Txt {
                        id: escTxt
                        anchors.centerIn: parent
                        text: "Esc"
                        font.pixelSize: Theme.font.small
                        font.weight: Font.DemiBold
                        color: Colors.textOnSurfaceVariant
                    }
                    MouseArea {
                        id: escMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: root.hide()
                    }
                }
            }
        }
        Rectangle {
            anchors.top: head.bottom
            x: 16
            width: parent.width - 32
            height: 1
            color: Colors.outlineVariant
            opacity: head.opacity * 0.6
        }

        Flow {
            anchors {
                top: head.bottom
                topMargin: 20
                left: parent.left
                right: parent.right
                margins: 20
            }
            visible: root.q === ""
            opacity: Math.max(0, (root.t - 0.45) / 0.55)
            spacing: 8
            Txt {
                width: parent.width
                text: "Jump to"
                font.pixelSize: Theme.font.small
                font.weight: Font.Medium
                color: Colors.textOnSurfaceVariant
                bottomPadding: 4
            }
            Repeater {
                model: root.pages
                Rectangle {
                    id: chip
                    required property var modelData
                    width: chipRow.implicitWidth + 24
                    height: 40
                    radius: 20
                    color: chipMouse.containsMouse ? Colors.secondaryContainer : Colors.surfaceContainerHigh
                    scale: chipMouse.pressed ? 0.94 : 1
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
                        id: chipRow
                        anchors.centerIn: parent
                        spacing: 8
                        Icon {
                            anchors.verticalCenter: parent.verticalCenter
                            name: chip.modelData.icon
                            font.pixelSize: 18
                            color: Colors.primary
                        }
                        Txt {
                            anchors.verticalCenter: parent.verticalCenter
                            text: chip.modelData.title
                            font.weight: Font.Medium
                        }
                    }
                    MouseArea {
                        id: chipMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            root.hide();
                            root.jump(chip.modelData.key, "");
                        }
                    }
                }
            }
        }

        ListView {
            id: list
            anchors {
                top: head.bottom
                topMargin: 8
                left: parent.left
                right: parent.right
                bottom: parent.bottom
                margins: 12
            }
            visible: root.q !== ""
            opacity: Math.max(0, (root.t - 0.45) / 0.55)
            clip: true
            interactive: false
            model: found
            spacing: 2
            boundsBehavior: Flickable.StopAtBounds
            highlightMoveDuration: 220
            highlightMoveVelocity: -1
            highlightResizeDuration: 0
            highlight: Rectangle {
                radius: 18
                color: Colors.secondaryContainer
            }

            WheelHandler {
                target: null
                onWheel: e => {
                    const limit = Math.max(0, list.contentHeight - list.height);
                    const dy = e.pixelDelta.y !== 0 ? -e.pixelDelta.y : -e.angleDelta.y / 120 * 96;
                    if (e.pixelDelta.y !== 0) {
                        glide.stop();
                        list.contentY = Math.max(list.originY, Math.min(list.originY + limit, list.contentY + dy));
                    } else {
                        const base = glide.running ? glide.to : list.contentY;
                        glide.stop();
                        glide.to = Math.max(list.originY, Math.min(list.originY + limit, base + dy));
                        glide.start();
                    }
                    e.accepted = true;
                }
            }
            NumberAnimation {
                id: glide
                target: list
                property: "contentY"
                duration: 340
                easing.type: Easing.OutQuint
            }
            section.property: "page"
            section.delegate: Item {
                required property string section
                width: list.width
                height: 34
                Txt {
                    x: 12
                    anchors.bottom: parent.bottom
                    anchors.bottomMargin: 6
                    text: section
                    font.pixelSize: Theme.font.small
                    font.weight: Font.DemiBold
                    color: Colors.primary
                }
            }
            add: Transition {
                ParallelAnimation {
                    NumberAnimation {
                        property: "opacity"
                        from: 0
                        to: 1
                        duration: 200
                    }
                    NumberAnimation {
                        property: "scale"
                        from: 0.94
                        to: 1
                        duration: 320
                        easing.type: Easing.OutBack
                    }
                }
            }
            remove: Transition {
                NumberAnimation {
                    property: "opacity"
                    to: 0
                    duration: 120
                }
            }
            displaced: Transition {
                NumberAnimation {
                    properties: "x,y"
                    duration: 260
                    easing.type: Easing.OutCubic
                }
            }
            move: Transition {
                NumberAnimation {
                    properties: "x,y"
                    duration: 260
                    easing.type: Easing.OutCubic
                }
            }

            delegate: Item {
                id: row
                required property int index
                required property string kind
                required property string title
                required property string sub
                required property string icon
                readonly property bool on: ListView.isCurrentItem
                width: list.width
                height: 58
                MaterialShape {
                    id: badge
                    x: 10
                    anchors.verticalCenter: parent.verticalCenter
                    width: 38
                    height: 38
                    implicitSize: 38
                    shape: row.kind === "page" ? MaterialShape.Cookie9Sided : row.on ? MaterialShape.Cookie6Sided : MaterialShape.Circle
                    color: row.on ? Colors.primary : row.kind === "page" ? Colors.tertiaryContainer : Colors.surfaceContainerHigh
                    animationDuration: Theme.anim.island
                    Behavior on color {
                        ColorAnimation {
                            duration: Theme.anim.fast
                        }
                    }
                    Icon {
                        anchors.centerIn: parent
                        name: row.icon || "tune"
                        font.pixelSize: 20
                        color: row.on ? Colors.textOnPrimary : row.kind === "page" ? Colors.textOnTertiaryContainer : Colors.primary
                    }
                }
                Column {
                    x: badge.x + badge.width + 14
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width - x - goIcon.width - 24
                    Txt {
                        width: parent.width
                        textFormat: Text.StyledText
                        text: root.marked(row.title, row.on)
                        elide: Text.ElideRight
                        font.pixelSize: Theme.font.large
                        font.weight: Font.Medium
                        color: row.on ? Colors.textOnSecondaryContainer : Colors.textOnSurface
                    }
                    Txt {
                        width: parent.width
                        visible: text !== ""
                        text: row.kind === "page" ? "Open page" + (row.sub ? "  ·  " + row.sub : "") : row.sub
                        elide: Text.ElideRight
                        font.pixelSize: Theme.font.small
                        color: row.on ? Colors.textOnSecondaryContainer : Colors.textOnSurfaceVariant
                    }
                }
                Icon {
                    id: goIcon
                    anchors {
                        right: parent.right
                        rightMargin: 14
                        verticalCenter: parent.verticalCenter
                    }
                    name: row.kind === "page" ? "arrow_forward" : "keyboard_return"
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
                    onEntered: list.currentIndex = row.index
                    onClicked: root.pick(row.index)
                }
            }
        }
    }
}
