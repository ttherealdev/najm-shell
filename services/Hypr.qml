pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Hyprland
import Quickshell.Io

Singleton {
    id: root
    readonly property var monitorFocused: Hyprland.focusedMonitor
    readonly property int focusedId: Hyprland.focusedWorkspace?.id ?? 1

    readonly property var occupied: Hyprland.workspaces.values.filter(w => w.id > 0 && (w.toplevels?.values?.length ?? 1) > 0).map(w
                                                                                                                                   => w.id)
    readonly property int highest: Math.max(0, ...Hyprland.workspaces.values.filter(w => w.id > 0).map(w => w.id))
    readonly property var window: Hyprland.activeToplevel
    readonly property string title: window?.title ?? ""
    readonly property string appId: window?.lastIpcObject?.class ?? window?.wayland?.appId ?? ""
    readonly property string appName: {
        if (!window)
            return "";
        const e = DesktopEntries.heuristicLookup(appId);
        return e?.name || appId;
    }

    readonly property var hidden: Hyprland.toplevels.values.filter(t => t.workspace?.name === "special:minimized")
    function hideWindow(address) {
        dispatch(`hl.dsp.window.move({ workspace = "special:minimized", follow = false, window = "address:0x${address}" })`, `movetoworkspacesilent special:minimized,address:0x
${address}`);
    }

    function unhide(t) {
        const a = "address:0x" + t.address;
        dispatch(`hl.dsp.window.move({ workspace = "${focusedId}", window = "${a}" })`, `movetoworkspace ${focusedId},${a}`);
    }
    function unhideAll() {
        for (const t of hidden)
            unhide(t);
    }

    property bool lua: false
    property var urgent: []
    function dispatch(luaCmd, legacy) {
        Quickshell.execDetached(["hyprctl", "dispatch", lua ? luaCmd : legacy]);
    }
    function go(id) {
        if (id >= 1)
            dispatch(`hl.dsp.focus({ workspace = "${id}" })`, `workspace ${id}`);
    }
    function step(d) {
        go(Math.max(1, focusedId + (d > 0 ? 1 : -1)));
    }
    function configure(luaCode, legacyBatch) {
        Quickshell.execDetached(lua ? ["hyprctl", "eval", luaCode] : ["hyprctl", "--batch", legacyBatch]);
    }
    function screens(on) {
        dispatch(`hl.dsp.dpms({ action = "${on ? "on" : "off"}" })`, on ? "dpms on" : "dpms off");
    }
    readonly property string focusedOutput: Hyprland.focusedMonitor?.name ?? ""

    function snapshot(cb) {
        snap.cb = cb;
        snap.running = true;
    }
    Process {
        id: snap
        property var cb
        command: ["sh", "-c", "hyprctl -j monitors; printf '\\036'; hyprctl -j clients"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const [mj, cj] = text.split("\x1e");
                    const mons = JSON.parse(mj), clients = JSON.parse(cj);
                    const m = mons.find(m => m.focused) ?? mons[0];
                    const ws = [m.activeWorkspace?.id, m.specialWorkspace?.id].filter(i => i);
                    const wins = clients.filter(c => c.mapped && !c.hidden && ws.includes(c.workspace?.id)).sort((a, b) => (b.fullscreen
                                                                                                                           ? 1 : 0) - (
                              a.fullscreen ? 1 : 0) || (a.focusHistoryID ?? 0) - (b.focusHistoryID ?? 0)).map(c => ({
                                  x: c.at[0] - m.x,
                                  y: c.at[1] - m.y,
                                  w: c.size[0],
                                  h: c.size[1],
                                  title: c.title,
                                  cls: c["class"]
                              }));
                    snap.cb?.({
                                  output: m.name,
                                  scale: m.scale || 1,
                                  x: m.x,
                                  y: m.y,
                                  windows: wins
                              });
                } catch (e) {
                    snap.cb?.(null);
                }
            }
        }
    }
    onFocusedIdChanged: urgent = urgent.filter(i => i !== focusedId)
    Process {
        running: true
        command: ["hyprctl", "dispatch", "hl.dsp.no_op()"]
        stdout: StdioCollector {
            onStreamFinished: root.lua = !/error|invalid/i.test(text)
        }
    }

    Connections {
        target: Hyprland
        function onRawEvent(e) {
            if (e.name === "urgent") {
                const a = "0x" + e.data.replace(/^0x/, "");
                const t = Hyprland.toplevels.values.find(t => "0x" + t.address.replace(/^0x/, "") === a);
                const id = t?.workspace?.id ?? 0;
                if (id > 0 && id !== root.focusedId && !root.urgent.includes(id))
                    root.urgent = root.urgent.concat([id]);
            }
            if (["openwindow", "closewindow", "movewindow", "movewindowv2"].includes(e.name))
                Hyprland.refreshWorkspaces();
            if (["activewindow", "windowtitle", "windowtitlev2"].includes(e.name))
                Hyprland.refreshToplevels();
        }
    }
}
