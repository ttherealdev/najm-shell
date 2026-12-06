pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io

Singleton {
    id: root
    property int wanted: 0
    readonly property int bars: 48
    readonly property var rest: Array(bars).fill(0)
    property var values: rest
    readonly property bool on: wanted > 0 && Media.playing
    onOnChanged: if (!on)
                     fall.restart()

    readonly property string conf: Quickshell.env("HOME") + "/.cache/najm/cava.conf"
    Process {
        running: true
        command: ["mkdir", "-p", Quickshell.env("HOME") + "/.cache/najm"]
    }
    FileView {
        path: root.conf
        blockWrites: false
        Component.onCompleted: setText(["[general]", "bars = " + root.bars, "framerate = 60", "autosens = 1", "sleep_timer = 2", "[output]", "method = raw",
                                        "raw_target = /dev/stdout", "data_format = ascii", "ascii_max_range = 1000", "bar_delimiter = 59",
                                        "frame_delimiter = 10", "channels = mono", "[smoothing]", "noise_reduction = 70", ""].join("\n"))
    }
    Process {
        id: proc
        running: root.on
        command: ["sh", "-c", 'if command -v cava >/dev/null; then exec cava -p "$1"; else exec nix run nixpkgs#cava -- -p "$1"; fi', "sh",
            root.conf]
        stdout: SplitParser {
            onRead: line => {
                const parts = line.split(";");
                if (parts.length < root.bars)
                    return;
                const out = new Array(root.bars);
                for (let i = 0; i < root.bars; i++)
                    out[i] = (parseInt(parts[i]) || 0) / 1000;
                root.values = out;
            }
        }
    }

    Timer {
        id: fall
        interval: 16
        repeat: true
        onTriggered: {
            if (root.on) {
                stop();
                return;
            }
            let any = false;
            root.values = root.values.map(v => {
                const n = v * 0.86;
                if (n > 0.005)
                    any = true;
                return n > 0.005 ? n : 0;
            });
            if (!any)
                stop();
        }
    }
}
