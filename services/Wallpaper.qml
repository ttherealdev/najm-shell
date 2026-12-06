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

    function set(p) {
        if (!p)
            return;
        Config.wallpaper.path = p;
        preview = "";
        root.changed(p);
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
        const tag = [paletteOf, c.mode, c.variant, c.strategy].join("|");
        const file = home + "/.cache/najm/scheme/pal-" + Qt.md5(tag) + ".json";
        paletteProc.file = file;
        paletteProc.for_ = paletteOf;
        paletteProc.command = ["sh", "-c",
                               '[ -s "$1" ] || "$2" scheme "$3" --mode "$4" --variant "$5" --strategy "$6" --candidates 6 --out "$1"; cat "$1"',
                               "sh", file, cli, paletteSrc, c.mode, c.variant, c.strategy || "auto"];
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

    readonly property string request: {
        const c = Config.colors;
        if (c.preset)
            return ["preset", c.preset, c.accent].join("|");
        return [c.fromWallpaper ? path : "", c.mode, c.variant, c.contrast, c.pick, c.source, c.strategy].join("|");
    }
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
            cmd.push("--preset", c.preset, "--tag", request, "--out", schemeFile);
            if (c.accent)
                cmd.push("--accent", c.accent);
            engine.command = cmd;
            engine.running = true;
            return;
        }
        cmd.push("--strategy", c.strategy || "auto");
        if (c.fromWallpaper && path)
            cmd.push(path);
        cmd.push("--mode", c.mode, "--variant", c.variant, "--contrast", String(c.contrast), "--tag", request, "--out", schemeFile);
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
        if (Config.colors.apps)
            Quickshell.execDetached([cli, "theme", "apply"]);
    }
    Connections {
        target: Config.colors
        function onAppsChanged() {
            root.themeApps();
        }
    }
}
