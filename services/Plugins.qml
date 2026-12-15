pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

// Built-in plugins are parts of najm switched by Config.plugins; community plugins are loaded from their folder.
// The CLI (najm plugin …) does installing; this lists, runs actions, keeps plugin settings and runs community plugins.
Singleton {
    id: root
    readonly property string cli: Quickshell.shellDir + "/cli/target/release/najm"

    property var list: []
    property bool loaded: false
    function info(id) {
        return list.find(p => p.id === id) ?? null;
    }
    function on(id) {
        const v = Config.plugins[id];
        if (v !== undefined)
            return !!v;
        return info(id)?.enabled ?? false;
    }

    function refresh() {
        if (lister.running)
            lister.again = true;
        else
            lister.running = true;
    }
    Process {
        id: lister
        property bool again: false
        running: true
        command: [root.cli, "plugin", "list"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    root.list = JSON.parse(text);
                    root.loaded = true;
                } catch (e) {}
            }
        }
        onExited: if (again) {
                      again = false;
                      running = true;
                  }
    }
    // Built-in switches can change from anywhere (the CLI, the installer): keep the list in step
    Connections {
        target: Config.plugins
        function onEmojiChanged() {
            root.refresh();
        }
        function onNightChanged() {
            root.refresh();
        }
        function onTabletChanged() {
            root.refresh();
        }
        function onRgbChanged() {
            root.refresh();
        }
    }

    // ── Actions ──────────────────────────────────────────────────────────
    property var busy: ({})          // id -> "install" | "uninstall" | "switch"
    property var notes: ({})         // id -> { text, error }
    property string lastAdded: ""
    function mark(id, what) {
        const b = Object.assign({}, busy);
        if (what)
            b[id] = what;
        else
            delete b[id];
        busy = b;
    }
    function note(id, text, error) {
        const n = Object.assign({}, notes);
        n[id] = {
            text,
            error: !!error
        };
        notes = n;
    }
    function act(id, what, args) {
        if (busy[id])
            return;
        mark(id, what);
        const p = Qt.createQmlObject('import Quickshell.Io; Process { stdout: StdioCollector {} stderr: StdioCollector {} }', root);
        p.command = [cli, "plugin"].concat(args);
        p.exited.connect(code => {
                             const out = (p.stdout.text + "\n" + p.stderr.text).trim().split("\n").filter(l => l);
                             if (code === 0) {
                                 const added = /^installed (\S+)/.exec(out[0] ?? "");
                                 if (added)
                                     root.lastAdded = added[1];
                                 note(added ? added[1] : id, out.slice(1).join("\n") || (what === "uninstall" ? "Removed" : what === "install" ? "Installed" : ""), false);
                             } else
                                 note(id, (out.pop() ?? "Didn't work").replace(/^Error: /, ""), true);
                             mark(id, "");
                             refresh();
                             p.destroy();
                         });
        p.running = true;
    }
    function install(id) {
        act(id, "install", ["install", id]);
    }
    function uninstall(id, keepData) {
        act(id, "uninstall", ["uninstall", id].concat(keepData ? ["--keep-data"] : []));
    }
    function setOn(id, value) {
        if (Config.plugins[id] !== undefined) {
            Config.plugins[id] = value;
            return;
        }
        act(id, "switch", [value ? "enable" : "disable", id]);
    }
    function runInTerminal(cmd) {
        const term = (Config.apps.terminalCmd || "kitty").split(" ").filter(w => w);
        Quickshell.execDetached(term.concat(["-e", "sh", "-c", cmd + '; echo; printf "Done. Press Enter to close."; read _']));
    }

    // ── Settings of community plugins (drawn from their plugin.json) ──────
    property var settings: ({})
    FileView {
        id: settingsFile
        path: Quickshell.env("HOME") + "/.config/najm/plugin-settings.json"
        watchChanges: true
        onFileChanged: reload()
        onLoaded: {
            try {
                root.settings = JSON.parse(text() || "{}");
            } catch (e) {
                root.settings = {};
            }
        }
        onLoadFailed: root.settings = {}
    }
    function value(id, key) {
        const mine = settings[id]?.[key];
        if (mine !== undefined)
            return mine;
        return (info(id)?.settings ?? []).find(s => s.key === key)?.default;
    }
    function setValue(id, key, v) {
        const all = Object.assign({}, settings);
        all[id] = Object.assign({}, all[id] ?? {}, {
                                    [key]: v
                                });
        settings = all;
        saveSettings.restart();
    }
    Timer {
        id: saveSettings
        interval: 300
        onTriggered: settingsFile.setText(JSON.stringify(root.settings, null, 2))
    }

    // ── Running community plugins ──────────────────────────────────────
    function api(p) {
        return {
            id: p.id,
            dir: p.dir,
            dataDir: p.dataDir,
            colors: Colors,
            theme: Theme,
            config: Config,
            bus: Bus,
            value: k => root.value(p.id, k),
            set: (k, v) => root.setValue(p.id, k, v),
            notify: (title, body, icon) => Quickshell.execDetached(["notify-send", "-a", p.name, "-i", icon || p.icon || "dialog-information", title,
                                                                    body || ""]),
            run: cmd => Quickshell.execDetached(cmd),
            openSettings: () => Bus.openSettings("plugins")
        };
    }
    property var items: ({})
    readonly property string runningKey: list.filter(p => !p.builtin && p.enabled && p.main && p.dir).map(p => p.id + "@" + p.version).join(",")
    onRunningKeyChanged: sync()
    function sync() {
        const want = list.filter(p => !p.builtin && p.enabled && p.main && p.dir);
        const next = {};
        for (const id in items) {
            if (want.some(p => p.id === id))
                next[id] = items[id];
            else
                items[id].destroy();
        }
        for (const p of want) {
            if (next[p.id])
                continue;
            const comp = Qt.createComponent("file://" + p.dir + "/" + p.main);
            if (comp.status !== Component.Ready) {
                note(p.id, comp.errorString().trim(), true);
                continue;
            }
            const obj = comp.createObject(root, {
                                              api: api(p)
                                          });
            if (obj)
                next[p.id] = obj;
            else
                note(p.id, "Couldn't start it", true);
        }
        items = next;
    }

    // What running plugins add to the launcher and the quick panel
    readonly property var commands: {
        const out = [];
        for (const id in items) {
            const p = info(id);
            const cs = items[id].commands ?? [];
            for (let i = 0; i < cs.length; i++)
                out.push(Object.assign({
                                           id: "plugin-" + id + "-" + i,
                                           icon: p?.icon ?? "extension",
                                           image: ""
                                       }, cs[i], {
                                           subtitle: (cs[i].subtitle ? cs[i].subtitle + "  ·  " : "") + (p?.name ?? id)
                                       }));
        }
        return out;
    }
    readonly property var tiles: {
        const out = [];
        for (const id in items)
            if (items[id].tile)
                out.push(Object.assign({
                                           id: id,
                                           icon: info(id)?.icon ?? "extension"
                                       }, items[id].tile));
        return out;
    }

    function size(b) {
        return b < 1024 ? b + " B" : b < 1048576 ? Math.round(b / 1024) + " KB" : (b / 1048576).toFixed(1) + " MB";
    }

    IpcHandler {
        target: "plugins"
        function refresh(): void {
            root.refresh();
        }
        function list(): string {
            return JSON.stringify(root.list.map(p => ({
                                                          id: p.id,
                                                          enabled: p.enabled,
                                                          installed: p.installed
                                                      })));
        }
    }
}
