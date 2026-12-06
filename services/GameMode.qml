pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

Singleton {
    id: root
    property bool enabled: false
    readonly property string flag: Quickshell.env("HOME") + "/.local/state/najm/game-mode"
    readonly property string icon: enabled ? "sports_esports" : "videogame_asset"

    readonly property string hyprLua:
        "hl.config({ animations = { enabled = false }, general = { gaps_in = 0, gaps_out = 0, border_size = 1 },"
        + " decoration = { rounding = 0, blur = { enabled = false }, shadow = { enabled = false } } })"
    readonly property string hyprLegacy: "keyword animations:enabled 0 ; keyword general:gaps_in 0 ; keyword general:gaps_out 0 ; "
                                         + "keyword general:border_size 1 ; keyword decoration:rounding 0 ; keyword decoration:blur:enabled 0 ; keyword decoration:shadow:enabled 0"

    function toggle() {
        setEnabled(!enabled);
    }
    function setEnabled(on) {
        if (on === enabled)
            return;
        enabled = on;
        if (on) {
            Hypr.configure(hyprLua, hyprLegacy);
            writer.command = ["sh", "-c", 'mkdir -p "$(dirname "$1")" && echo on > "$1"', "sh", flag];
        } else {
            writer.command = ["sh", "-c", 'rm -f "$1"; hyprctl reload >/dev/null', "sh", flag];
        }
        writer.running = true;
    }

    FileView {
        path: root.flag
        printErrors: false
        onLoaded: if (text().includes("on"))
                      root.enabled = true
    }
    Process {
        id: writer
    }

    IpcHandler {
        target: "game"
        function toggle(): string {
            root.toggle();
            return root.enabled ? "on" : "off";
        }
        function on(): void {
            root.setEnabled(true);
        }
        function off(): void {
            root.setEnabled(false);
        }
        function status(): string {
            return root.enabled ? "on" : "off";
        }
    }
}
