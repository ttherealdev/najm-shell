pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

Singleton {
    id: root
    readonly property string cli: Quickshell.shellDir + "/cli/target/release/najm"

    property var apps: []
    property var terminal: []
    property bool busy: false
    property int wanted: 0
    onWantedChanged: if (wanted > 0)
                         refresh()

    readonly property var info: ({
                                     kitty: {
                                         icon: "terminal",
                                         what: "Terminal colours and the 16 ANSI colours every terminal app uses"
                                     },
                                     gtk: {
                                         icon: "widgets",
                                         what: "GTK 3 / 4 apps, the dark / light preference and the cursor"
                                     },
                                     zen: {
                                         icon: "public",
                                         what: "Toolbars, tabs, url bar and menus, on its next start"
                                     },
                                     nvim: {
                                         icon: "code",
                                         what: "Editor, statusline and syntax, live"
                                     },
                                     zed: {
                                         icon: "edit_note",
                                         what: "A najm theme that Zed reloads live"
                                     },
                                     strata: {
                                         icon: "folder_open",
                                         what: "The file manager and its file picker"
                                     },
                                     telegram: {
                                         icon: "send",
                                         what: "Colours and a star-sky chat background (najm setup telegram once)"
                                     },
                                     vesktop: {
                                         icon: "forum",
                                         what: "Discord through Vencord's theme folder, live"
                                     },
                                     swayimg: {
                                         icon: "image",
                                         what: "Viewer and gallery background, thumbnails, text, on its next start"
                                     },
                                     cava: {
                                         icon: "graphic_eq",
                                         what: "Bar gradient in the terminal visualiser, live"
                                     },
                                     fuzzel: {
                                         icon: "search",
                                         what: "Launcher colours, on its next start"
                                     }
                                 })

    function isOn(key) {
        return Config.colors.apps && !(Config.colors.appsOff ?? []).includes(key);
    }
    function setOn(key, on) {
        const off = (Config.colors.appsOff ?? []).filter(k => k !== key);
        if (!on)
            off.push(key);
        Config.colors.appsOff = off;
        if (on && key === "telegram")
            run([cli, "setup", "telegram"]);
        else
            run(on ? [cli, "theme", "apply", "--only", key] : [cli, "theme", "remove", key]);
    }
    function applyAll() {
        const off = (Config.colors.appsOff ?? []).join(",");
        run(off ? [cli, "theme", "apply", "--skip", off] : [cli, "theme", "apply"]);
    }
    function run(cmd) {
        worker.queue.push(cmd);
        pump();
    }
    function pump() {
        if (worker.running || worker.queue.length === 0)
            return;
        busy = true;
        worker.command = worker.queue.shift();
        worker.running = true;
    }
    function refresh() {
        if (!lister.running)
            lister.running = true;
    }
    Process {
        id: worker
        property var queue: []
        onExited: {
            root.busy = false;
            root.refresh();
            Qt.callLater(root.pump);
        }
    }
    Process {
        id: lister
        command: [root.cli, "theme", "status"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const d = JSON.parse(text);
                    root.apps = d.apps ?? [];
                    root.terminal = d.terminal ?? [];
                } catch (e) {}
            }
        }
    }
}
