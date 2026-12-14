import QtQuick
import QtQuick.Layouts
import M3Shapes
import Quickshell
import Quickshell.Widgets
import "../../components"
import "../../services"
import "../../theme"

Item {
    id: root

    property bool open: false
    function toggle() {
        open = !open;
    }
    function close() {
        open = false;
    }
    readonly property bool shown: open
    onOpenChanged: if (open) {
                       Notifs.popups = [];
                       cursor = -1;
                   } else {
                       query = "";
                       searching = false;
                       unreadOnly = false;
                       quietMenu = false;
                       armed = false;
                       filter = "";
                       trayOpen = false;
                       Notifs.readAll();
                   }

    readonly property int w: 430
    property int sheetTop: Theme.reserveTop + 6

    readonly property int h: height - sheetTop - Theme.frame.size - 12
    readonly property bool cut: Config.bar.panels === "morph" && Theme.bar.style === "islands" && sheetTop > Theme.frame.size + 4
    readonly property var shape: !panel.visible ? null : {
                                                      x: panel.x,
                                                      y: panel.y + slide.y,
                                                      w: w,
                                                      h: h,
                                                      radius: 28,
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
        amount: 0.08
        running: panel.visible
        px: panel.x + panel.width / 2
        py: panel.y + slide.y + panel.height / 2
    }
    Component.onCompleted: Notifs.shownBy++
    Component.onDestruction: Notifs.shownBy--

    property var unfolded: ({})
    property bool armed: false
    property bool clearing: false
    property bool quietMenu: false
    property string filter: ""
    property bool trayOpen: false
    property bool unreadOnly: false
    property string query: ""
    property bool searching: false

    property int cursor: -1
    readonly property var cardRows: rows.map((r, i) => r.kind === "card" ? i : -1).filter(i => i >= 0)
    function step(d) {
        if (!cardRows.length)
            return;
        const at = cardRows.indexOf(cursor);
        cursor = cardRows[Math.max(0, Math.min(cardRows.length - 1, at < 0 ? 0 : at + d))];
        feed.positionViewAtIndex(cursor, ListView.Contain);
    }
    readonly property var cursorEntry: cursor >= 0 ? rows[cursor]?.e ?? null : null
    property real spin: 0
    NumberAnimation on spin {
        from: 0
        to: 360
        duration: 24000
        loops: Animation.Infinite
        running: panel.visible
    }

    function clearAll() {
        if (clearing)
            return;
        if (feed.count === 0) {
            Notifs.clear(filter);
            return;
        }
        clearing = true;
        feed.positionViewAtBeginning();
        sweepDone.interval = Math.min(feed.count, 12) * 45 + 520;
        sweepDone.restart();
    }
    Timer {
        id: sweepDone
        onTriggered: {
            Notifs.clear(root.filter);
            root.clearing = false;
        }
    }

    function iconFor(e) {
        const i = e?.appIcon ?? "";
        if (!i)
            return Quickshell.iconPath((e?.app ?? "").toLowerCase(), true);
        if (i.startsWith("/"))
            return "file://" + i;
        if (/^(file|image|qrc|https?):/.test(i))
            return i;
        return Quickshell.iconPath(i, true) || Quickshell.iconPath(i.toLowerCase(), true);
    }
    readonly property var apps: Notifs.apps.map(a => ({
        app: a.app,
        n: a.count,
        icon: iconFor(Notifs.list.find(e => e.app === a.app))
    }))
    onAppsChanged: if (filter !== "" && !apps.some(a => a.app === filter))
                       filter = ""

    function bucket(t) {
        const now = Date.now(), mid = new Date();
        mid.setHours(0, 0, 0, 0);
        const ms = t * 1000, m = mid.getTime();
        return now - ms < 3600000 ? "Last hour" : ms >= m ? "Today" : ms >= m - 86400000 ? "Yesterday" : "Earlier";
    }
    readonly property var rows: {
        Notifs.tick;
        const out = [];
        let lastB = "", lastApp = null, run = 0, start = 0, more = null, runList = [];
        for (const e of Notifs.list) {
            if (filter !== "" && e.app !== filter)
                continue;
            if (unreadOnly && e.read)
                continue;
            if (query && !(e.app + " " + Notifs.plain(e.summary) + " " + Notifs.plain(e.body)).toLowerCase().includes(query.toLowerCase()))
                continue;
            const b = bucket(e.time);
            const head = b !== lastB;
            const same = !head && e.app === lastApp;
            run = same ? run + 1 : 0;
            if (!same) {
                start = out.length;
                more = null;
                runList = [];
            }
            runList.push(e);
            lastB = b;
            lastApp = e.app;
            if (run >= 3 && !unfolded[same ? out[start].key : ""]) {
                if (!more) {
                    more = {
                        kind: "more",
                        head: "",
                        n: 0,
                        key: out[start].key,
                        e: null
                    };
                    out.push(more);
                }
                more.n++;
                out[start].run = runList.slice();
                continue;
            }
            const row = {
                kind: "card",
                head: head ? b : "",
                e: e,
                compact: same,
                key: same ? out[start].key : b + "|" + e.app + "|" + e.key,
                n: 0
            };
            out.push(row);
            if (same)
                out[start].run = runList.slice();
        }
        return out;
    }

    readonly property Item panelItem: panel
    Item {
        id: panel
        x: root.width - Theme.frame.size - root.w + (root.cut ? 0 : (root.w + 30) * root.offsetScale)
        y: root.sheetTop
        width: root.w
        height: root.h
        visible: root.offsetScale < 1
        clip: root.cut

        focus: root.shown
        Keys.onPressed: e => {
            if (e.key === Qt.Key_Escape) {
                if (root.searching) {
                    root.searching = false;
                    root.query = "";
                } else
                    root.close();
            } else if (e.key === Qt.Key_Down)
                root.step(1);
            else if (e.key === Qt.Key_Up)
                root.step(-1);
            else if ((e.key === Qt.Key_Return || e.key === Qt.Key_Enter) && root.cursorEntry)
                Notifs.view(root.cursorEntry.key);
            else if (e.key === Qt.Key_Delete && root.cursorEntry)
                Notifs.dismiss(root.cursorEntry.key);
            else if (e.key === Qt.Key_S && root.cursorEntry)
                Notifs.snooze(root.cursorEntry.key, Date.now() + 3600000);
            else if (e.key === Qt.Key_F && (e.modifiers & Qt.ControlModifier)) {
                root.searching = true;
                Qt.callLater(() => searchField.forceActiveFocus());
            } else
                return;
            e.accepted = true;
        }

        Item {
            id: slide
            width: parent.width
            height: parent.height
            y: root.cut ? -(root.h + 8) * root.offsetScale : 0

            ColumnLayout {
                anchors {
                    fill: parent
                    margins: 16
                }
                spacing: 12
                opacity: 1 - root.offsetScale
                transform: Matrix4x4 {
                    matrix: jelly.matrixAround(root.w / 2, root.h / 2)
                }

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 12
                    MaterialShape {
                        implicitSize: 48
                        shape: Notifs.dnd ? MaterialShape.Ghostish : MaterialShape.Cookie9Sided
                        color: Notifs.dnd ? Colors.tertiary : Colors.primary
                        rotation: root.spin
                        Behavior on color {
                            ColorAnimation {
                                duration: Theme.anim.medium
                            }
                        }
                        Icon {
                            anchors.centerIn: parent
                            rotation: -parent.rotation
                            name: Notifs.dnd ? "notifications_off" : "notifications"
                            fill: 1
                            font.pixelSize: 24
                            color: Notifs.dnd ? Colors.surface : Colors.textOnPrimary
                        }
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0
                        Txt {
                            text: "Notifications"
                            font.pixelSize: 20
                            font.weight: Font.Bold
                        }
                        Txt {
                            Layout.fillWidth: true
                            elide: Text.ElideRight
                            text: Notifs.dnd ? "Quiet " + Notifs.dndLabel : Notifs.list.length === 0 ? "Nothing new" : Notifs.list.length + (
                                                                                                           Notifs.list.length === 1
                                                                                                           ? " notification" :
                                                                                                             " notifications") + (
                                                                                                           Notifs.unread ? " · "
                                                                                                                           + Notifs.unread
                                                                                                                           + " new" : "")
                            color: Notifs.dnd ? Colors.tertiary : Colors.textOnSurfaceVariant
                            font.pixelSize: Theme.font.small
                            font.weight: Notifs.dnd ? Font.DemiBold : Font.Normal
                        }
                    }
                    IconButton {
                        icon: root.searching ? "search_off" : "search"
                        kind: root.searching ? "filled" : "standard"
                        onClicked: {
                            root.searching = !root.searching;
                            if (root.searching)
                                Qt.callLater(() => searchField.forceActiveFocus());
                            else {
                                root.query = "";
                                panel.forceActiveFocus();
                            }
                        }
                    }
                    IconButton {
                        icon: Notifs.dnd ? "do_not_disturb_on" : "do_not_disturb_off"
                        kind: Notifs.dnd || root.quietMenu ? "filled" : "standard"
                        onClicked: root.quietMenu = !root.quietMenu
                    }

                    Rectangle {
                        visible: Notifs.list.length > 0
                        Layout.preferredHeight: 40
                        Layout.preferredWidth: clearRow.implicitWidth + 28
                        radius: 20
                        color: root.armed ? Colors.error : cm.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainerHigh
                        Behavior on color {
                            ColorAnimation {
                                duration: Theme.anim.fast
                            }
                        }
                        Row {
                            id: clearRow
                            anchors.centerIn: parent
                            spacing: 6
                            Icon {
                                name: root.armed ? "delete_forever" : "clear_all"
                                font.pixelSize: 18
                                anchors.verticalCenter: parent.verticalCenter
                                color: root.armed ? Colors.surface : Colors.textOnSurface
                            }
                            Txt {
                                text: root.armed ? "Sure?" : root.filter ? "Clear app" : "Clear"
                                font.weight: Font.DemiBold
                                anchors.verticalCenter: parent.verticalCenter
                                color: root.armed ? Colors.surface : Colors.textOnSurface
                            }
                        }
                        MouseArea {
                            id: cm
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                if (root.armed) {
                                    root.clearAll();
                                    root.armed = false;
                                } else
                                    root.armed = true;
                            }
                            onExited: root.armed = false
                        }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.preferredHeight: root.searching ? 44 : 0
                    opacity: root.searching ? 1 : 0
                    visible: Layout.preferredHeight > 1
                    radius: 22
                    color: Colors.surfaceContainerHigh
                    Behavior on Layout.preferredHeight {
                        Anim {
                            type: "emphasized"
                        }
                    }
                    Behavior on opacity {
                        Anim {
                            type: "fast"
                        }
                    }
                    RowLayout {
                        anchors {
                            fill: parent
                            leftMargin: 14
                            rightMargin: 8
                        }
                        Icon {
                            name: "search"
                            font.pixelSize: 18
                            color: Colors.primary
                        }
                        Input {
                            id: searchField
                            Layout.fillWidth: true
                            color: Colors.textOnSurface
                            font.family: Theme.font.family
                            font.pixelSize: Theme.font.normal
                            clip: true
                            text: root.query
                            onTextChanged: {
                                root.query = text;
                                root.cursor = -1;
                            }
                            Keys.onEscapePressed: {
                                root.searching = false;
                                root.query = "";
                                panel.forceActiveFocus();
                            }
                            Keys.onDownPressed: {
                                panel.forceActiveFocus();
                                root.step(1);
                            }
                            Txt {
                                visible: !parent.text
                                text: "Search what they said"
                                color: Colors.textOnSurfaceVariant
                            }
                        }
                        Txt {
                            visible: root.query !== ""
                            text: root.cardRows.length
                            font.pixelSize: Theme.font.small
                            color: Colors.textOnSurfaceVariant
                        }
                    }
                }

                Item {
                    Layout.fillWidth: true
                    Layout.preferredHeight: root.quietMenu ? quiet.implicitHeight : 0
                    clip: true
                    opacity: root.quietMenu ? 1 : 0
                    Behavior on Layout.preferredHeight {
                        Anim {
                            type: "emphasized"
                        }
                    }
                    Behavior on opacity {
                        Anim {
                            type: "fast"
                        }
                    }
                    Row {
                        id: quiet
                        anchors.horizontalCenter: parent.horizontalCenter
                        spacing: 6
                        Repeater {
                            model: [
                                {
                                    k: "off",
                                    t: "Off",
                                    i: "notifications"
                                },
                                {
                                    k: "1h",
                                    t: "1 hour",
                                    i: "timer"
                                },
                                {
                                    k: "morning",
                                    t: "Till 8:00",
                                    i: "bedtime"
                                },
                                {
                                    k: "on",
                                    t: "Always",
                                    i: "all_inclusive"
                                }
                            ]
                            delegate: Rectangle {
                                required property var modelData
                                readonly property bool on: modelData.k === "off" ? !Notifs.dnd : modelData.k === "on" ? Notifs.dnd
                                                                                                                        && Config.notifs.dndUntil
                                                                                                                        <= 0 : false
                                width: qr.implicitWidth + 22
                                height: 36
                                radius: on ? 12 : 18
                                color: on ? Colors.tertiaryContainer : qm.containsMouse ? Colors.surfaceContainerHighest :
                                                                                          Colors.surfaceContainerHigh

                                Behavior on color {
                                    ColorAnimation {
                                        duration: Theme.anim.fast
                                    }
                                }
                                Behavior on radius {
                                    Anim {
                                        type: "island"
                                    }
                                }
                                Row {
                                    id: qr
                                    anchors.centerIn: parent
                                    spacing: 6
                                    Icon {
                                        name: parent.parent.modelData.i
                                        font.pixelSize: 16
                                        anchors.verticalCenter: parent.verticalCenter
                                        color: parent.parent.on ? Colors.textOnTertiaryContainer : Colors.textOnSurfaceVariant
                                    }
                                    Txt {
                                        text: parent.parent.modelData.t
                                        font.pixelSize: Theme.font.small
                                        font.weight: Font.DemiBold
                                        anchors.verticalCenter: parent.verticalCenter
                                        color: parent.parent.on ? Colors.textOnTertiaryContainer : Colors.textOnSurface
                                    }
                                }
                                MouseArea {
                                    id: qm
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: {
                                        const k = parent.modelData.k;
                                        if (k === "off")
                                            Notifs.quietOff();
                                        else if (k === "1h")
                                            Notifs.quietFor(3600000);
                                        else if (k === "morning")
                                            Notifs.quietUntil(Notifs.morning());
                                        else
                                            Notifs.quietOn();
                                        closeQuiet.restart();
                                    }
                                }
                            }
                        }
                    }
                    Timer {
                        id: closeQuiet
                        interval: 700
                        onTriggered: root.quietMenu = false
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    visible: Notifs.unread > 0 || root.unreadOnly
                    spacing: 8
                    Rectangle {
                        implicitWidth: ur.implicitWidth + 24
                        implicitHeight: 32
                        radius: root.unreadOnly ? 10 : 16
                        color: root.unreadOnly ? Colors.primary : um.containsMouse ? Colors.surfaceContainerHighest :
                                                                                     Colors.surfaceContainerHigh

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
                            id: ur
                            anchors.centerIn: parent
                            spacing: 6
                            Icon {
                                name: "mark_email_unread"
                                font.pixelSize: 16
                                fill: root.unreadOnly ? 1 : 0
                                anchors.verticalCenter: parent.verticalCenter
                                color: root.unreadOnly ? Colors.textOnPrimary : Colors.textOnSurface
                            }
                            Txt {
                                text: "Unread  " + Notifs.unread
                                font.pixelSize: Theme.font.small
                                font.weight: Font.DemiBold
                                anchors.verticalCenter: parent.verticalCenter
                                color: root.unreadOnly ? Colors.textOnPrimary : Colors.textOnSurface
                            }
                        }
                        MouseArea {
                            id: um
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.unreadOnly = !root.unreadOnly
                        }
                    }
                    Item {
                        Layout.fillWidth: true
                    }
                    Txt {
                        text: "↑ ↓ · Enter · Del · S"
                        font.pixelSize: 10
                        color: Colors.textOnSurfaceVariant
                        opacity: 0.6
                    }
                    Rectangle {
                        implicitWidth: ra.implicitWidth + 20
                        implicitHeight: 32
                        radius: 16
                        visible: Notifs.unread > 0
                        color: ram.containsMouse ? Colors.surfaceContainerHighest : "transparent"
                        Behavior on color {
                            ColorAnimation {
                                duration: Theme.anim.fast
                            }
                        }
                        Txt {
                            id: ra
                            anchors.centerIn: parent
                            text: "Mark all read"
                            font.pixelSize: Theme.font.small
                            color: Colors.primary
                            font.weight: Font.DemiBold
                        }
                        MouseArea {
                            id: ram
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: Notifs.readAll()
                        }
                    }
                }

                ListView {
                    SmoothWheel {
                        horizontal: true
                        takeOver: false
                    }
                    Layout.fillWidth: true
                    Layout.preferredHeight: 36
                    visible: root.apps.length > 1
                    orientation: ListView.Horizontal
                    spacing: 6
                    clip: true
                    boundsBehavior: Flickable.StopAtBounds
                    model: [
                        {
                            app: "",
                            n: Notifs.list.length,
                            icon: ""
                        }
                    ].concat(root.apps)
                    delegate: Rectangle {
                        id: chip
                        required property var modelData
                        readonly property bool on: root.filter === modelData.app
                        readonly property bool muted: modelData.app !== "" && Notifs.isMuted(modelData.app)
                        height: 36
                        width: chipRow.implicitWidth + 24
                        radius: on ? 12 : 18
                        color: on ? Colors.secondaryContainer : chm.containsMouse ? Colors.surfaceContainerHighest :
                                                                                    Colors.surfaceContainerHigh

                        border.width: on ? 0 : 1
                        border.color: Qt.alpha(Colors.outlineVariant, 0.7)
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
                            spacing: 6
                            IconImage {
                                id: chipIcon
                                anchors.verticalCenter: parent.verticalCenter
                                implicitSize: 18
                                source: chip.modelData.icon
                                visible: chip.modelData.app !== "" && status === Image.Ready
                            }
                            Icon {
                                anchors.verticalCenter: parent.verticalCenter
                                visible: chip.modelData.app === "" || !chipIcon.visible || chip.muted
                                name: chip.muted ? "notifications_off" : chip.modelData.app === "" ? "stacks" : "apps"
                                font.pixelSize: 17
                                color: chip.on ? Colors.textOnSecondaryContainer : Colors.textOnSurfaceVariant
                            }
                            Txt {
                                anchors.verticalCenter: parent.verticalCenter
                                text: chip.modelData.app === "" ? "All" : chip.modelData.app
                                font.weight: Font.DemiBold
                                color: chip.on ? Colors.textOnSecondaryContainer : Colors.textOnSurface
                            }
                            Txt {
                                anchors.verticalCenter: parent.verticalCenter
                                text: chip.modelData.n
                                font.pixelSize: 11
                                font.weight: Font.Bold
                                opacity: 0.8
                                color: chip.on ? Colors.textOnSecondaryContainer : Colors.textOnSurfaceVariant
                            }
                        }
                        MouseArea {
                            id: chm
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor

                            acceptedButtons: Qt.LeftButton | Qt.RightButton
                            onClicked: m => {
                                if (m.button === Qt.RightButton && chip.modelData.app)
                                    Notifs.toggleMute(chip.modelData.app);
                                else
                                    root.filter = chip.on ? "" : chip.modelData.app;
                            }
                        }
                    }
                }

                ListView {
                    SmoothWheel {}
                    id: feed
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    clip: true
                    spacing: 4
                    model: root.rows
                    boundsBehavior: Flickable.StopAtBounds
                    add: Transition {
                        NumberAnimation {
                            property: "opacity"
                            from: 0
                            to: 1
                            duration: Theme.anim.fast
                        }
                    }
                    displaced: Transition {
                        NumberAnimation {
                            properties: "y"
                            duration: Theme.anim.medium
                            easing.type: Easing.OutCubic
                        }
                    }
                    delegate: Column {
                        id: row
                        required property var modelData
                        required property int index
                        width: feed.width
                        spacing: 4
                        topPadding: modelData.head !== "" && index > 0 ? 12 : 0

                        RowLayout {
                            visible: row.modelData.head !== ""
                            opacity: root.clearing ? 0 : 1
                            Behavior on opacity {
                                Anim {
                                    type: "standard"
                                }
                            }
                            width: parent.width
                            height: 26
                            spacing: 10
                            Txt {
                                Layout.leftMargin: 6
                                text: row.modelData.head
                                font.weight: Font.Bold
                                font.pixelSize: Theme.font.small
                                color: row.modelData.head === "Last hour" ? Colors.primary : Colors.textOnSurfaceVariant
                            }
                            Rectangle {
                                Layout.fillWidth: true
                                height: 1
                                color: Qt.alpha(Colors.outlineVariant, 0.6)
                            }
                        }

                        RowLayout {
                            visible: row.modelData.kind === "card" && !row.modelData.compact && (row.modelData.run?.length ?? 0) >= 3
                            opacity: root.clearing ? 0 : 1
                            width: row.width
                            height: 28
                            spacing: 8
                            Icon {
                                Layout.leftMargin: 8
                                name: "stacks"
                                font.pixelSize: 15
                                color: Colors.primary
                            }
                            Txt {
                                Layout.fillWidth: true
                                elide: Text.ElideRight
                                font.pixelSize: Theme.font.small
                                readonly property var run: row.modelData.run ?? []
                                text: "<b>" + run.length + " from " + (run[0]?.app ?? "") + "</b>  ·  " + Notifs.names([...new Set(run.map(
                                                                                                                                       e => Notifs.plain(
                                                                                                                                                e.summary)))],
                                                                                                                       2)
                                textFormat: Text.StyledText
                                color: Colors.textOnSurfaceVariant
                            }
                            Rectangle {
                                implicitWidth: clr.implicitWidth + 18
                                implicitHeight: 24
                                radius: 12
                                color: clrMa.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainerHigh
                                Behavior on color {
                                    ColorAnimation {
                                        duration: Theme.anim.fast
                                    }
                                }
                                Txt {
                                    id: clr
                                    anchors.centerIn: parent
                                    text: "Clear " + (row.modelData.run?.length ?? 0)
                                    font.pixelSize: 11
                                    font.weight: Font.DemiBold
                                    color: Colors.primary
                                }
                                MouseArea {
                                    id: clrMa
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: Notifs.dismissAll((row.modelData.run ?? []).map(e => e.key))
                                }
                            }
                        }
                        NotifCard {
                            visible: row.modelData.kind === "card"
                            width: row.width
                            entry: row.modelData.e ?? ({
                                                           key: "",
                                                           app: "",
                                                           summary: "",
                                                           body: "",
                                                           actions: [],
                                                           time: 0,
                                                           urgency: 1,
                                                           read: true
                                                       })
                            compact: !!row.modelData.compact
                            selected: row.index === root.cursor
                            sweep: root.clearing
                            sweepDelay: Math.min(row.index, 12) * 45
                        }

                        Item {
                            visible: row.modelData.kind === "more"
                            width: row.width
                            height: 44
                            Repeater {
                                model: Math.min(3, row.modelData.n ?? 0)
                                delegate: Rectangle {
                                    required property int index
                                    readonly property real spread: mm.containsMouse ? 1.6 : 1
                                    x: 10 + index * 10 * (2 - spread)
                                    width: row.width - 20 - index * 20 * (2 - spread)
                                    y: index * 4 * spread
                                    height: 34
                                    radius: 17
                                    z: -index
                                    color: index === 0 ? (mm.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainerHigh) :
                                                         Qt.alpha(Colors.surfaceContainerHigh, 0.75 - index * 0.25)
                                    Behavior on color {
                                        ColorAnimation {
                                            duration: Theme.anim.fast
                                        }
                                    }
                                    Behavior on x {
                                        Anim {
                                            type: "island"
                                        }
                                    }
                                    Behavior on y {
                                        Anim {
                                            type: "island"
                                        }
                                    }
                                    Behavior on width {
                                        Anim {
                                            type: "island"
                                        }
                                    }
                                }
                            }
                            Row {
                                x: (parent.width - width) / 2
                                y: (34 - height) / 2
                                spacing: 6
                                Icon {
                                    name: "unfold_more"
                                    font.pixelSize: 16
                                    color: Colors.primary
                                    anchors.verticalCenter: parent.verticalCenter
                                }
                                Txt {
                                    text: (row.modelData.n ?? 0) + " more"
                                    font.pixelSize: Theme.font.small
                                    font.weight: Font.DemiBold
                                    color: Colors.primary
                                    anchors.verticalCenter: parent.verticalCenter
                                }
                            }
                            MouseArea {
                                id: mm
                                width: parent.width
                                height: 34
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: {
                                    const u = Object.assign({}, root.unfolded);
                                    u[row.modelData.key] = true;
                                    root.unfolded = u;
                                }
                            }
                        }
                    }
                }

                Column {
                    Layout.alignment: Qt.AlignHCenter
                    visible: feed.count === 0
                    spacing: 12
                    Layout.bottomMargin: 120
                    MaterialShape {
                        anchors.horizontalCenter: parent.horizontalCenter
                        implicitSize: 96
                        shape: MaterialShape.Flower
                        color: Colors.surfaceContainerHigh
                        rotation: root.spin
                        Icon {
                            anchors.centerIn: parent
                            rotation: -parent.rotation
                            name: Notifs.dnd ? "bedtime" : "done_all"
                            font.pixelSize: 40
                            color: Colors.primary
                        }
                    }
                    Txt {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: Notifs.dnd ? "Quiet, " + Notifs.dndLabel : "You're all caught up"
                        font.weight: Font.DemiBold
                    }
                    Txt {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: Notifs.dnd ? "They still land here, without popping up" : "New ones pop out of the bar"
                        color: Colors.textOnSurfaceVariant
                        font.pixelSize: Theme.font.small
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    visible: Notifs.snoozed.length > 0
                    implicitHeight: tray.implicitHeight + 16
                    radius: 20
                    color: Colors.surfaceContainer
                    ColumnLayout {
                        id: tray
                        anchors {
                            left: parent.left
                            right: parent.right
                            top: parent.top
                            margins: 8
                        }
                        spacing: 4
                        RowLayout {
                            Layout.fillWidth: true
                            Icon {
                                Layout.leftMargin: 6
                                name: "snooze"
                                font.pixelSize: 18
                                color: Colors.tertiary
                            }
                            Txt {
                                Layout.fillWidth: true
                                text: Notifs.snoozed.length + " snoozed"
                                font.weight: Font.DemiBold
                            }
                            IconButton {
                                icon: root.trayOpen ? "expand_more" : "expand_less"
                                size: 30
                                iconSize: 18
                                onClicked: root.trayOpen = !root.trayOpen
                            }
                        }
                        Repeater {
                            model: root.trayOpen ? Notifs.snoozed : []
                            delegate: RowLayout {
                                required property var modelData
                                Layout.fillWidth: true
                                spacing: 8
                                Txt {
                                    Layout.leftMargin: 8
                                    Layout.fillWidth: true
                                    elide: Text.ElideRight
                                    text: "<b>" + modelData.app + "</b>  " + Notifs.plain(modelData.summary)
                                    textFormat: Text.StyledText
                                    font.pixelSize: Theme.font.small
                                }
                                Txt {
                                    text: Qt.formatDateTime(new Date(modelData.until), "ddd hh:mm")
                                    font.pixelSize: Theme.font.small
                                    color: Colors.textOnSurfaceVariant
                                }
                                IconButton {
                                    icon: "replay"
                                    size: 28
                                    iconSize: 15
                                    onClicked: Notifs.unsnooze(modelData.key)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
