pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

Singleton {
    id: root

    readonly property string cli: Quickshell.shellDir + "/cli/target/release/najm"
    property var list: []
    property bool open: false
    onOpenChanged: if (open) {
                       query = "";
                       type = "";
                       current = 0;
                       refresh();
                   }

    property string query: ""
    property string type: ""
    readonly property var filters: [
        {
            key: "",
            name: "All",
            icon: "apps"
        },
        {
            key: "pinned",
            name: "Pinned",
            icon: "push_pin"
        },
        {
            key: "text",
            name: "Text",
            icon: "notes"
        },
        {
            key: "link",
            name: "Links",
            icon: "link"
        },
        {
            key: "image",
            name: "Images",
            icon: "image"
        },
        {
            key: "code",
            name: "Code",
            icon: "code"
        },
        {
            key: "color",
            name: "Colours",
            icon: "palette"
        },
        {
            key: "path",
            name: "Files",
            icon: "folder"
        }
    ]
    function count(key) {
        return key === "" ? list.length : key === "pinned" ? list.filter(e => e.pinned).length : list.filter(e => e.type === key).length;
    }
    readonly property var results: {
        const q = query.trim().toLowerCase();
        return list.filter(e => (type === "" || (type === "pinned" ? e.pinned : e.type === type)) && (!q || e.text.toLowerCase().includes(
                                                                                                          q) || (e.type === "image"
                                                                                                                 && "image picture".includes(
                                                                                                                     q))));
    }
        property int current: 0
        readonly property var entry: results[current] ?? null
        onResultsChanged: current = Math.max(0, Math.min(current, results.length - 1))
        function move(d) {
        if (results.length)
        current = Math.max(0, Math.min(results.length - 1, current + d));
    }
        function cycle(d) {
        const i = filters.findIndex(f => f.key === type);
        type = filters[(i + d + filters.length) % filters.length].key;
        current = 0;
    }

        property string full: ""
        property int fullId: -1
        onEntryChanged: {
        if (!entry || entry.kind === "image") {
        fullId = -1;
        full = "";
        return;
    }
        if (entry.id === fullId)
        return;
        fullId = entry.id;
        full = entry.text;
        if (entry.chars > entry.text.length) {
        getter.command = [cli, "clip", "get", String(entry.id)];
        getter.running = true;
    }
    }
        Process {
        id: getter
        stdout: StdioCollector {
        onStreamFinished: root.full = text
    }
    }

        Process {
        id: watcher
        running: Config.clip.enabled
        command: ["wl-paste", "--watch", root.cli, "clip", "store", "--max", String(Config.clip.max)]
        onExited: if (Config.clip.enabled)
        restart.start()
    }
        Timer {
        id: restart
        interval: 3000
        onTriggered: if (Config.clip.enabled)
        watcher.running = true
    }

        function refresh() {
        if (!lister.running)
        lister.running = true;
        else
        again = true;
    }
        property bool again: false
        Process {
        id: lister
        command: [root.cli, "clip", "list", "--limit", String(Config.clip.max + 50)]
        stdout: StdioCollector {
        onStreamFinished: {
        try {
        root.list = JSON.parse(text);
    } catch (e) {}
    }
    }
        onExited: if (root.again) {
        root.again = false;
        root.refresh();
    }
    }
        Timer {
        id: soon
        interval: 250
        onTriggered: root.refresh()
    }
        function after(args) {
        const p = Qt.createQmlObject('import Quickshell.Io; Process {}', root);
        p.command = [cli].concat(args);
        p.exited.connect(() => {
        if (root.open)
        soon.restart();
        p.destroy();
    });
        p.running = true;
    }

        function copy(e) {
        if (e)
        after(["clip", "copy", String(e.id)]);
    }
        function pick(e) {
        copy(e);
        open = false;
    }
        function remove(e) {
        if (!e)
        return;
        list = list.filter(x => x.id !== e.id);
        after(["clip", "rm", String(e.id)]);
    }
        function pin(e) {
        if (!e)
        return;
        list = list.map(x => x.id === e.id ? Object.assign({}, x, {
        pinned: !x.pinned
    }) : x);
        after(["clip", "pin", String(e.id)]);
    }
        function clear() {
        list = list.filter(e => e.pinned);
        after(["clip", "clear"]);
    }

        function openIt(e) {
        if (!e)
        return;
        if (e.type === "link")
        Qt.openUrlExternally(e.text.trim().startsWith("www.") ? "https://" + e.text.trim() : e.text.trim());
        else if (e.type === "path")
        Quickshell.execDetached(["xdg-open", e.text.trim().replace(/^file:\/\//, "").replace(/^~/, Quickshell.env("HOME"))]);
        else if (e.type === "image")
        Quickshell.execDetached(["swappy", "-f", e.path]);
        open = false;
    }

        signal openRequested
        onOpenRequested: open = true
        IpcHandler {
        target: "clip"
        function open(): void {
        root.open = true;
    }
        function toggle(): void {
        root.open = !root.open;
    }
        function close(): void {
        root.open = false;
    }
        function clear(): void {
        root.clear();
    }
    }
    }
