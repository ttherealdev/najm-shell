pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Hyprland
import "../theme"

Singleton {
    id: root

    readonly property var cfg: Config.keyboard
    readonly property var layouts: cfg.layouts ?? []
    readonly property string layoutString: layouts.map(l => l.layout).join(",")
    readonly property string variantString: layouts.map(l => l.variant ?? "").join(",")
    readonly property string options: [cfg.switchKey, cfg.extraOptions].filter(o => o).join(",")

    readonly property string wanted_: [layoutString, variantString, options, cfg.repeatDelay, cfg.repeatRate, cfg.numlock].join("|")
    onWanted_Changed: applySoon.restart()
    Timer {
        id: applySoon
        interval: 400
        onTriggered: root.apply()
    }
    property string applied: ""
    function apply() {
        if (applied === wanted_)
            return;
        applied = wanted_;
        Hypr.configure(`hl.config({ input = { kb_layout = "${layoutString}", kb_variant = "${variantString}", kb_options = "${options}", repeat_delay = 
${cfg.repeatDelay}, repeat_rate = ${cfg.repeatRate}, numlock_by_default = ${cfg.numlock} } })`, `keyword input:kb_layout ${layoutString}; keyword input:kb_variant 
${variantString}; keyword input:kb_options ${options}; keyword input:repeat_delay ${cfg.repeatDelay}; keyword input:repeat_rate 
${cfg.repeatRate}`);
        Qt.callLater(readActive);
    }
    Component.onCompleted: {
        applied = wanted_;
        readActive();
    }

    property string active: ""
    readonly property int activeIndex: Math.max(0, layouts.findIndex(l => nameOf(l) === active || active.startsWith(nameOf(l))))
    readonly property string short: (layouts[activeIndex]?.layout ?? "").slice(0, 2).toUpperCase()
    function next() {
        Hypr.dispatch(`hl.dsp.exec_cmd("hyprctl switchxkblayout all next")`, "exec hyprctl switchxkblayout all next");
    }
    function use(i) {
        Quickshell.execDetached(["hyprctl", "switchxkblayout", "all", String(i)]);
    }
    function readActive() {
        reader.running = true;
    }
    Process {
        id: reader
        command: ["hyprctl", "-j", "devices"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const k = JSON.parse(text).keyboards;
                    root.active = (k.find(x => x.main) ?? k[0])?.active_keymap ?? "";
                } catch (e) {}
            }
        }
    }
    Connections {
        target: Hyprland
        function onRawEvent(e) {
            if (e.name === "activelayout")
                root.active = e.data.split(",").slice(1).join(",");
        }
    }

    property var all: []
    property var switches: []
    property int wanted: 0
    onWantedChanged: if (wanted > 0 && all.length === 0)
                         lister.running = true
    Process {
        id: lister
        command: [Quickshell.shellDir + "/cli/target/release/najm", "keyboard", "list"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const d = JSON.parse(text);
                    root.all = d.layouts;
                    root.switches = d.switches;
                } catch (e) {}
            }
        }
    }
    function nameOf(l) {
        const lay = all.find(x => x.code === l.layout);
        if (!lay)
            return l.layout + (l.variant ? " (" + l.variant + ")" : "");
        if (!l.variant)
            return lay.name;
        return lay.variants.find(v => v.code === l.variant)?.name ?? lay.name + " (" + l.variant + ")";
    }

    function add(layout, variant) {
        cfg.layouts = layouts.concat([
                                         {
                                             layout: layout,
                                             variant: variant ?? ""
                                         }
                                     ]);
    }
    function remove(i) {
        if (layouts.length > 1) {
            const l = layouts.slice();
            l.splice(i, 1);
            cfg.layouts = l;
        }
    }
    function moveUp(i) {
        if (i > 0) {
            const l = layouts.slice();
            [l[i - 1], l[i]] = [l[i], l[i - 1]];
            cfg.layouts = l;
        }
    }

    IpcHandler {
        target: "keyboard"
        function next(): void {
            root.next();
        }
        function current(): string {
            return root.active;
        }
    }
}
