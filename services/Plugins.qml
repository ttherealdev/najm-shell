pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

// Built-in plugins are parts of najm switched by Config.plugins; community plugins are loaded from their folder.
// The CLI (najm plugin …) installs, updates and removes; this lists, asks it to, and runs community plugins.
Singleton {
    id: root
    readonly property string cli: Quickshell.shellDir + "/cli/target/release/najm"

    // A built-in's switch is a setting of ours: take it from there. The CLI reads the file, which is a moment behind.
    property var found: []
    readonly property var list: found.map(p => p.builtin ? Object.assign({}, p, {
                                                                             enabled: !!Config.plugins[p.id]
                                                                         }) : p)
    property bool loaded: false
    readonly property var updates: list.filter(p => p.update)
    function info(id) {
        return list.find(p => p.id === id) ?? null;
    }
    function on(id) {
        return Config.plugins[id] ?? info(id)?.enabled ?? false;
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
                    root.found = JSON.parse(text);
                    root.loaded = true;
                } catch (e) {
                    console.warn("plugins:", e);
                }
            }
        }
        onExited: if (again) {
                      again = false;
                      running = true;
                  }
    }

    // ── Actions ──────────────────────────────────────────────────────────
    property var busy: ({})          // id -> "install" | "update" | "uninstall" | "switch"
    property var notes: ({})         // id -> { text, error }
    signal installed(string id)

    function without(map, key) {
        const m = Object.assign({}, map);
        delete m[key];
        return m;
    }
    function note(id, text, error) {
        notes = Object.assign({}, notes, {
                                  [id]: {
                                      text,
                                      error: !!error
                                  }
                              });
    }
    // "Error: couldn't download X\n\nCaused by:\n    it's private" -> "couldn't download X: it's private"
    function reason(text) {
        const lines = text.split("\n").map(l => l.trim().replace(/^(Error: |\d+: )/, "")).filter(l => l && l !== "Caused by:");
        return lines.join(": ") || "That didn't work";
    }
    Component {
        id: runner
        Process {
            property string subject
            property string what
            command: [root.cli, "plugin"]
            running: true
            stdout: StdioCollector {
                id: out
            }
            stderr: StdioCollector {
                id: err
            }
            onExited: code => {
                          root.busy = root.without(root.busy, subject);
                          if (code === 0) {
                              const said = root.answer(out.text);
                              if (said)
                                  root.note(said.id, said.text, false);
                              if (said && what === "install")
                                  root.installed(said.id);
                          } else
                              root.note(subject, root.reason(err.text), true);
                          root.refresh();
                          destroy();
                      }
        }
    }
    function answer(text) {
        try {
            return JSON.parse(text.trim().split("\n").pop());
        } catch (e) {
            return null;
        }
    }
    function act(id, what, args) {
        if (busy[id])
            return;
        busy = Object.assign({}, busy, {
                                 [id]: what
                             });
        notes = without(notes, id);
        runner.createObject(root, {
                                subject: id,
                                what,
                                command: [cli, "plugin"].concat(args)
                            });
    }
    function install(target) {
        act(target, "install", ["install", target]);
    }
    function update(id) {
        act(id, "update", ["update", id]);
    }
    function updateAll() {
        for (const p of updates)
            update(p.id);
    }
    function uninstall(id, keepData) {
        act(id, "uninstall", ["uninstall", id].concat(keepData ? ["--keep-data"] : []));
    }
    function setOn(id, value) {
        if (Config.plugins[id] !== undefined)
            Config.plugins[id] = value;
        else
            act(id, "switch", [value ? "enable" : "disable", id]);
    }

    // Newer versions: asked for when the plugins page is open, a few times a day at most
    property real checkedAt: 0
    readonly property bool checking: checker.running
    function check(now) {
        if (checker.running || !now && Date.now() - checkedAt < 6 * 3600000)
            return;
        checkedAt = Date.now();
        checker.running = true;
    }
    Process {
        id: checker
        command: [root.cli, "plugin", "check"]
        onExited: root.refresh()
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
        printErrors: false
        onFileChanged: reload()
        onLoaded: {
            try {
                root.settings = JSON.parse(text() || "{}");
            } catch (e) {
                console.warn("plugin-settings.json:", e);
            }
        }
    }
    function value(id, key) {
        const mine = settings[id]?.[key];
        if (mine !== undefined)
            return mine;
        return (info(id)?.settings ?? []).find(s => s.key === key)?.default;
    }
    function setValue(id, key, v) {
        settings = Object.assign({}, settings, {
                                     [id]: Object.assign({}, settings[id] ?? {}, {
                                                             [key]: v
                                                         })
                                 });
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
            openSettings: () => Bus.openSettings("plugin-" + p.id)
        };
    }
    property var items: ({})         // id -> the running plugin
    property var stamps: ({})        // id -> which copy of it that is
    readonly property var wanted: list.filter(p => !p.builtin && p.enabled && p.main && p.dir)
    readonly property string runningKey: wanted.map(p => p.id + "@" + p.stamp).join(",")
    onRunningKeyChanged: sync()
    function sync() {
        const next = {}, now = {};
        for (const p of wanted) {
            now[p.id] = p.stamp;
            if (items[p.id] && stamps[p.id] === p.stamp)
                next[p.id] = items[p.id];
        }
        for (const id in items)
            if (!next[id])
                items[id].destroy();
        for (const p of wanted) {
            if (next[p.id])
                continue;
            // the stamp makes it a new address, or Qt would hand back the version it already knows
            const comp = Qt.createComponent("file://" + p.dir + "/" + p.main + "?" + p.stamp);
            const obj = comp.status === Component.Ready ? comp.createObject(root, {
                                                                                api: api(p)
                                                                            }) : null;
            if (obj)
                next[p.id] = obj;
            else
                note(p.id, "It can't start: " + (comp.errorString().trim() || "no object"), true);
        }
        stamps = now;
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

    // What a plugin is doing, in one line
    function state(p) {
        const doing = {
            install: "Installing…",
            update: "Updating…",
            uninstall: "Removing…",
            switch: "Switching…"
        }[busy[p.id]];
        if (doing)
            return doing;
        if (p.broken)
            return "Broken: " + p.broken;
        if (!p.installed)
            return "Not installed";
        if (p.enabled && (p.missing ?? []).length > 0)
            return "Needs " + p.missing.join(", ");
        return p.enabled ? "On" : "Off";
    }
    function trouble(p) {
        return !busy[p.id] && (!!p.broken || p.enabled && (p.missing ?? []).length > 0);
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
                                                          installed: p.installed,
                                                          running: !!root.items[p.id]
                                                      })));
        }
    }
}
