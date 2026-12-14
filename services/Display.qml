pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Hyprland
import "../theme"

// Screens: brightness and modes.
// Brightness goes to the best thing each screen has: a laptop backlight (brightnessctl), a monitor's own
// brightness over DDC/CI (ddcutil), or else software dimming through hyprsunset (Night.gamma).
Singleton {
    id: root
    readonly property var cfg: Config.display

    // ── Monitors, from hyprctl ────────────────────────────────────────────
    property var monitors: []
    readonly property string focused: Hyprland.focusedMonitor?.name ?? (monitors[0]?.name ?? "")
    function refresh() {
        if (!lister.running)
            lister.running = true;
    }
    Process {
        id: lister
        command: ["hyprctl", "monitors", "all", "-j"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    root.monitors = JSON.parse(text).map(m => Object.assign(m, {
                                                                                 modes: root.modesOf(m)
                                                                             }));
                } catch (e) {}
            }
        }
    }
    function modesOf(m) {
        // "1920x1080@60.00Hz" -> { w, h, hz }, without duplicates, biggest first
        const seen = {}, out = [];
        for (const s of m.availableModes ?? []) {
            const r = /^(\d+)x(\d+)@([\d.]+)Hz$/.exec(s);
            if (!r)
                continue;
            const k = r[1] + "x" + r[2] + "@" + r[3];
            if (seen[k])
                continue;
            seen[k] = true;
            out.push({
                         w: +r[1],
                         h: +r[2],
                         hz: +r[3]
                     });
        }
        return out.sort((a, b) => b.w * b.h - a.w * a.h || b.hz - a.hz);
    }
    Connections {
        target: Hyprland
        function onRawEvent(e) {
            if (["monitoradded", "monitoraddedv2", "monitorremoved", "monitorremovedv2", "configreloaded"].includes(e.name)) {
                refreshSoon.restart();
                if (e.name.startsWith("monitoradded"))
                    probeSoon.restart();
            }
        }
    }
    Timer {
        id: refreshSoon
        interval: 300
        onTriggered: root.refresh()
    }
    Component.onCompleted: {
        refresh();
        probe();
    }

    // ── What can change brightness, per output ─────────────────────────────
    property var backlight: ""          // brightnessctl device of the built-in panel, if any
    property real backlightMax: 1
    property var ddc: ({})              // output -> i2c bus number
    property bool hasDdcutil: false
    property bool probing: false
    function probe() {
        if (prober.running)
            return;
        probing = true;
        prober.running = true;
    }
    Timer {
        id: probeSoon
        interval: 1500
        onTriggered: root.probe()
    }
    Process {
        id: prober
        // section 1: backlight from brightnessctl; section 2: ddcutil's detect, if it's installed
        command: ["sh", "-c", "brightnessctl -l -m -c backlight 2>/dev/null; printf '\\036'; command -v ddcutil >/dev/null && { echo HAVE; ddcutil detect --brief 2>/dev/null; }"]
        stdout: StdioCollector {
            onStreamFinished: {
                const [bl, dd] = text.split("\x1e");
                const line = (bl ?? "").trim().split("\n").find(l => l.includes(",backlight,"));
                if (line) {
                    const f = line.split(",");
                    root.backlight = f[0];
                    root.backlightMax = Math.max(1, +f[4] || 1);
                    root.levels = Object.assign({}, root.levels, {
                                                    [root.internal]: (+f[2] || 0) / root.backlightMax
                                                });
                } else
                    root.backlight = "";
                root.hasDdcutil = (dd ?? "").startsWith("HAVE");
                const map = {};
                let bus = -1;
                for (const l of (dd ?? "").split("\n")) {
                    const b = /I2C bus:\s*\/dev\/i2c-(\d+)/.exec(l);
                    if (b)
                        bus = +b[1];
                    const c = /DRM[_ ]connector:\s*card\d+-(\S+)/.exec(l);
                    if (c && bus >= 0)
                        map[c[1]] = bus;
                    if (/^Display \d+|^Invalid display/.test(l))
                        bus = -1;
                }
                root.ddc = map;
                root.probing = false;
                for (const o in map)
                    root.readDdc(o);
            }
        }
    }
    // The built-in panel is the eDP/LVDS/DSI output
    readonly property string internal: monitors.find(m => /^(eDP|LVDS|DSI)/.test(m.name))?.name ?? ""

    function methodOf(output) {
        const want = cfg.brightnessMode;
        const canBl = backlight !== "" && output === internal;
        const canDdc = ddc[output] !== undefined;
        if (want === "gamma")
            return "gamma";
        if (want === "backlight")
            return canBl ? "backlight" : "gamma";
        if (want === "ddc")
            return canDdc ? "ddc" : "gamma";
        return canBl ? "backlight" : canDdc ? "ddc" : "gamma";
    }
    function methodName(m) {
        return m === "backlight" ? "Backlight" : m === "ddc" ? "Monitor (DDC/CI)" : "Software dimming";
    }

    // ── Brightness levels, 0..1 ──────────────────────────────────────────
    property var levels: ({})
    function level(output) {
        const v = levels[output];
        if (v !== undefined)
            return v;
        const saved = cfg.brightness?.[output];
        return saved !== undefined ? saved : 1;
    }
    signal changed(string output, real value)

    function setLevel(output, v, quiet) {
        if (!output)
            return;
        const m = methodOf(output);
        v = Math.max(m === "gamma" ? 0.2 : 0.01, Math.min(1, v));
        levels = Object.assign({}, levels, {
                                   [output]: v
                               });
        const b = Object.assign({}, cfg.brightness ?? {});
        b[output] = Math.round(v * 100) / 100;
        cfg.brightness = b;
        if (m === "backlight")
            Quickshell.execDetached(["brightnessctl", "-d", backlight, "-q", "s", Math.round(v * 100) + "%"]);
        else if (m === "ddc")
            writeDdc(output, v);
        applyGamma();
        if (!quiet)
            changed(output, v);
    }
    function step(d, output) {
        const o = output || focused;
        setLevel(o, Math.round((level(o) + d) * 100) / 100);
    }

    // Software dimming is one matrix for all screens: use the focused screen's level
    function applyGamma() {
        const gm = monitors.filter(m => methodOf(m.name) === "gamma");
        if (gm.length === 0) {
            Night.gamma = 1;
            return;
        }
        const f = gm.find(m => m.name === focused) ?? gm[0];
        Night.gamma = level(f.name);
    }
    onMonitorsChanged: applyGamma()
    onDdcChanged: applyGamma()

    // ddcutil is slow (≈100 ms+), so at most one write runs and the newest value wins
    property var ddcWant: ({})
    function writeDdc(output, v) {
        ddcWant = Object.assign({}, ddcWant, {
                                    [output]: Math.round(v * 100)
                                });
        if (!ddcWriter.running)
            ddcNext();
    }
    function ddcNext() {
        const o = Object.keys(ddcWant)[0];
        if (o === undefined)
            return;
        const val = ddcWant[o];
        const w = Object.assign({}, ddcWant);
        delete w[o];
        ddcWant = w;
        ddcWriter.command = ["ddcutil", "--bus", String(ddc[o]), "--noverify", "--sleep-multiplier", "0.4", "setvcp", "10", String(val)];
        ddcWriter.running = true;
    }
    Process {
        id: ddcWriter
        onExited: root.ddcNext()
    }
    function readDdc(output) {
        const p = Qt.createQmlObject('import Quickshell.Io; Process { stdout: StdioCollector {} }', root);
        p.command = ["ddcutil", "--bus", String(ddc[output]), "--terse", "getvcp", "10"];
        p.exited.connect(() => {
                             // "VCP 10 C 50 100"
                             const r = /VCP 10 C (\d+) (\d+)/.exec(p.stdout.text);
                             if (r)
                                 root.levels = Object.assign({}, root.levels, {
                                                                 [output]: (+r[1]) / Math.max(1, +r[2])
                                                             });
                             p.destroy();
                         });
        p.running = true;
    }

    // ── Modes: resolution, refresh, scale, rotation, VRR, position ─────────
    // Saved in ~/.config/najm/monitors.json, which hypr/najm/conf/monitors.lua reads at start.
    property var saved: ({})
    FileView {
        id: savedFile
        path: Quickshell.env("HOME") + "/.config/najm/monitors.json"
        watchChanges: true
        onFileChanged: reload()
        onLoaded: {
            try {
                root.saved = JSON.parse(text() || "{}");
            } catch (e) {
                root.saved = {};
            }
        }
        onLoadFailed: root.saved = {}
    }

    function current(m) {
        return {
            mode: m.width + "x" + m.height + "@" + Number(m.refreshRate).toFixed(2),
            position: m.x + "x" + m.y,
            scale: m.scale,
            transform: m.transform,
            vrr: m.vrr ? 1 : 0
        };
    }
    function lua(output, s) {
        const parts = [`output = "${output}"`, `mode = "${s.mode}"`, `position = "${s.position}"`, `scale = ${Number(s.scale).toFixed(
                                                                                                                       4)}`,
                       `transform = ${s.transform | 0}`];
        if (s.vrr !== undefined)
            parts.push(`vrr = ${s.vrr | 0}`);
        return `hl.monitor({ ${parts.join(", ")} })`;
    }

    // A change waits for a yes; without one it goes back after `pendingFor` seconds
    property var pending: null       // { output, old, now }
    property int countdown: 0
    readonly property int pendingFor: 15
    function configure(output, change) {
        const m = monitors.find(x => x.name === output);
        if (!m)
            return;
        const old = pending && pending.output === output ? pending.old : current(m);
        const now = Object.assign({}, current(m), saved[output] ?? {}, change);
        Hypr.configure(lua(output, now), "");
        pending = {
            output,
            old,
            now
        };
        countdown = pendingFor;
        revertTimer.restart();
        refreshSoon.restart();
    }
    function keep() {
        if (!pending)
            return;
        const s = Object.assign({}, saved);
        s[pending.output] = pending.now;
        saved = s;
        savedFile.setText(JSON.stringify(s, null, 2));
        pending = null;
        revertTimer.stop();
    }
    function revert() {
        if (!pending)
            return;
        Hypr.configure(lua(pending.output, pending.old), "");
        pending = null;
        revertTimer.stop();
        refreshSoon.restart();
    }
    Timer {
        id: revertTimer
        interval: 1000
        repeat: true
        onTriggered: {
            root.countdown--;
            if (root.countdown <= 0)
                root.revert();
        }
    }

    IpcHandler {
        target: "brightness"
        function up(): void {
            root.step(root.cfg.step / 100);
        }
        function down(): void {
            root.step(-root.cfg.step / 100);
        }
        function set(percent: int): void {
            root.setLevel(root.focused, percent / 100);
        }
        function get(): string {
            return Math.round(root.level(root.focused) * 100) + " " + root.methodOf(root.focused);
        }
    }
}
