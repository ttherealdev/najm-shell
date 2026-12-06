pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

Singleton {
    id: root

    readonly property string cli: Quickshell.shellDir + "/cli/target/release/najm"
    readonly property var shot: Config.shot
    readonly property var rec: Config.record

    signal openRequested(string mode, bool video)
    signal cancelRequested
    property bool overlayOpen: false
    property int countdown: 0
    property var pending: null

    function open(mode, video) {
        if (overlayOpen || recording)
            return;
        root.openRequested(mode || shot.mode, !!video);
    }

    function shotFlags() {
        const f = [];
        if (!shot.copy)
            f.push("--no-copy");
        if (!shot.save)
            f.push("--no-save");
        if (shot.edit)
            f.push("--edit");
        if (shot.dir)
            f.push("--dir", shot.dir);
        f.push("--format", shot.format, "--quality", String(shot.quality));
        return f;
    }

    function now() {
        later(shot.delay, () => run([cli, "shot", "full", Hypr.focusedOutput].concat(shot.cursor ? ["--cursor"] : []).concat(shotFlags())));
    }

    function freeze(output, done) {
        freezer.done = done;
        freezer.command = [cli, "shot", "freeze", output].concat(shot.cursor ? ["--cursor"] : []);
        freezer.running = true;
    }
    function crop(x, y, w, h, scale) {
        run([cli, "shot", "crop", x, y, w, h, scale].map(String).concat(shotFlags()));
    }
    signal shotTaken(string path)
    Process {
        id: freezer
        property var done
        stdout: StdioCollector {
            onStreamFinished: {
                const p = text.trim();
                freezer.done?.(p);
            }
        }
    }
    Process {
        id: worker
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const j = JSON.parse(text);
                    if (j.path)
                        root.shotTaken(j.path);
                } catch (e) {}
            }
        }
    }
    function run(cmd) {
        worker.command = cmd;
        worker.running = true;
    }

    function later(secs, fn) {
        if (secs <= 0) {
            fn();
            return;
        }
        pending = fn;
        countdown = secs;
        tick.restart();
    }
    function cancelCountdown() {
        tick.stop();
        countdown = 0;
        pending = null;
    }
    Timer {
        id: tick
        interval: 1000
        repeat: true
        onTriggered: {
            root.countdown--;
            if (root.countdown > 0)
                return;
            stop();
            const fn = root.pending;
            root.pending = null;
            fn?.();
        }
    }

    readonly property bool recording: recorder.running && started
    property bool started: false
    property bool paused: false
    property string file: ""
    property string last: ""
    property int elapsed: 0
    readonly property string clock: Math.floor(elapsed / 60) + ":" + String(elapsed % 60).padStart(2, "0")

    function audioArgs() {
        const a = [];
        if (rec.desktop)
            a.push("default_output");
        if (rec.mic)
            a.push("default_input");
        return a.length ? ["-a", a.join("|")] : [];
    }
    function baseArgs() {
        return ["-v", "no", "-c", rec.container, "-k", rec.codec, "-ac", rec.container === "mp4" ? "aac" : "opus", "-f", String(rec.fps),
                "-q", rec.quality, "-cursor", rec.cursor ? "yes" : "no"].concat(audioArgs());
    }

    function record(target) {
        if (recorder.running)
            return;
        later(rec.countdown, () => {
            namer.target = target;
            namer.command = [cli, "rec", "path", "--container", rec.container].concat(rec.dir ? ["--dir", rec.dir] : []);
            namer.running = true;
        });
    }
    Process {
        id: namer
        property string target
        stdout: StdioCollector {
            onStreamFinished: {
                const path = text.trim();
                if (!path)
                    return;
                const t = namer.target;
                const where = t.includes("x") && t.includes("+") ? ["-w", "region", "-region", t] : ["-w", t];
                root.file = path;
                root.elapsed = 0;
                root.paused = false;
                root.started = true;
                recorder.command = ["gpu-screen-recorder"].concat(where, root.baseArgs(), ["-o", path]);
                recorder.running = true;
            }
        }
    }
    function stop() {
        if (recorder.running)
            recorder.signal(2);
    }
    function pause() {
        if (recording) {
            recorder.signal(12);
            paused = !paused;
        }
    }
    function toggle() {
        recorder.running ? stop() : open("", true);
    }
    Process {
        id: recorder
        stderr: StdioCollector {
            id: recErr
        }
        onExited: code => {
            const f = root.file;

            if (root.elapsed < 1 && code !== 0) {
                const err = recErr.text;
                const why = /cap_sys_admin|kms server died/.test(err)
                      ? "gsr-kms-server needs its capability: programs.gpu-screen-recorder.enable = true; in NixOS" : (err.trim().split(
                                                                                                                           "\n").pop()
                                                                                                                       || "gpu-screen-recorder stopped");
                Quickshell.execDetached(["notify-send", "-a", "najm", "-u", "critical", "Recording failed", why]);
                root.started = false;
                root.paused = false;
                root.file = "";
                return;
            }
            root.started = false;
            root.paused = false;
            if (f) {
                finisher.command = [root.cli, "rec", "done", f].concat(root.rec.copy ? ["--copy"] : []);
                finisher.running = true;
            }
        }
    }
    Process {
        id: finisher
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const j = JSON.parse(text);
                    if (j.ok)
                        root.last = j.path;
                } catch (e) {}
            }
        }
    }
    Timer {
        interval: 1000
        repeat: true
        running: root.recording && !root.paused
        onTriggered: root.elapsed++
    }

    readonly property bool replayOn: replayer.running
    function saveReplay() {
        if (replayer.running)
            replayer.signal(10);
    }
    Process {
        id: replayer
        running: root.rec.replay && Hypr.focusedOutput !== "" && !GameMode.enabled
        command: ["sh", "-c", 'd="$1"; shift; mkdir -p "$d"; exec gpu-screen-recorder "$@" -o "$d"', "sh", (root.rec.dir || Quickshell.env(
                                                                                                                "HOME") + "/Videos/Recordings")
            + "/Replays", "-w", Hypr.focusedOutput, "-r", String(Math.max(5, root.rec.replaySecs))].concat(root.baseArgs())

        stdout: SplitParser {
            onRead: line => {
                const p = line.trim();
                if (/\.(mp4|mkv|webm)$/.test(p)) {
                    root.last = p;
                    Quickshell.execDetached([root.cli, "rec", "done", p]);
                }
            }
        }
    }

    IpcHandler {
        target: "screenshot"
        function open(): void {
            root.open("", false);
        }
        function region(): void {
            root.open("region", false);
        }
        function window(): void {
            root.open("window", false);
        }
        function screen(): void {
            root.open("screen", false);
        }
        function now(): void {
            root.now();
        }
        function close(): void {
            root.cancelRequested();
            root.cancelCountdown();
        }
    }
    IpcHandler {
        target: "record"
        function open(): void {
            root.open("", true);
        }
        function screen(): void {
            root.record(Hypr.focusedOutput);
        }
        function stop(): void {
            root.stop();
        }
        function toggle(): void {
            root.toggle();
        }
        function pause(): void {
            root.pause();
        }
        function replay(): void {
            root.saveReplay();
        }
        function status(): string {
            return root.recording ? (root.paused ? "paused " : "recording ") + root.clock : root.countdown > 0 ? "countdown "
                                                                                                                 + root.countdown : "idle";
        }
    }
}
