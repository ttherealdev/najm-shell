pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

Singleton {
    id: root

    readonly property string cli: Quickshell.shellDir + "/cli/target/release/najm"
    property int wanted: 0
    readonly property bool live: wanted > 0
    property int interval: 1000

    property var now: null
    readonly property int keep: 120
    property var cpuHist: []
    property var coreHist: []
    property var memHist: []
    property var swapHist: []
    property var gpuHist: []
    property var rxHist: []
    property var txHist: []
    property var readHist: []
    property var writeHist: []
    property var tempHist: []

    function push(arr, v) {
        const a = arr.concat([v ?? 0]);
        return a.length > keep ? a.slice(a.length - keep) : a;
    }
    property real cpuTempMax: 0
    property real gpuTempMax: 0
    property real diskTempMax: 0
    function take(d) {
        now = d;
        cpuTempMax = Math.max(cpuTempMax, d.cpu.temp ?? 0);
        gpuTempMax = Math.max(gpuTempMax, d.gpu?.temp ?? 0);
        diskTempMax = Math.max(diskTempMax, d.diskTemp ?? 0);
        cpuHist = push(cpuHist, d.cpu.total);
        coreHist = d.cpu.cores.map((v, i) => push(coreHist[i] ?? [], v));
        memHist = push(memHist, d.mem.total ? 100 * d.mem.used / d.mem.total : 0);
        swapHist = push(swapHist, d.mem.swapTotal ? 100 * d.mem.swapUsed / d.mem.swapTotal : 0);
        gpuHist = push(gpuHist, d.gpu?.busy ?? 0);
        rxHist = push(rxHist, d.net.rx);
        txHist = push(txHist, d.net.tx);
        readHist = push(readHist, d.io.read);
        writeHist = push(writeHist, d.io.write);
        tempHist = push(tempHist, d.cpu.temp ?? 0);
    }

    Process {
        running: root.live
        command: [root.cli, "sys", "stream", "--interval", String(root.interval), "--procs", "400"]
        stdout: SplitParser {
            onRead: line => {
                try {
                    root.take(JSON.parse(line));
                } catch (e) {}
            }
        }
    }

    function kill(pid, force) {
        Quickshell.execDetached([cli, "sys", "kill", String(pid)].concat(force ? ["--force"] : []));
    }
    function signal(pid, sig) {
        Quickshell.execDetached([cli, "sys", "kill", String(pid), "--signal", sig]);
    }

    function bytes(b, digits) {
        b = b ?? 0;
        const u = ["B", "KB", "MB", "GB", "TB"];
        let i = 0;
        while (b >= 1024 && i < u.length - 1) {
            b /= 1024;
            i++;
        }
        return b.toFixed(i === 0 ? 0 : (digits ?? (b < 10 ? 1 : 0))) + " " + u[i];
    }
    function rate(b) {
        return bytes(b) + "/s";
    }
    function duration(s) {
        s = Math.floor(s ?? 0);
        const d = Math.floor(s / 86400), h = Math.floor(s % 86400 / 3600), m = Math.floor(s % 3600 / 60);
        return d ? d + "d " + h + "h" : h ? h + "h " + m + "m" : m + "m";
    }

    signal toggleRequested
    property bool open: false
    IpcHandler {
        target: "monitor"
        function toggle(): void {
            root.open = !root.open;
        }
        function open(): void {
            root.open = true;
        }
        function close(): void {
            root.open = false;
        }
    }
}
