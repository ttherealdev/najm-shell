pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

// A tablet (or any device with Moonlight) as a second screen.
// On: Hyprland gets a virtual screen called NAJM-TABLET, and Sunshine streams just that screen.
// Off: Sunshine stops and the screen goes away; its windows move back to the real one.
Singleton {
    id: root
    readonly property var cfg: Config.tablet
    readonly property string output: "NAJM-TABLET"

    // The virtual screen exists (also true after najm restarts)
    readonly property var screen: Display.monitors.find(m => m.name === output) ?? null
    readonly property bool on: screen !== null
    property bool busy: false
    property bool sunshine: false        // Sunshine's service is running
    property bool installed: true        // Sunshine is on this system
    property string error: ""

    // Where it sits: next to the main (first real) screen
    function position() {
        const main = Display.monitors.find(m => m.name !== output && !m.disabled) ?? {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            scale: 1,
            transform: 0
        };
        const mw = (main.transform % 2 ? main.height : main.width) / main.scale;
        const mh = (main.transform % 2 ? main.width : main.height) / main.scale;
        const tw = Math.round(cfg.width / cfg.scale), th = Math.round(cfg.height / cfg.scale);
        const p = cfg.side === "left" ? [main.x - tw, main.y] : cfg.side === "above" ? [main.x, main.y - th] : cfg.side === "below" ? [main.x,
                                                                                                                                            main.y
                                                                                                                                            + mh] :
                                                                                                                                    [main.x + mw,
                                                                                                                                     main.y];
        return Math.round(p[0]) + "x" + Math.round(p[1]);
    }
    function lua() {
        return `hl.monitor({ output = "${output}", mode = "${cfg.width}x${cfg.height}@${cfg.refresh}", position = "${position()}", scale = ${Number(
                    cfg.scale).toFixed(4)} })`;
    }

    // Sunshine reads which screen to stream at start, so: screen first, then (re)start Sunshine
    readonly property string conf: Quickshell.env("HOME") + "/.config/sunshine/sunshine.conf"
    function start() {
        if (busy)
            return;
        busy = true;
        error = "";
        run.command = ["sh", "-c", `
set -e
command -v sunshine >/dev/null || { echo "Sunshine isn't installed (NixOS: services.sunshine.enable)"; exit 3; }
mkdir -p "$(dirname "$1")"; touch "$1"
# najm's three lines; anything else you set in Sunshine stays
sed -i '/^\\s*\\(capture\\|output_name\\|sunshine_name\\)\\s*=/d' "$1"
printf 'capture = wlr\\noutput_name = %s\\nsunshine_name = %s\\n' "$2" "$(cat /proc/sys/kernel/hostname)" >> "$1"
hyprctl monitors all -j | grep -q '"name": "'"$2"'"' || hyprctl output create headless "$2" >/dev/null
hyprctl eval "$3" >/dev/null
systemctl --user restart sunshine
`, "sh", conf, output, lua()];
        run.stopping = false;
        run.running = true;
    }
    function stop() {
        if (busy)
            return;
        busy = true;
        error = "";
        run.command = ["sh", "-c", 'systemctl --user stop sunshine; hyprctl output remove "$1" >/dev/null 2>&1; true', "sh", output];
        run.stopping = true;
        run.running = true;
    }
    function toggle() {
        on ? stop() : start();
    }
    // Settings changed while on: apply to the live screen
    function apply() {
        if (on)
            Hypr.configure(lua(), "");
    }
    readonly property string want: [cfg.width, cfg.height, cfg.refresh, cfg.scale, cfg.side].join("|")
    onWantChanged: applySoon.restart()
    Timer {
        id: applySoon
        interval: 250
        onTriggered: root.apply()
    }

    Process {
        id: run
        property bool stopping: false
        stdout: StdioCollector {
            id: runOut
        }
        stderr: StdioCollector {
            id: runErr
        }
        onExited: code => {
            root.busy = false;
            if (code !== 0) {
                root.installed = code !== 3;
                root.error = (runOut.text + "\n" + runErr.text).trim().split("\n").filter(l => l).pop() ?? "Didn't work";
            }
            Display.refresh();
            root.check();
        }
    }

    // Is Sunshine up?
    function check() {
        if (!checker.running)
            checker.running = true;
    }
    Process {
        id: checker
        command: ["sh", "-c", "command -v sunshine >/dev/null || { echo missing; exit; }; systemctl --user is-active sunshine"]
        stdout: StdioCollector {
            onStreamFinished: {
                const t = text.trim();
                root.installed = t !== "missing";
                root.sunshine = t === "active";
            }
        }
    }
    Timer {
        interval: 5000
        running: root.on || root.wanted > 0
        repeat: true
        triggeredOnStart: true
        onTriggered: root.check()
    }
    property int wanted: 0
    readonly property bool allowed: Plugins.on("tablet")
    onAllowedChanged: if (!allowed && on)
                          stop()

    // This computer's addresses, to type into Moonlight if it doesn't find it by itself
    property var addresses: []
    function readAddresses() {
        if (!addr.running)
            addr.running = true;
    }
    Process {
        id: addr
        command: ["sh", "-c", "ip -4 -o addr show scope global | awk '{print $2\" \"$4}'"]
        stdout: StdioCollector {
            onStreamFinished: root.addresses = text.trim().split("\n").filter(l => l).map(l => {
                                                                                              const [dev, cidr] = l.split(" ");
                                                                                              return {
                                                                                                  dev,
                                                                                                  ip: cidr.split("/")[0],
                                                                                                  usb: /^(usb|enp\d+s\d+u|rndis|enx)/.test(dev)
                                                                                              };
                                                                                          })
        }
    }
    onWantedChanged: if (wanted > 0)
                         readAddresses()

    IpcHandler {
        target: "tablet"
        function toggle(): void {
            root.toggle();
        }
        function on(): void {
            if (!root.on)
                root.start();
        }
        function off(): void {
            if (root.on)
                root.stop();
        }
        function status(): string {
            return (root.on ? "on" : "off") + (root.sunshine ? " · streaming ready" : "") + (root.error ? " · " + root.error : "");
        }
    }
}
