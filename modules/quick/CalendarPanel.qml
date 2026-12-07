import QtQuick
import QtQuick.Layouts
import M3Shapes
import Quickshell
import Quickshell.Io
import "../../components"
import "../../services"
import "../../theme"

Item {
    id: root
    signal done
    implicitWidth: 380
    implicitHeight: col.implicitHeight + 32

    property date today: new Date()
    property int year: today.getFullYear()
    property int month: today.getMonth()
    property var picked: null
    property int slide: 0
    property bool picking: false
    property int pickYear: year
    property var notes: ({})
    readonly property int first: Qt.locale().firstDayOfWeek % 7
    readonly property bool here: year === today.getFullYear() && month === today.getMonth()

    function key(d) {
        return Qt.formatDate(d, "yyyy-MM-dd");
    }
    function shift(d) {
        slide = d;
        let m = month + d, y = year;
        if (m < 0) {
            m = 11;
            y--;
        } else if (m > 11) {
            m = 0;
            y++;
        }
        month = m;
        year = y;
        slideIn.restart();
    }
    function jump(y, m) {
        slide = (y - year) * 12 + m - month > 0 ? 1 : -1;
        year = y;
        month = m;
        picking = false;
        slideIn.restart();
    }
    function goToday() {
        picked = null;
        if (!here)
            jump(today.getFullYear(), today.getMonth());
    }
    readonly property var cells: {
        const start = new Date(year, month, 1);
        const lead = (start.getDay() - first + 7) % 7;
        const out = [];
        for (let i = 0; i < 42; i++)
            out.push(new Date(year, month, 1 - lead + i));
        return out;
    }
    function same(a, b) {
        return !!a && !!b && a.getFullYear() === b.getFullYear() && a.getMonth() === b.getMonth() && a.getDate() === b.getDate();
    }
    function dayOfYear(d) {
        return Math.round((new Date(d.getFullYear(), d.getMonth(), d.getDate()) - new Date(d.getFullYear(), 0, 1)) / 86400000) + 1;
    }
    function week(d) {
        const t = new Date(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()));
        const n = t.getUTCDay() || 7;
        t.setUTCDate(t.getUTCDate() + 4 - n);
        return Math.ceil(((t - new Date(Date.UTC(t.getUTCFullYear(), 0, 1))) / 86400000 + 1) / 7);
    }
    function moon(d) {
        const syn = 29.530588853;
        const days = (Date.UTC(d.getFullYear(), d.getMonth(), d.getDate(), 12) - Date.UTC(2000, 0, 6, 18, 14)) / 86400000;
        const p = ((days % syn) + syn) % syn / syn;
        const phases = [[0.03, "🌑", "New moon"], [0.22, "🌒", "Waxing crescent"], [0.28, "🌓", "First quarter"], [0.47, "🌔", "Waxing gibbous"],
            [0.53, "🌕", "Full moon"], [0.72, "🌖", "Waning gibbous"], [0.78, "🌗", "Last quarter"], [0.97, "🌘", "Waning crescent"], [1.01, "🌑", "New moon"]];
        return phases.find(x => p < x[0]);
    }
    function forecast(d) {
        if (!Weather.ready)
            return null;
        return Weather.data.days.find(x => x.date === key(d)) ?? null;
    }
    function relative(d) {
        const a = new Date(today.getFullYear(), today.getMonth(), today.getDate());
        const n = Math.round((new Date(d.getFullYear(), d.getMonth(), d.getDate()) - a) / 86400000);
        return n === 0 ? "Today" : n === 1 ? "Tomorrow" : n === -1 ? "Yesterday" : n > 0 ? "In " + n + " days" : Math.abs(n) + " days ago";
    }
    readonly property int yearDays: (today.getFullYear() % 4 === 0 && today.getFullYear() % 100 !== 0) || today.getFullYear() % 400 === 0 ? 366 : 365

    function save() {
        const clean = {};
        for (const k in notes)
            if (notes[k] && notes[k].length)
                clean[k] = notes[k];
        notes = clean;
        saver.command = [Quickshell.shellDir + "/cli/target/release/najm", "db", "set", "calendar", JSON.stringify(clean)];
        saver.running = true;
    }
    function addNote(d, text) {
        const t = text.trim();
        if (!t)
            return;
        const k = key(d), n = Object.assign({}, notes);
        n[k] = (n[k] ?? []).concat([t]);
        notes = n;
        save();
    }
    function removeNote(d, i) {
        const k = key(d), n = Object.assign({}, notes);
        n[k] = (n[k] ?? []).filter((_, j) => j !== i);
        notes = n;
        save();
    }

    Process {
        id: loader
        running: true
        command: [Quickshell.shellDir + "/cli/target/release/najm", "db", "get", "calendar"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const v = JSON.parse(text);
                    root.notes = v ? JSON.parse(v) : {};
                } catch (e) {
                    root.notes = {};
                }
            }
        }
    }
    Process {
        id: saver
    }

    Timer {
        running: true
        repeat: true
        interval: 60000
        onTriggered: root.today = new Date()
    }

    WheelHandler {
        property real acc: 0
        onWheel: e => {
            acc += e.angleDelta.y;
            if (Math.abs(acc) >= 120) {
                if (root.picking)
                    root.pickYear += acc > 0 ? -1 : 1;
                else
                    root.shift(acc > 0 ? -1 : 1);
                acc = 0;
            }
        }
    }

    ColumnLayout {
        id: col
        anchors {
            left: parent.left
            right: parent.right
            top: parent.top
            margins: 16
        }
        spacing: 12

        RowLayout {
            Layout.fillWidth: true
            spacing: 12
            MaterialShape {
                implicitSize: 52
                width: 52
                height: 52
                shape: MaterialShape.Cookie9Sided
                color: Colors.primary
                rotation: root.here && !root.picked ? 0 : 40
                Behavior on rotation {
                    Anim {
                        type: "island"
                    }
                }
                Txt {
                    anchors.centerIn: parent
                    rotation: -parent.rotation
                    text: root.today.getDate()
                    font.pixelSize: 22
                    font.weight: Font.Black
                    color: Colors.textOnPrimary
                }
                TapHandler {
                    gesturePolicy: TapHandler.ReleaseWithinBounds
                    onTapped: root.goToday()
                }
            }
            Rectangle {
                Layout.fillWidth: true
                implicitHeight: titleCol.implicitHeight + 8
                radius: 12
                color: titleHover.hovered ? Colors.surfaceContainerHigh : "transparent"
                Behavior on color {
                    ColorAnimation {
                        duration: Theme.anim.fast
                    }
                }
                Column {
                    id: titleCol
                    anchors {
                        left: parent.left
                        leftMargin: 6
                        verticalCenter: parent.verticalCenter
                    }
                    spacing: 1
                    Row {
                        spacing: 4
                        Txt {
                            text: root.picking ? root.pickYear : Qt.formatDate(new Date(root.year, root.month, 1), "MMMM yyyy")
                            font.pixelSize: Theme.font.large
                            font.weight: Font.Bold
                        }
                        Icon {
                            anchors.verticalCenter: parent.verticalCenter
                            name: root.picking ? "expand_less" : "expand_more"
                            font.pixelSize: 18
                            color: Colors.textOnSurfaceVariant
                        }
                    }
                    Txt {
                        text: Qt.formatDate(root.today, "dddd") + "  ·  " + root.moon(root.today)[1] + " " + root.moon(root.today)[2]
                        font.pixelSize: Theme.font.small
                        color: Colors.textOnSurfaceVariant
                    }
                }
                HoverHandler {
                    id: titleHover
                    cursorShape: Qt.PointingHandCursor
                }
                TapHandler {
                    gesturePolicy: TapHandler.ReleaseWithinBounds
                    onTapped: {
                        root.pickYear = root.year;
                        root.picking = !root.picking;
                    }
                }
            }
            IconButton {
                size: 32
                icon: "chevron_left"
                onClicked: root.picking ? root.pickYear-- : root.shift(-1)
            }
            IconButton {
                size: 32
                icon: "chevron_right"
                onClicked: root.picking ? root.pickYear++ : root.shift(1)
            }
        }

        Grid {
            visible: root.picking
            Layout.fillWidth: true
            columns: 3
            rowSpacing: 8
            columnSpacing: 8
            Repeater {
                model: 12
                delegate: Rectangle {
                    id: mo
                    required property int index
                    readonly property bool on: root.pickYear === root.year && index === root.month
                    readonly property bool now: root.pickYear === root.today.getFullYear() && index === root.today.getMonth()
                    width: (col.width - 16) / 3
                    height: 52
                    radius: on ? 16 : 26
                    color: on ? Colors.primary : moHover.hovered ? Colors.surfaceContainerHighest : Colors.surfaceContainerHigh
                    border.width: now && !on ? 2 : 0
                    border.color: Colors.primary
                    Behavior on radius {
                        Anim {
                            type: "island"
                        }
                    }
                    Txt {
                        anchors.centerIn: parent
                        text: Qt.locale().standaloneMonthName(mo.index, Locale.ShortFormat)
                        font.weight: Font.Bold
                        color: mo.on ? Colors.textOnPrimary : Colors.textOnSurface
                    }
                    HoverHandler {
                        id: moHover
                        cursorShape: Qt.PointingHandCursor
                    }
                    TapHandler {
                        gesturePolicy: TapHandler.ReleaseWithinBounds
                        onTapped: root.jump(root.pickYear, mo.index)
                    }
                }
            }
        }

        Item {
            visible: !root.picking
            Layout.fillWidth: true
            implicitHeight: grid.implicitHeight + names.height + 6
            clip: true
            readonly property real wk: 26
            readonly property real cw: (width - wk) / 7

            Row {
                id: names
                x: parent.wk
                Repeater {
                    model: 7
                    delegate: Txt {
                        required property int index
                        readonly property int dow: (root.first + index) % 7
                        width: names.parent.cw
                        horizontalAlignment: Text.AlignHCenter
                        text: Qt.locale().dayName(dow, Locale.NarrowFormat)
                        font.pixelSize: Theme.font.small
                        font.weight: Font.Bold
                        color: dow === 0 || dow === 6 ? Colors.tertiary : Colors.textOnSurfaceVariant
                    }
                }
            }

            Item {
                id: grid
                y: names.height + 6
                width: parent.width
                implicitHeight: 6 * 44
                NumberAnimation on x {
                    id: slideIn
                    from: root.slide * 60
                    to: 0
                    duration: 320 * Theme.anim.k
                    easing.type: Easing.OutCubic
                }

                Repeater {
                    model: 6
                    delegate: Txt {
                        required property int index
                        y: index * 44 + 13
                        width: grid.parent.wk - 4
                        horizontalAlignment: Text.AlignHCenter
                        text: root.week(root.cells[index * 7 + 3])
                        font.pixelSize: 10
                        font.features: {
                            "tnum": 1
                        }
                        color: Colors.textOnSurfaceVariant
                        opacity: 0.55
                    }
                }

                Repeater {
                    model: root.cells
                    delegate: Item {
                        id: cell
                        required property var modelData
                        required property int index
                        readonly property bool inMonth: modelData.getMonth() === root.month
                        readonly property bool isToday: root.same(modelData, root.today)
                        readonly property bool isPicked: root.same(modelData, root.picked)
                        readonly property bool weekend: modelData.getDay() === 0 || modelData.getDay() === 6
                        readonly property var fc: root.forecast(modelData)
                        readonly property int noteCount: (root.notes[root.key(modelData)] ?? []).length
                        x: grid.parent.wk + (index % 7) * grid.parent.cw
                        y: Math.floor(index / 7) * 44
                        width: grid.parent.cw
                        height: 44
                        MaterialShape {
                            anchors.centerIn: parent
                            width: 40
                            height: 40
                            implicitSize: 40
                            shape: cell.isToday ? MaterialShape.Cookie4Sided : cell.isPicked ? MaterialShape.Square : MaterialShape.Circle
                            color: cell.isToday ? Colors.primary : cell.isPicked ? Colors.secondaryContainer : Colors.surfaceContainerHighest
                            opacity: cell.isToday || cell.isPicked ? 1 : dayHover.hovered ? 1 : 0
                            scale: dayTap.pressed ? 0.85 : 1
                            Behavior on opacity {
                                Anim {
                                    type: "fast"
                                }
                            }
                            Behavior on scale {
                                Anim {
                                    type: "fast"
                                }
                            }
                        }
                        Txt {
                            anchors.horizontalCenter: parent.horizontalCenter
                            anchors.verticalCenter: parent.verticalCenter
                            anchors.verticalCenterOffset: cell.fc && cell.inMonth ? -6 : 0
                            text: cell.modelData.getDate()
                            font.weight: cell.isToday ? Font.Black : Font.Normal
                            font.features: {
                                "tnum": 1
                            }
                            color: cell.isToday ? Colors.textOnPrimary : cell.isPicked ? Colors.textOnSecondaryContainer : cell.weekend
                                                                                                                             ? Colors.tertiary :
                                                                                                                               Colors.textOnSurface
                            opacity: cell.inMonth ? 1 : 0.32
                        }
                        Icon {
                            visible: !!cell.fc && cell.inMonth
                            anchors.horizontalCenter: parent.horizontalCenter
                            anchors.verticalCenter: parent.verticalCenter
                            anchors.verticalCenterOffset: 9
                            name: cell.fc?.icon ?? ""
                            fill: 1
                            font.pixelSize: 12
                            color: cell.isToday ? Colors.textOnPrimary : Colors.textOnSurfaceVariant
                        }
                        Row {
                            visible: cell.noteCount > 0
                            anchors.horizontalCenter: parent.horizontalCenter
                            anchors.bottom: parent.bottom
                            anchors.bottomMargin: 1
                            spacing: 2
                            Repeater {
                                model: Math.min(3, cell.noteCount)
                                delegate: Rectangle {
                                    width: 4
                                    height: 4
                                    radius: 2
                                    color: Colors.tertiary
                                }
                            }
                        }
                        HoverHandler {
                            id: dayHover
                            cursorShape: Qt.PointingHandCursor
                        }
                        TapHandler {
                            id: dayTap
                            gesturePolicy: TapHandler.ReleaseWithinBounds
                            onTapped: {
                                root.picked = cell.isPicked ? null : cell.modelData;
                                if (!cell.inMonth)
                                    root.shift(cell.modelData < new Date(root.year, root.month, 1) ? -1 : 1);
                            }
                        }
                    }
                }
            }
        }

        Rectangle {
            id: detail
            visible: !!root.picked && !root.picking
            Layout.fillWidth: true
            implicitHeight: detailCol.implicitHeight + 24
            radius: 20
            color: Colors.surfaceContainer
            readonly property var fc: root.picked ? root.forecast(root.picked) : null
            readonly property var list: root.picked ? (root.notes[root.key(root.picked)] ?? []) : []

            ColumnLayout {
                id: detailCol
                anchors {
                    left: parent.left
                    right: parent.right
                    top: parent.top
                    margins: 12
                }
                spacing: 8
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10
                    Column {
                        Layout.fillWidth: true
                        Txt {
                            text: root.picked ? Qt.formatDate(root.picked, "dddd d MMMM") : ""
                            font.weight: Font.Bold
                        }
                        Txt {
                            text: root.picked ? root.relative(root.picked) + "  ·  " + root.moon(root.picked)[1] + " " + root.moon(root.picked)[2] : ""
                            font.pixelSize: Theme.font.small
                            color: Colors.textOnSurfaceVariant
                        }
                    }
                    Rectangle {
                        visible: !!detail.fc
                        implicitWidth: fcRow.implicitWidth + 16
                        implicitHeight: 30
                        radius: 15
                        color: Colors.surfaceContainerHigh
                        Row {
                            id: fcRow
                            anchors.centerIn: parent
                            spacing: 5
                            Icon {
                                anchors.verticalCenter: parent.verticalCenter
                                name: detail.fc?.icon ?? ""
                                fill: 1
                                font.pixelSize: 16
                            }
                            Txt {
                                anchors.verticalCenter: parent.verticalCenter
                                text: detail.fc ? Math.round(detail.fc.max) + "° / " + Math.round(detail.fc.min) + "°" : ""
                                font.pixelSize: Theme.font.small
                                font.weight: Font.Bold
                            }
                        }
                    }
                }
                Repeater {
                    model: detail.list
                    delegate: Rectangle {
                        id: note
                        required property var modelData
                        required property int index
                        Layout.fillWidth: true
                        implicitHeight: Math.max(34, noteText.implicitHeight + 14)
                        radius: 12
                        color: noteHover.hovered ? Colors.surfaceContainerHighest : Colors.surfaceContainerHigh
                        Rectangle {
                            x: 0
                            width: 4
                            height: parent.height
                            radius: 2
                            color: Colors.tertiary
                        }
                        Txt {
                            id: noteText
                            anchors {
                                left: parent.left
                                leftMargin: 14
                                right: delBtn.left
                                rightMargin: 6
                                verticalCenter: parent.verticalCenter
                            }
                            text: note.modelData
                            wrapMode: Text.Wrap
                        }
                        IconButton {
                            id: delBtn
                            anchors {
                                right: parent.right
                                rightMargin: 4
                                verticalCenter: parent.verticalCenter
                            }
                            size: 26
                            icon: "close"
                            opacity: noteHover.hovered ? 1 : 0.35
                            onClicked: root.removeNote(root.picked, note.index)
                        }
                        HoverHandler {
                            id: noteHover
                        }
                    }
                }
                Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: 38
                    radius: 19
                    color: Colors.surfaceContainerHighest
                    border.width: input.activeFocus ? 2 : 0
                    border.color: Colors.primary
                    Icon {
                        id: plus
                        anchors {
                            left: parent.left
                            leftMargin: 12
                            verticalCenter: parent.verticalCenter
                        }
                        name: "add"
                        font.pixelSize: 18
                        color: Colors.textOnSurfaceVariant
                    }
                    TextInput {
                        id: input
                        anchors {
                            left: plus.right
                            leftMargin: 8
                            right: parent.right
                            rightMargin: 14
                            verticalCenter: parent.verticalCenter
                        }
                        clip: true
                        color: Colors.textOnSurface
                        font.pixelSize: Theme.font.normal
                        font.family: Theme.font.family
                        selectByMouse: true
                        onAccepted: {
                            root.addNote(root.picked, text);
                            text = "";
                        }
                        Txt {
                            anchors.verticalCenter: parent.verticalCenter
                            visible: !input.text
                            text: detail.list.length ? "Add another note…" : "Add a note for this day…"
                            color: Colors.textOnSurfaceVariant
                        }
                    }
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 10
            Txt {
                Layout.fillWidth: true
                text: "Week " + root.week(root.today) + "  ·  day " + root.dayOfYear(root.today) + " of " + root.yearDays
                font.pixelSize: Theme.font.small
                color: Colors.textOnSurfaceVariant
                elide: Text.ElideRight
            }
            Rectangle {
                visible: !root.here || !!root.picked
                implicitWidth: todayTxt.implicitWidth + 20
                implicitHeight: 26
                radius: 13
                color: todayHover.hovered ? Colors.secondaryContainer : Colors.surfaceContainerHigh
                Txt {
                    id: todayTxt
                    anchors.centerIn: parent
                    text: "Today"
                    font.pixelSize: Theme.font.small
                    font.weight: Font.Bold
                }
                HoverHandler {
                    id: todayHover
                    cursorShape: Qt.PointingHandCursor
                }
                TapHandler {
                    gesturePolicy: TapHandler.ReleaseWithinBounds
                    onTapped: root.goToday()
                }
            }
            Rectangle {
                implicitWidth: 64
                implicitHeight: 6
                radius: 3
                color: Colors.surfaceContainerHighest
                Rectangle {
                    width: parent.width * root.dayOfYear(root.today) / root.yearDays
                    height: parent.height
                    radius: 3
                    color: Colors.primary
                }
            }
            Txt {
                text: Math.round(100 * root.dayOfYear(root.today) / root.yearDays) + "%"
                font.pixelSize: Theme.font.small
                font.weight: Font.Bold
                color: Colors.textOnSurfaceVariant
            }
        }
    }
}
