pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

Singleton {
    id: root

    readonly property string path: Config.wallpaper.path

    property string preview: ""
    readonly property string shown: preview || path
    readonly property bool isVideo: /\.(mp4|webm|mkv|mov|avi|m4v)$/i.test(path)
    readonly property bool onBattery: Power.onBattery
    readonly property bool paused: !Config.wallpaper.animated || GameMode.enabled || (Config.wallpaper.pauseOnBattery && onBattery)

    readonly property string cli: Quickshell.shellDir + "/cli/target/release/najm"
    readonly property string home: Quickshell.env("HOME")
    function expand(p) {
        return p.startsWith("~/") ? home + p.slice(1) : p;
    }

    signal changed(string path)
    signal flourish
    property point origin: Qt.point(0.5, 0.5)

    function set(p, at) {
        if (!p)
            return;
        if (at)
            origin = at;
        const already = (preview || path) === p;
        Config.wallpaper.path = p;
        preview = "";
        root.changed(p);
        if (already)
            flourish();
    }

    function random() {
        const pool = list.filter(w => w.path !== path);
        if (pool.length)
            set(pool[Math.floor(Math.random() * pool.length)].path);
        else
            refresh();
    }
    function name(p) {
        return (p.split("/").pop() ?? "").replace(/\.[^.]+$/, "");
    }

    property int wanted: 0
    property var list: []
    readonly property bool listing: lister.running
    onWantedChanged: if (wanted > 0 && list.length === 0)
                         refresh()
    function refresh() {
        if (!lister.running)
            lister.running = true;
    }
    Process {
        id: lister
        command: [root.cli, "wall", "list"].concat((Config.wallpaper.folders ?? []).map(f => root.expand(f)))
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    root.list = JSON.parse(text);
                    if (root.pendingRotate) {
                        root.pendingRotate = false;
                        Qt.callLater(root.next);
                    }
                } catch (e) {
                    console.warn("wallpaper list:", e);
                }
            }
        }
        stderr: StdioCollector {
            onStreamFinished: if (text.trim() !== "")
                                  console.warn(text.trim())
        }
    }

    function isVideoPath(p) {
        return /\.(mp4|webm|mkv|mov|avi|m4v|gif)$/i.test(p ?? "");
    }

    property string paletteOf: ""
    property var palette: []
    function wantPalette(path, thumb) {
        palette = [];
        paletteOf = path;
        paletteSrc = thumb || path;
        paletteSoon.restart();
    }
    property string paletteSrc: ""
    Timer {
        id: paletteSoon
        interval: 160
        onTriggered: root.runPalette()
    }
    function runPalette() {
        if (!paletteOf)
            return;
        if (paletteProc.running) {
            paletteProc.again = true;
            return;
        }
        const c = Config.colors;
        const tag = [paletteOf, effMode, c.variant, c.strategy, tuneArgs].join("|");
        const file = home + "/.cache/najm/scheme/pal-" + Qt.md5(tag) + ".json";
        paletteProc.file = file;
        paletteProc.for_ = paletteOf;
        paletteProc.command = ["sh", "-c",
                               '[ -s "$1" ] || "$2" scheme "$3" --mode "$4" --variant "$5" --strategy "$6" --hue "$7" --chroma "$8" --tint "$9" --candidates 6 --out "$1"; cat "$1"',
                               "sh", file, cli, paletteSrc, effMode, c.variant, c.strategy || "auto", String(c.hue), String(c.chroma), String(c.tint)];
        paletteProc.running = true;
    }
    Process {
        id: paletteProc
        property string file
        property string for_
        property bool again: false
        stdout: StdioCollector {
            onStreamFinished: {
                if (paletteProc.for_ !== root.paletteOf)
                    return;
                try {
                    const d = JSON.parse(text), r = d.colors;
                    const out = [];
                    for (const c of [r.primary, r.secondary, r.tertiary, r.primaryContainer, ...d.candidates.map(x => x.color),
                                     r.surfaceContainerHigh])
                        if (c && !out.includes(c))
                            out.push(c);
                    root.palette = out.slice(0, 6);
                } catch (e) {}
            }
        }
        onExited: if (again) {
                      again = false;
                      Qt.callLater(root.runPalette);
                  }
    }

    property var presets: []
    Process {
        running: true
        command: [root.cli, "scheme", "--list-presets"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    root.presets = JSON.parse(text);
                } catch (e) {}
            }
        }
    }
    function usePreset(key, accent) {
        Config.colors.preset = key ?? "";
        Config.colors.accent = accent ?? "";
    }
    readonly property string schemeFile: home + "/.local/state/najm/scheme.json"

    readonly property var tuneKeys: ["hue", "chroma", "tint", "depth"]
    readonly property string tuneArgs: {
        const c = Config.colors;
        return [c.hue, c.chroma, c.tint, c.depth].map(v => Number(v).toFixed(2)).join(",");
    }
    readonly property string request: {
        const c = Config.colors;
        if (c.preset)
            return ["preset", c.preset, c.accent, tuneArgs].join("|");
        return [c.fromWallpaper ? path : "", effMode, c.variant, c.contrast, c.pick, c.source, c.strategy, tuneArgs].join("|");
    }

    property bool night: false
    function checkNight() {
        const at = s => {
            const m = /^(\d{1,2}):(\d{2})$/.exec(String(s ?? "").trim());
            return m ? Number(m[1]) * 60 + Number(m[2]) : 0;
        };
        const d = new Date(), now = d.getHours() * 60 + d.getMinutes();
        const from = at(Config.colors.nightFrom), to = at(Config.colors.nightTo);
        night = from === to ? false : from < to ? (now >= from && now < to) : (now >= from || now < to);
    }
    Timer {
        running: Config.colors.mode === "time"
        interval: 30000
        repeat: true
        triggeredOnStart: true
        onTriggered: root.checkNight()
    }
    readonly property string effMode: Config.colors.mode === "time" ? (night ? "dark" : "light") : Config.colors.mode
    onRequestChanged: soon.restart()
    Component.onCompleted: soon.restart()
    Timer {
        id: soon
        interval: 150
        onTriggered: root.regenerate()
    }

    function regenerate() {
        if (Colors.tag === request)
            return;
        if (engine.running) {
            engine.again = true;
            return;
        }
        const c = Config.colors;
        const cmd = [cli, "scheme"];
        if (c.preset) {
            cmd.push("--preset", c.preset, "--tag", request, "--out", schemeFile, "--chroma", String(c.chroma), "--tint", String(c.tint),
                     "--depth", String(c.depth));
            if (c.accent)
                cmd.push("--accent", c.accent);
            engine.command = cmd;
            engine.running = true;
            return;
        }
        cmd.push("--strategy", c.strategy || "auto");
        if (c.fromWallpaper && path)
            cmd.push(path);
        cmd.push("--mode", effMode, "--variant", c.variant, "--contrast", String(c.contrast), "--tag", request, "--out", schemeFile, "--hue",
                 String(c.hue), "--chroma", String(c.chroma), "--tint", String(c.tint), "--depth", String(c.depth));
        if (c.source)
            cmd.push("--source", c.source);
        else if (c.pick > 0)
            cmd.push("--pick", String(c.pick));
        else if (!(c.fromWallpaper && path))
            cmd.push("--source", "#6750a4");
        engine.command = cmd;
        engine.running = true;
    }
    Process {
        id: engine
        property bool again: false
        stderr: StdioCollector {
            onStreamFinished: if (text.trim() !== "")
                                  console.warn("colour engine:", text.trim())
        }
        onExited: if (again) {
                      again = false;
                      Qt.callLater(root.regenerate);
                  } else
                      root.themeApps()
    }

    function themeApps() {
        if (!Config.colors.apps)
            return;
        const off = (Config.colors.appsOff ?? []).join(",");
        Quickshell.execDetached(off ? [cli, "theme", "apply", "--skip", off] : [cli, "theme", "apply"]);
    }
    Connections {
        target: Config.colors
        function onAppsChanged() {
            root.themeApps();
        }
    }

    readonly property var colourKeys: ["fromWallpaper", "mode", "variant", "contrast", "pick", "source", "strategy", "preset", "accent", "hue",
        "chroma", "tint", "depth"]
    readonly property string memoryFile: home + "/.local/state/najm/walls.json"
    property var memory: ({})
    property bool recalling: false
    readonly property bool ownColours: !!memory[path]

    function snapshot() {
        const o = {};
        for (const k of colourKeys)
            o[k] = Config.colors[k];
        return o;
    }
    function fresh() {
        const d = Config.defaults.colors, o = {};
        for (const k of colourKeys)
            o[k] = d[k];
        return o;
    }
    function load(m) {
        recalling = true;
        for (const k of colourKeys)
            if (m[k] !== undefined)
                Config.colors[k] = m[k];
        recalling = false;
    }
    function recall() {
        if (!Config.colors.perWall || !path || !memoryReady)
            return;
        const own = memory[path];
        if (own)
            load(own);
        else
            load(Object.assign({}, memory["*"] ?? fresh(), {
                pick: 0
            }));
    }
    function remember() {
        if (recalling || !Config.colors.perWall || !path || !memoryReady)
            return;
        const m = Object.assign({}, memory);
        m[path] = snapshot();
        memory = m;
        saveMemory.restart();
    }
    function forgetThis() {
        const m = Object.assign({}, memory);
        delete m[path];
        memory = m;
        saveMemory.restart();
        recall();
    }
    function makeDefault() {
        const m = Object.assign({}, memory);
        m["*"] = snapshot();
        memory = m;
        saveMemory.restart();
    }
    function forgetAll() {
        memory = {
            "*": memory["*"] ?? fresh()
        };
        saveMemory.restart();
        recall();
    }
    readonly property int remembered: Object.keys(memory).filter(k => k !== "*").length

    property bool memoryReady: false
    property int memoryState: 0
    function initMemory() {
        if (memoryReady || memoryState === 0 || !Config.ready)
            return;
        if (memoryState === 2) {
            const m = {
                "*": fresh()
            };
            if (path)
                m[path] = snapshot();
            memory = m;
            saveMemory.restart();
        }
        memoryReady = true;
    }
    Connections {
        target: Config
        function onReadyChanged() {
            root.initMemory();
        }
    }
    FileView {
        id: memFile
        path: root.memoryFile
        blockLoading: true
        printErrors: false
        onLoaded: {
            try {
                root.memory = JSON.parse(text());
                root.memoryState = 1;
            } catch (e) {
                root.memoryState = 2;
            }
            root.initMemory();
        }
        onLoadFailed: {
            root.memoryState = 2;
            root.initMemory();
        }
    }
    Timer {
        id: saveMemory
        interval: 400
        onTriggered: memFile.setText(JSON.stringify(root.memory, null, 1))
    }
    onPathChanged: recall()
    Connections {
        target: Config.colors
        function onFromWallpaperChanged() {
            root.remember();
        }
        function onModeChanged() {
            root.remember();
        }
        function onVariantChanged() {
            root.remember();
        }
        function onContrastChanged() {
            root.remember();
        }
        function onPickChanged() {
            root.remember();
        }
        function onSourceChanged() {
            root.remember();
        }
        function onStrategyChanged() {
            root.remember();
        }
        function onPresetChanged() {
            root.remember();
        }
        function onAccentChanged() {
            root.remember();
        }
        function onHueChanged() {
            root.remember();
        }
        function onChromaChanged() {
            root.remember();
        }
        function onTintChanged() {
            root.remember();
        }
        function onDepthChanged() {
            root.remember();
        }
        function onPerWallChanged() {
            if (Config.colors.perWall)
                root.remember();
        }
    }

    function saveScheme(name) {
        const c = Config.colors, s = snapshot();
        s.name = name || (c.preset ? (presets.find(p => p.key === c.preset)?.name ?? c.preset) : "Scheme " + ((c.saved?.length ?? 0) + 1));
        if (!c.preset) {
            s.source = Colors.source;
            s.pick = 0;
        }
        s.mode = c.mode === "auto" ? (Colors.isDark ? "dark" : "light") : c.mode;
        s.swatch = [Colors.primary, Colors.secondaryContainer, Colors.tertiary, Colors.surfaceContainerHigh].map(x => String(x));
        Config.colors.saved = (c.saved ?? []).concat([s]);
    }
    function useScheme(i) {
        const s = Config.colors.saved?.[i];
        if (s)
            load(s);
        remember();
    }
    function dropScheme(i) {
        const l = (Config.colors.saved ?? []).slice();
        l.splice(i, 1);
        Config.colors.saved = l;
    }

    property bool pendingRotate: false
    function next() {
        if (list.length === 0) {
            pendingRotate = true;
            refresh();
            return;
        }
        if (Config.wallpaper.shuffle) {
            random();
            return;
        }
        const i = list.findIndex(w => w.path === path);
        set(list[(i + 1) % list.length].path);
    }
    Timer {
        running: Config.wallpaper.rotate > 0 && !GameMode.enabled
        interval: Math.max(1, Config.wallpaper.rotate) * 60000
        repeat: true
        onTriggered: root.next()
    }
}
