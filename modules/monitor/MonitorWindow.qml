import QtQuick
import QtQuick.Layouts
import M3Shapes
import Quickshell
import Quickshell.Widgets
import "../../components"
import "../../services"
import "../../theme"

FloatingWindow {
    id: win
    title: "System monitor"
    implicitWidth: 1240
    implicitHeight: 800
    minimumSize: Qt.size(980, 640)
    color: Colors.surface
    signal finished
    onVisibleChanged: if (!visible)
                          finished()

    Component.onCompleted: Sys.wanted++
    Component.onDestruction: Sys.wanted--

    property int page: 0
    readonly property var pages: [
        {
            title: "Overview",
            icon: "dashboard",
            shape: MaterialShape.Cookie9Sided
        },
        {
            title: "Processes",
            icon: "list_alt",
            shape: MaterialShape.Pill
        },
        {
            title: "Resources",
            icon: "monitoring",
            shape: MaterialShape.SoftBurst
        }
    ]
    readonly property var d: Sys.now
    property real spin: 0
    NumberAnimation on spin {
        from: 0
        to: 360
        duration: 30000
        loops: Animation.Infinite
        running: win.visible
    }

    function loadColor(p) {
        return p > 85 ? Colors.error : p > 60 ? Colors.tertiary : Colors.primary;
    }
    function appIcon(name) {
        const e = DesktopEntries.heuristicLookup(name);
        return e?.icon ? Quickshell.iconPath(e.icon, true) : "";
    }

    Item {
        anchors.fill: parent
        focus: true
        Keys.onPressed: e => {
            if (e.key === Qt.Key_Escape)
                win.visible = false;
            else if (e.key >= Qt.Key_1 && e.key <= Qt.Key_3 && !(e.modifiers & Qt.ControlModifier))
                win.page = e.key - Qt.Key_1;
            else if (e.key === Qt.Key_Slash) {
                win.page = 1;
                Qt.callLater(() => procPage.item?.focusSearch());
            } else
                return;
            e.accepted = true;
        }

        ColumnLayout {
            id: rail
            anchors {
                left: parent.left
                top: parent.top
                bottom: parent.bottom
                margins: 14
            }
            width: 220
            spacing: 6

            RowLayout {
                Layout.fillWidth: true
                Layout.bottomMargin: 14
                spacing: 12
                MaterialShape {
                    implicitSize: 52
                    shape: MaterialShape.Cookie9Sided
                    color: win.loadColor(win.d?.cpu.total ?? 0)
                    rotation: win.spin
                    Behavior on color {
                        ColorAnimation {
                            duration: 800
                        }
                    }
                    Icon {
                        anchors.centerIn: parent
                        rotation: -parent.rotation
                        name: "monitor_heart"
                        fill: 1
                        font.pixelSize: 26
                        color: Colors.surface
                    }
                }
                ColumnLayout {
                    spacing: 0
                    Txt {
                        text: "Monitor"
                        font.pixelSize: 20
                        font.weight: Font.Bold
                    }
                    Txt {
                        text: win.d ? "up " + Sys.duration(win.d.uptime) : "starting…"
                        font.pixelSize: Theme.font.small
                        color: Colors.textOnSurfaceVariant
                    }
                }
            }

            Repeater {
                model: win.pages
                delegate: Rectangle {
                    id: nav
                    required property var modelData
                    required property int index
                    readonly property bool on: win.page === index
                    Layout.fillWidth: true
                    implicitHeight: 54
                    radius: on ? 27 : 16
                    color: on ? Colors.secondaryContainer : nm.containsMouse ? Colors.surfaceContainerHigh : Colors.surfaceContainer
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
                    RowLayout {
                        anchors {
                            fill: parent
                            leftMargin: 8
                            rightMargin: 14
                        }
                        spacing: 12
                        MaterialShape {
                            implicitSize: 38
                            shape: nav.on ? nav.modelData.shape : MaterialShape.Circle
                            color: nav.on ? Colors.primaryContainer : Colors.surfaceContainerHigh
                            animationDuration: Theme.anim.island
                            animationEasing.type: Easing.OutBack
                            Icon {
                                anchors.centerIn: parent
                                name: nav.modelData.icon
                                fill: nav.on ? 1 : 0
                                font.pixelSize: 20
                                color: nav.on ? Colors.textOnPrimaryContainer : Colors.primary
                            }
                        }
                        Txt {
                            Layout.fillWidth: true
                            text: nav.modelData.title
                            font.pixelSize: Theme.font.large - 1
                            font.weight: nav.on ? Font.DemiBold : Font.Medium
                            color: nav.on ? Colors.textOnSecondaryContainer : Colors.textOnSurface
                        }
                        Txt {
                            text: nav.index + 1
                            font.pixelSize: Theme.font.small
                            color: Colors.textOnSurfaceVariant
                            opacity: 0.6
                        }
                    }
                    MouseArea {
                        id: nm
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: win.page = nav.index
                    }
                }
            }

            Item {
                Layout.fillHeight: true
            }

            Rectangle {
                Layout.fillWidth: true
                implicitHeight: glance.implicitHeight + 24
                radius: 22
                color: Colors.surfaceContainer
                ColumnLayout {
                    id: glance
                    anchors {
                        left: parent.left
                        right: parent.right
                        top: parent.top
                        margins: 14
                    }
                    spacing: 8
                    Mini {
                        label: "CPU"
                        value: win.d?.cpu.total ?? 0
                        text: Math.round(win.d?.cpu.total ?? 0) + "%"
                    }
                    Mini {
                        label: "Memory"
                        value: win.d ? 100 * win.d.mem.used / win.d.mem.total : 0
                        text: Sys.bytes(win.d?.mem.used)
                    }
                    Mini {
                        label: "GPU"
                        visible: !!win.d?.gpu
                        value: win.d?.gpu?.busy ?? 0
                        text: Math.round(win.d?.gpu?.busy ?? 0) + "%"
                    }
                }
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: 4
                Txt {
                    text: "Every"
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                    Layout.rightMargin: 4
                }
                Repeater {
                    model: [500, 1000, 2000]
                    delegate: Rectangle {
                        required property var modelData
                        readonly property bool on: Sys.interval === modelData
                        Layout.fillWidth: true
                        implicitHeight: 30
                        radius: on ? 10 : 15
                        color: on ? Colors.primary : im.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainerHigh
                        Behavior on color {
                            ColorAnimation {
                                duration: Theme.anim.fast
                            }
                        }
                        Txt {
                            anchors.centerIn: parent
                            text: parent.modelData / 1000 + " s"
                            font.pixelSize: Theme.font.small
                            font.weight: Font.DemiBold
                            color: parent.on ? Colors.textOnPrimary : Colors.textOnSurface
                        }
                        MouseArea {
                            id: im
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: Sys.interval = parent.modelData
                        }
                    }
                }
            }
        }

        Rectangle {
            anchors {
                left: rail.right
                right: parent.right
                top: parent.top
                bottom: parent.bottom
                margins: 14
            }
            radius: 30
            color: Colors.surfaceContainerLow
            clip: true

            Loader {
                anchors.fill: parent
                anchors.margins: 18
                active: win.page === 0
                visible: active
                sourceComponent: overview
            }
            Loader {
                id: procPage
                anchors.fill: parent
                anchors.margins: 18
                active: win.page === 1
                visible: active
                sourceComponent: processes
            }
            Loader {
                anchors.fill: parent
                anchors.margins: 18
                active: win.page === 2
                visible: active
                sourceComponent: resources
            }

            Column {
                anchors.centerIn: parent
                visible: !win.d
                spacing: 12
                MaterialShape {
                    anchors.horizontalCenter: parent.horizontalCenter
                    implicitSize: 80
                    shape: MaterialShape.SoftBurst
                    color: Colors.primaryContainer
                    rotation: win.spin * 4
                }
                Txt {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: "Reading the system…"
                    color: Colors.textOnSurfaceVariant
                }
            }
        }
    }

    Component {
        id: overview
        GridLayout {
            visible: !!win.d
            columns: 4
            rowSpacing: 14
            columnSpacing: 14

            Card {
                Layout.fillWidth: true
                Layout.preferredWidth: 1
                Layout.preferredHeight: 270
                icon: "memory"
                title: "CPU"
                note: win.d ? (win.d.cpu.freq / 1000).toFixed(2) + " GHz" : ""
                RowLayout {
                    Layout.fillWidth: true
                    Ring {
                        value: win.d?.cpu.total ?? 0
                        color: win.loadColor(value)
                        label: (win.d?.cpu.temp ?? 0).toFixed(0) + " °C"
                    }
                }
                Graph {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    values: Sys.cpuHist
                    slots: 60
                    grid: false
                    color: win.loadColor(win.d?.cpu.total ?? 0)
                }
                Txt {
                    Layout.fillWidth: true
                    text: win.d?.cpu.name ?? ""
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                    elide: Text.ElideRight
                }
            }

            Card {
                Layout.fillWidth: true
                Layout.preferredWidth: 1
                Layout.preferredHeight: 270
                icon: "memory_alt"
                title: "Memory"
                note: Sys.bytes(win.d?.mem.total)
                Ring {
                    value: win.d ? 100 * win.d.mem.used / win.d.mem.total : 0
                    color: Colors.secondary
                    text: Sys.bytes(win.d?.mem.used, 1)
                    label: Math.round(value) + "% used"
                }
                Bar {
                    label: "Cached"
                    value: win.d ? 100 * win.d.mem.cached / win.d.mem.total : 0
                    text: Sys.bytes(win.d?.mem.cached)
                    tint: Colors.tertiary
                }
                Bar {
                    label: "Swap"
                    visible: (win.d?.mem.swapTotal ?? 0) > 0
                    value: win.d && win.d.mem.swapTotal ? 100 * win.d.mem.swapUsed / win.d.mem.swapTotal : 0
                    text: Sys.bytes(win.d?.mem.swapUsed) + " / " + Sys.bytes(win.d?.mem.swapTotal)
                    tint: Colors.error
                }
            }

            Card {
                Layout.fillWidth: true
                Layout.preferredWidth: 1
                Layout.preferredHeight: 270
                icon: "developer_board"
                title: "Graphics"
                note: win.d?.gpu ? (win.d.gpu.temp ?? 0).toFixed(0) + " °C" : "not found"
                Ring {
                    visible: !!win.d?.gpu
                    value: win.d?.gpu?.busy ?? 0
                    color: Colors.tertiary
                    label: "busy"
                }
                Bar {
                    visible: !!win.d?.gpu?.vramTotal
                    label: "Video memory"
                    value: win.d?.gpu?.vramTotal ? 100 * win.d.gpu.vramUsed / win.d.gpu.vramTotal : 0
                    text: Sys.bytes(win.d?.gpu?.vramUsed) + " / " + Sys.bytes(win.d?.gpu?.vramTotal)
                    tint: Colors.tertiary
                }
                Item {
                    Layout.fillHeight: true
                }
            }

            Card {
                Layout.fillWidth: true
                Layout.preferredWidth: 1
                Layout.preferredHeight: 270
                icon: (win.d?.net.iface ?? "").startsWith("w") ? "wifi" : "lan"
                title: "Network"
                note: win.d?.net.iface ?? ""
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 16
                    Speed {
                        icon: "south"
                        label: "Down"
                        text: Sys.rate(win.d?.net.rx)
                        tint: Colors.primary
                    }
                    Speed {
                        icon: "north"
                        label: "Up"
                        text: Sys.rate(win.d?.net.tx)
                        tint: Colors.tertiary
                    }
                }
                Graph {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    values: Sys.rxHist
                    values2: Sys.txHist
                    max: 0
                    slots: 60
                    grid: false
                }
                Txt {
                    text: "Since start  ↓ " + Sys.bytes(win.d?.net.rxTotal) + "   ↑ " + Sys.bytes(win.d?.net.txTotal)
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                }
            }

            Card {
                Layout.columnSpan: 2
                Layout.fillWidth: true
                Layout.preferredWidth: 2
                Layout.fillHeight: true
                icon: "grid_view"
                title: "Cores"
                note: (win.d?.cpu.count ?? 0) + " threads · load " + (win.d?.load ?? []).map(l => l.toFixed(2)).join("  ")
                GridLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    columns: Math.ceil((win.d?.cpu.cores.length ?? 0) / 2)
                    rowSpacing: 8
                    columnSpacing: 8
                    Repeater {
                        model: win.d?.cpu.cores.length ?? 0
                        delegate: Rectangle {
                            id: core
                            required property int index
                            readonly property real modelData: win.d?.cpu.cores[index] ?? 0
                            Layout.fillWidth: true
                            Layout.fillHeight: true
                            radius: 16
                            color: Colors.surfaceContainerHigh

                            Rectangle {
                                anchors {
                                    left: parent.left
                                    right: parent.right
                                    bottom: parent.bottom
                                }
                                anchors.margins: 3
                                height: Math.max(core.modelData > 0.5 ? 6 : 0, (parent.height - 6) * core.modelData / 100)
                                radius: 13
                                color: Qt.alpha(win.loadColor(core.modelData), 0.30 + core.modelData / 200)
                                Behavior on height {
                                    NumberAnimation {
                                        duration: 500
                                        easing.type: Easing.OutCubic
                                    }
                                }
                            }
                            Column {
                                anchors.centerIn: parent
                                Txt {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    text: Math.round(core.modelData) + "%"
                                    font.weight: Font.Bold
                                    font.features: {
                                        "tnum": 1
                                    }
                                }
                                Txt {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    text: "core " + core.index
                                    font.pixelSize: 10
                                    color: Colors.textOnSurfaceVariant
                                }
                            }
                        }
                    }
                }
            }

            Card {
                Layout.columnSpan: 2
                Layout.rowSpan: 2
                Layout.fillWidth: true
                Layout.preferredWidth: 2
                Layout.fillHeight: true
                icon: "local_fire_department"
                title: "Busiest now"
                note: (win.d?.tasks ?? 0) + " processes · " + (win.d?.threads ?? 0) + " threads"
                Repeater {
                    model: Math.min(8, win.d?.procs.length ?? 0)
                    delegate: ProcRow {
                        required property int index
                        Layout.fillWidth: true
                        p: win.d?.procs[index] ?? null
                        compact: true
                    }
                }
                Item {
                    Layout.fillHeight: true
                }
                Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: 40
                    radius: 20
                    color: allMa.containsMouse ? Colors.primaryContainer : Colors.surfaceContainerHigh
                    Behavior on color {
                        ColorAnimation {
                            duration: Theme.anim.fast
                        }
                    }
                    Txt {
                        anchors.centerIn: parent
                        text: "All processes  →"
                        font.weight: Font.DemiBold
                    }
                    MouseArea {
                        id: allMa
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: win.page = 1
                    }
                }
            }

            Card {
                Layout.columnSpan: 2
                Layout.fillWidth: true
                Layout.preferredWidth: 2
                Layout.fillHeight: true
                icon: "hard_drive"
                title: "Disks"
                note: "read " + Sys.rate(win.d?.io.read) + " · write " + Sys.rate(win.d?.io.write) + (win.d?.diskTemp ? " · " + win.d.diskTemp.toFixed(
                                                                                                                            0) + " °C" : "")
                Repeater {
                    model: win.d?.disks.length ?? 0
                    delegate: Bar {
                        required property int index
                        readonly property var modelData: win.d?.disks[index] ?? ({
                                                                                     mount: "",
                                                                                     dev: "",
                                                                                     used: 0,
                                                                                     total: 1
                                                                                 })
                        label: modelData.mount + "   " + modelData.dev.replace("/dev/", "")
                        value: 100 * modelData.used / modelData.total
                        text: Sys.bytes(modelData.used) + " / " + Sys.bytes(modelData.total)
                        tint: value > 90 ? Colors.error : Colors.primary
                    }
                }
                Item {
                    Layout.fillHeight: true
                }
            }
        }
    }

    Component {
        id: processes
        Item {
            id: pp
            function focusSearch() {
                search.forceActiveFocus();
            }
            property string query: ""
            property string sort: "cpu"
            property bool grouped: false
            property int selected: -1
            property bool armed: false
            readonly property var sel: (win.d?.procs ?? []).find(p => p.pid === selected) ?? null
            readonly property var rows: {
                const q = query.toLowerCase();
                let list = (win.d?.procs ?? []).filter(p => !q || p.name.toLowerCase().includes(q) || p.cmd.toLowerCase().includes(q)
                                                            || String(p.pid).startsWith(q) || p.user.includes(q));
                if (grouped) {
                    const by = {};
                    for (const p of list) {
                        const g = by[p.name] ?? (by[p.name] = {
                                                     name: p.name,
                                                     pid: p.pid,
                                                     user: p.user,
                                                     cpu: 0,
                                                     mem: 0,
                                                     memPct: 0,
                                                     count: 0,
                                                     cmd: p.cmd,
                                                     threads: 0,
                                                     state: p.state
                                                 });
                        g.cpu += p.cpu;
                        g.mem += p.mem;
                        g.memPct += p.memPct;
                        g.count++;
                        g.threads += p.threads;
                    }
                    list = Object.values(by);
                }
                const key = {
                    cpu: (a, b) => b.cpu - a.cpu || b.mem - a.mem,
                    mem: (a, b) => b.mem - a.mem,
                    name: (a, b) => a.name.localeCompare(b.name),
                    pid: (a, b) => a.pid - b.pid
                }[sort];
                const sorted = list.slice().sort(key);

                if (holding && order.length) {
                    const at = {};
                    order.forEach((id, i) => at[id] = i);
                    const idOf = p => grouped ? p.name : p.pid;
                    return sorted.sort((a, b) => (at[idOf(a)] ?? 1e6) - (at[idOf(b)] ?? 1e6));
                }
                    return sorted;
                }
                    property bool holding: false
                    property var order: []
                    onRowsChanged: if (!holding)
                    order = rows.map(p => grouped ? p.name : p.pid)

                    RowLayout {
                    anchors.fill: parent
                    spacing: 14

                    ColumnLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 10

                    RowLayout {
                    Layout.fillWidth: true
                    spacing: 8
                    Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: 46
                    radius: 23
                    color: Colors.surfaceContainerHigh
                    RowLayout {
                    anchors {
                    fill: parent
                    leftMargin: 16
                    rightMargin: 10
                }
                    Icon {
                    name: "search"
                    font.pixelSize: 20
                    color: Colors.primary
                }
                    TextInput {
                    id: search
                    Layout.fillWidth: true
                    color: Colors.textOnSurface
                    font.family: Theme.font.family
                    font.pixelSize: Theme.font.normal
                    clip: true
                    onTextChanged: pp.query = text
                    Keys.onEscapePressed: {
                    if (text)
                    text = "";
                    else
                    win.visible = false;
                }
                    Txt {
                    visible: !parent.text
                    text: "Name, command, PID or user"
                    color: Colors.textOnSurfaceVariant
                }
                }
                    Txt {
                    text: pp.rows.length
                    color: Colors.textOnSurfaceVariant
                    font.pixelSize: Theme.font.small
                }
                }
                }
                    Repeater {
                    model: [
                    {
                    k: "cpu",
                    t: "CPU"
                },
                    {
                    k: "mem",
                    t: "Memory"
                },
                    {
                    k: "name",
                    t: "Name"
                },
                    {
                    k: "pid",
                    t: "PID"
                }
                    ]
                    delegate: Chip {
                    required property var modelData
                    text: modelData.t
                    on: pp.sort === modelData.k
                    onClicked: pp.sort = modelData.k
                }
                }
                    Chip {
                    text: "By app"
                    icon: "stacks"
                    on: pp.grouped
                    onClicked: pp.grouped = !pp.grouped
                }
                }

                    RowLayout {
                    Layout.fillWidth: true
                    Layout.leftMargin: 62
                    Layout.rightMargin: 16
                    Txt {
                    Layout.fillWidth: true
                    text: pp.grouped ? "App" : "Process"
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                }
                    Txt {
                    Layout.preferredWidth: 150
                    Layout.maximumWidth: 150
                    text: "CPU"
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                }
                    Txt {
                    Layout.preferredWidth: 110
                    text: "Memory"
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                }
                }

                    ListView {
                    id: list
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    clip: true
                    spacing: 4
                    model: pp.rows.length
                    boundsBehavior: Flickable.StopAtBounds
                    HoverHandler {
                    onHoveredChanged: pp.holding = hovered
                }
                    delegate: ProcRow {
                    required property int index
                    readonly property var modelData: pp.rows[index] ?? null
                    width: list.width
                    p: modelData
                    group: pp.grouped
                    selected: !pp.grouped && modelData?.pid === pp.selected
                    onPicked: {
                    pp.selected = modelData?.pid ?? -1;
                    pp.armed = false;
                }
                }
                }
                }

                    Rectangle {
                    Layout.preferredWidth: 300
                    Layout.fillHeight: true
                    visible: !!pp.sel
                    radius: 26
                    color: Colors.surfaceContainer
                    ColumnLayout {
                    anchors {
                    fill: parent
                    margins: 18
                }
                    spacing: 12
                    RowLayout {
                    spacing: 12
                    Item {
                    implicitWidth: 52
                    implicitHeight: 52
                    MaterialShape {
                    anchors.fill: parent
                    implicitSize: 52
                    shape: MaterialShape.Cookie6Sided
                    color: Colors.primaryContainer
                    rotation: win.spin
                }
                    IconImage {
                    anchors.centerIn: parent
                    implicitSize: 30
                    source: win.appIcon(pp.sel?.name ?? "")
                    visible: status === Image.Ready
                }
                }
                    ColumnLayout {
                    spacing: 0
                    Txt {
                    text: pp.sel?.name ?? ""
                    font.pixelSize: 18
                    font.weight: Font.Bold
                    elide: Text.ElideRight
                    Layout.maximumWidth: 180
                }
                    Txt {
                    text: "PID " + (pp.sel?.pid ?? "") + " · " + (pp.sel?.user ?? "")
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                }
                }
                }
                    Bar {
                    label: "CPU"
                    value: Math.min(100, pp.sel?.cpu ?? 0)
                    text: (pp.sel?.cpu ?? 0).toFixed(1) + "%"
                    tint: win.loadColor(pp.sel?.cpu ?? 0)
                }
                    Bar {
                    label: "Memory"
                    value: Math.min(100, (pp.sel?.memPct ?? 0) * 4)
                    text: Sys.bytes(pp.sel?.mem) + " · " + (pp.sel?.memPct ?? 0).toFixed(1) + "%"
                    tint: Colors.secondary
                }
                    GridLayout {
                    columns: 2
                    columnSpacing: 12
                    rowSpacing: 4
                    Fact {
                    k: "State"
                    v: ({
                    R: "Running",
                    S: "Sleeping",
                    D: "Waiting on disk",
                    Z: "Zombie",
                    T: "Stopped",
                    I: "Idle"
                })[pp.sel?.state] ?? (pp.sel?.state ?? "")
                }
                    Fact {
                    k: "Threads"
                    v: pp.sel?.threads ?? ""
                }
                    Fact {
                    k: "Parent"
                    v: pp.sel?.ppid ?? ""
                }
                    Fact {
                    k: "Started"
                    v: pp.sel ? Qt.formatDateTime(new Date(pp.sel.start * 1000), "ddd hh:mm") : ""
                }
                }
                    Txt {
                    text: "Command"
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                }
                    Rectangle {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    radius: 14
                    color: Colors.surfaceContainerHigh
                    Txt {
                    anchors {
                    fill: parent
                    margins: 10
                }
                    text: pp.sel?.cmd || "(none)"
                    font.family: "monospace"
                    font.pixelSize: Theme.font.small
                    verticalAlignment: Text.AlignTop
                    wrapMode: Text.WrapAnywhere
                    elide: Text.ElideRight
                }
                }
                    RowLayout {
                    Layout.fillWidth: true
                    spacing: 8
                    Chip {
                    Layout.fillWidth: true
                    text: "End"
                    icon: "stop_circle"
                    onClicked: {
                    Sys.kill(pp.selected, false);
                    pp.selected = -1;
                }
                }
                    Chip {
                    Layout.fillWidth: true
                    text: pp.armed ? "Sure?" : "Force kill"
                    icon: "dangerous"
                    danger: true
                    onClicked: {
                    if (!pp.armed) {
                    pp.armed = true;
                    return;
                }
                    Sys.kill(pp.selected, true);
                    pp.selected = -1;
                    pp.armed = false;
                }
                }
                }
                }
                }
                }
                    Keys.onDeletePressed: if (pp.selected > 0) {
                    Sys.kill(pp.selected, false);
                    pp.selected = -1;
                }
                }
                }

                    Component {
                    id: resources
                    GridLayout {
                    visible: !!win.d
                    columns: 2
                    rowSpacing: 14
                    columnSpacing: 14
                    Card {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.preferredWidth: 1
                    icon: "memory"
                    title: "CPU"
                    note: Math.round(win.d?.cpu.total ?? 0) + "% · " + ((win.d?.cpu.freq ?? 0) / 1000).toFixed(2) + " GHz"
                    Graph {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    values: Sys.cpuHist
                    color: Colors.primary
                }

                    GridLayout {
                    Layout.fillWidth: true
                    columns: 6
                    rowSpacing: 4
                    columnSpacing: 4
                    Repeater {
                    model: Sys.coreHist.length
                    delegate: Rectangle {
                    required property int index
                    readonly property var modelData: Sys.coreHist[index] ?? []
                    Layout.fillWidth: true
                    implicitHeight: 30
                    radius: 8
                    color: Colors.surfaceContainerHigh
                    clip: true
                    Graph {
                    anchors.fill: parent
                    values: parent.modelData
                    slots: 60
                    grid: false
                    color: Colors.secondary
                }
                }
                }
                }
                }
                    Card {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.preferredWidth: 1
                    icon: "memory_alt"
                    title: "Memory & swap"
                    note: Sys.bytes(win.d?.mem.used) + " of " + Sys.bytes(win.d?.mem.total)
                    Graph {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    values: Sys.memHist
                    values2: Sys.swapHist
                    color: Colors.secondary
                    color2: Colors.error
                }
                    Legend {
                    a: "Memory"
                    b: "Swap"
                    ca: Colors.secondary
                    cb: Colors.error
                }
                }
                    Card {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.preferredWidth: 1
                    icon: "developer_board"
                    title: "Graphics"
                    note: Math.round(win.d?.gpu?.busy ?? 0) + "% busy"
                    Graph {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    values: Sys.gpuHist
                    color: Colors.tertiary
                }
                }
                    Card {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.preferredWidth: 1
                    icon: "thermostat"
                    title: "Temperature"
                    note: "CPU " + (win.d?.cpu.temp ?? 0).toFixed(0) + " °C" + (win.d?.gpu?.temp ? " · GPU " + win.d.gpu.temp.toFixed(0)
                    + " °C" : "") + (win.d?.diskTemp ? " · disk " + win.d.diskTemp.toFixed(0) + " °C" : "")
                    Graph {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    values: Sys.tempHist
                    max: 100
                    color: Colors.error
                }
                }
                    Card {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.preferredWidth: 1
                    icon: "swap_vert"
                    title: "Network"
                    note: "↓ " + Sys.rate(win.d?.net.rx) + "  ↑ " + Sys.rate(win.d?.net.tx)
                    Graph {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    values: Sys.rxHist
                    values2: Sys.txHist
                    max: 0
                }
                    Legend {
                    a: "Down"
                    b: "Up"
                    ca: Colors.primary
                    cb: Colors.tertiary
                }
                }
                    Card {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.preferredWidth: 1
                    icon: "hard_drive"
                    title: "Disk activity"
                    note: "read " + Sys.rate(win.d?.io.read) + " · write " + Sys.rate(win.d?.io.write)
                    Graph {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    values: Sys.readHist
                    values2: Sys.writeHist
                    max: 0
                    color: Colors.secondary
                }
                    Legend {
                    a: "Read"
                    b: "Write"
                    ca: Colors.secondary
                    cb: Colors.tertiary
                }
                }
                }
                }

                    component Card: Rectangle {
                    id: card
                    property string icon
                    property string title
                    property string note: ""
                    default property alias body: inner.data
                    radius: 26
                    color: Colors.surfaceContainer
                    ColumnLayout {
                    id: inner
                    anchors {
                    fill: parent
                    margins: 16
                }
                    spacing: 10
                    RowLayout {
                    Layout.fillWidth: true
                    spacing: 10
                    Rectangle {
                    implicitWidth: 34
                    implicitHeight: 34
                    radius: 12
                    color: Colors.primaryContainer
                    Icon {
                    anchors.centerIn: parent
                    name: card.icon
                    fill: 1
                    font.pixelSize: 18
                    color: Colors.textOnPrimaryContainer
                }
                }
                    Txt {
                    text: card.title
                    font.weight: Font.Bold
                    font.pixelSize: Theme.font.large
                }
                    Item {
                    Layout.fillWidth: true
                }
                    Txt {
                    text: card.note
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                    elide: Text.ElideRight
                    Layout.maximumWidth: card.width * 0.6
                }
                }
                }
                }
                    component Bar: ColumnLayout {
                    property string label
                    property string text
                    property real value: 0
                    property color tint: Colors.primary
                    Layout.fillWidth: true
                    spacing: 4
                    RowLayout {
                    Layout.fillWidth: true
                    Txt {
                    Layout.fillWidth: true
                    text: parent.parent.label
                    font.pixelSize: Theme.font.small
                    elide: Text.ElideRight
                }
                    Txt {
                    text: parent.parent.text
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                    font.features: {
                    "tnum": 1
                }
                }
                }
                    Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: 10
                    radius: 5
                    color: Colors.surfaceContainerHighest
                    Rectangle {
                    width: parent.width * Math.max(0, Math.min(1, parent.parent.value / 100))
                    height: parent.height
                    radius: 5
                    color: parent.parent.tint
                    Behavior on width {
                    NumberAnimation {
                    duration: 500
                    easing.type: Easing.OutCubic
                }
                }
                }
                }
                }
                    component Mini: RowLayout {
                    property string label
                    property string text
                    property real value: 0
                    Layout.fillWidth: true
                    spacing: 8
                    Txt {
                    Layout.preferredWidth: 56
                    text: parent.label
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                }
                    Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: 6
                    radius: 3
                    color: Colors.surfaceContainerHighest
                    Rectangle {
                    width: parent.width * Math.min(1, parent.parent.value / 100)
                    height: 6
                    radius: 3
                    color: win.loadColor(parent.parent.value)
                    Behavior on width {
                    NumberAnimation {
                    duration: 500
                }
                }
                }
                }
                    Txt {
                    Layout.preferredWidth: 62
                    horizontalAlignment: Text.AlignRight
                    text: parent.text
                    font.pixelSize: Theme.font.small
                    font.features: {
                    "tnum": 1
                }
                }
                }
                    component Speed: ColumnLayout {
                    property string icon
                    property string label
                    property string text
                    property color tint
                    spacing: 0
                    RowLayout {
                    spacing: 4
                    Icon {
                    name: parent.parent.icon
                    font.pixelSize: 16
                    color: parent.parent.tint
                }
                    Txt {
                    text: parent.parent.label
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                }
                }
                    Txt {
                    text: parent.text
                    font.pixelSize: 20
                    font.weight: Font.Bold
                    font.features: {
                    "tnum": 1
                }
                }
                }
                    component Legend: RowLayout {
                    property string a
                    property string b
                    property color ca
                    property color cb
                    spacing: 14
                    Row {
                    spacing: 6
                    Rectangle {
                    width: 12
                    height: 4
                    radius: 2
                    color: parent.parent.ca
                    anchors.verticalCenter: parent.verticalCenter
                }
                    Txt {
                    text: parent.parent.a
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                }
                }
                    Row {
                    spacing: 6
                    Rectangle {
                    width: 12
                    height: 4
                    radius: 2
                    color: parent.parent.cb
                    anchors.verticalCenter: parent.verticalCenter
                }
                    Txt {
                    text: parent.parent.b
                    font.pixelSize: Theme.font.small
                    color: Colors.textOnSurfaceVariant
                }
                }
                }
                    component Fact: ColumnLayout {
                    property string k
                    property var v
                    spacing: 0
                    Txt {
                    text: parent.k
                    font.pixelSize: 10
                    color: Colors.textOnSurfaceVariant
                }
                    Txt {
                    text: String(parent.v)
                    font.weight: Font.DemiBold
                    font.pixelSize: Theme.font.small
                }
                }
                    component Chip: Rectangle {
                    property string text
                    property string icon: ""
                    property bool on: false
                    property bool danger: false
                    signal clicked
                    implicitWidth: cr.implicitWidth + 26
                    implicitHeight: 40
                    radius: on ? 14 : 20
                    color: on ? Colors.secondaryContainer : danger && cm.containsMouse ? Colors.errorContainer : cm.containsMouse
                    ? Colors.surfaceContainerHighest : Colors.surfaceContainerHigh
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
                    id: cr
                    anchors.centerIn: parent
                    spacing: 6
                    Icon {
                    visible: parent.parent.icon !== ""
                    name: parent.parent.icon
                    font.pixelSize: 17
                    anchors.verticalCenter: parent.verticalCenter
                    color: parent.parent.danger ? Colors.error : parent.parent.on ? Colors.textOnSecondaryContainer : Colors.textOnSurface
                }
                    Txt {
                    text: parent.parent.text
                    font.weight: Font.DemiBold
                    anchors.verticalCenter: parent.verticalCenter
                    color: parent.parent.danger ? Colors.error : parent.parent.on ? Colors.textOnSecondaryContainer : Colors.textOnSurface
                }
                }
                    MouseArea {
                    id: cm
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: parent.clicked()
                }
                }

                    component ProcRow: Rectangle {
                    id: row
                    property var p
                    property bool group: false
                    property bool compact: false
                    property bool selected: false
                    signal picked
                    implicitHeight: compact ? 42 : 52
                    radius: compact ? 14 : 18
                    color: selected ? Colors.secondaryContainer : rowHover.hovered ? Colors.surfaceContainerHigh : "transparent"
                    border.width: rowHover.hovered && !selected ? 1 : 0
                    border.color: Qt.alpha(Colors.primary, 0.35)
                    Behavior on color {
                    ColorAnimation {
                    duration: Theme.anim.fast
                }
                }
                    RowLayout {
                    anchors {
                    fill: parent
                    leftMargin: 10
                    rightMargin: 16
                }
                    spacing: 12
                    Rectangle {
                    implicitWidth: row.compact ? 30 : 38
                    implicitHeight: implicitWidth
                    radius: implicitWidth / 2
                    color: Colors.surfaceContainerHighest
                    IconImage {
                    id: ai
                    anchors.centerIn: parent
                    implicitSize: parent.width * 0.62
                    source: win.appIcon(row.p?.name ?? "")
                    visible: status === Image.Ready
                }
                    Icon {
                    anchors.centerIn: parent
                    visible: !ai.visible
                    name: "terminal"
                    font.pixelSize: 16
                    color: Colors.textOnSurfaceVariant
                }
                }
                    ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0
                    Txt {
                    Layout.fillWidth: true
                    text: (row.p?.name ?? "") + (row.group && row.p?.count > 1 ? "  ×" + row.p.count : "")
                    font.weight: Font.DemiBold
                    elide: Text.ElideRight
                    color: row.selected ? Colors.textOnSecondaryContainer : Colors.textOnSurface
                }
                    Txt {
                    visible: !row.compact
                    Layout.fillWidth: true
                    text: row.group ? row.p?.user ?? "" : (row.p?.pid ?? "") + " · " + (row.p?.user ?? "")
                    font.pixelSize: 11
                    color: Colors.textOnSurfaceVariant
                    elide: Text.ElideRight
                }
                }

                    RowLayout {
                    Layout.fillWidth: false
                    Layout.preferredWidth: row.compact ? 110 : 150
                    Layout.maximumWidth: row.compact ? 110 : 150
                    spacing: 8
                    Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: 6
                    radius: 3
                    color: Colors.surfaceContainerHighest
                    Rectangle {
                    width: parent.width * Math.min(1, (row.p?.cpu ?? 0) / 100)
                    height: 6
                    radius: 3
                    color: win.loadColor(row.p?.cpu ?? 0)
                }
                }
                    Txt {
                    Layout.preferredWidth: 48
                    horizontalAlignment: Text.AlignRight
                    text: (row.p?.cpu ?? 0).toFixed(1) + "%"
                    font.pixelSize: Theme.font.small
                    font.features: {
                    "tnum": 1
                }
                }
                }
                    Txt {
                    Layout.preferredWidth: row.compact ? 80 : 110
                    horizontalAlignment: Text.AlignRight
                    text: Sys.bytes(row.p?.mem)
                    font.pixelSize: Theme.font.small
                    font.features: {
                    "tnum": 1
                }
                }
                }
                    HoverHandler {
                    id: rowHover
                    cursorShape: Qt.PointingHandCursor
                }
                    TapHandler {
                    onTapped: {
                    row.picked();
                    if (row.compact)
                    win.page = 1;
                }
                }
                }
                }
