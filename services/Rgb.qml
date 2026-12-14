pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

Singleton {
    id: root
    readonly property string cli: Quickshell.shellDir + "/cli/target/release/najm"
    readonly property var cfg: Config.rgb

    property var devices: []
    property bool reachable: false
    property string error: ""
    property var stops: []
    property var sample: []
    property var zones: ({})
    property int wanted: 0
    onWantedChanged: if (wanted > 0) {
                         refresh();
                         preview();
                     }

    readonly property var settings: ({
                                         style: cfg.style,
                                         source: cfg.source,
                                         custom: cfg.custom,
                                         brightness: cfg.brightness,
                                         vivid: cfg.vivid,
                                         hue: cfg.hue,
                                         reverse: cfg.reverse,
                                         sortHue: cfg.sortHue,
                                         targets: cfg.targets,
                                         address: cfg.address
                                     })
    readonly property string settingsJson: JSON.stringify(settings)
    onSettingsJsonChanged: {
        send();
        if (wanted > 0)
            previewSoon.restart();
    }
    Connections {
        target: Colors
        function onSchemeChanged() {
            root.send();
            if (root.wanted > 0)
                previewSoon.restart();
        }
    }

    property bool fadingOut: false
    readonly property bool live: Config.ready && Plugins.on("rgb") && (cfg.enabled || fadingOut)
    Connections {
        target: Config.rgb
        function onEnabledChanged() {
            if (Config.rgb.enabled) {
                root.fadingOut = false;
                Qt.callLater(root.send);
            } else {
                root.fadingOut = true;
                root.send();
                stopSoon.restart();
            }
        }
    }
    Timer {
        id: stopSoon
        interval: 900
        onTriggered: root.fadingOut = false
    }

    function send() {
        if (!server.running)
            return;
        server.write(JSON.stringify({
                                        cfg: root.settings,
                                        on: cfg.enabled,
                                        fade: 260
                                    }) + "\n");
    }
    function apply() {
        if (server.running)
            server.write(JSON.stringify({
                                            cfg: root.settings,
                                            on: cfg.enabled,
                                            rescan: true
                                        }) + "\n");
    }
    Process {
        id: server
        running: root.live
        command: [root.cli, "rgb", "serve"]
        stdinEnabled: true
        onStarted: root.send()
        stdout: SplitParser {
            onRead: line => {
                try {
                    const d = JSON.parse(line);
                    root.error = d.ok ? "" : (d.error ?? "");
                    if (d.ok)
                        root.reachable = true;
                } catch (e) {}
            }
        }
        onExited: if (root.live)
                      restart.restart()
    }
    Timer {
        id: restart
        interval: 1500
        onTriggered: if (root.live && !server.running)
                         server.running = true
    }

    Timer {
        id: previewSoon
        interval: 40
        onTriggered: root.preview()
    }
    function preview() {
        if (previewer.running) {
            previewer.again = true;
            return;
        }
        previewer.command = [root.cli, "rgb", "apply", "--dry", "--settings", root.settingsJson];
        previewer.running = true;
    }
    Process {
        id: previewer
        property bool again: false
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const d = JSON.parse(text);
                    root.stops = d.stops ?? [];
                    root.sample = d.sample ?? [];
                    const z = {};
                    for (const x of d.zones ?? [])
                        z[x.key] = x.colors;
                    root.zones = z;
                } catch (e) {}
            }
        }
        onExited: if (again) {
                      again = false;
                      Qt.callLater(root.preview);
                  }
    }

    function refresh() {
        if (!lister.running)
            lister.running = true;
    }
    Process {
        id: lister
        command: [root.cli, "rgb", "devices"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    root.devices = JSON.parse(text).devices ?? [];
                    root.reachable = true;
                } catch (e) {
                    root.devices = [];
                    root.reachable = false;
                }
            }
        }
        stderr: StdioCollector {
            onStreamFinished: if (text.trim() !== "")
                                  root.error = text.trim().split("\n").pop()
        }
    }

    function toggleZone(key, all) {
        let t = (cfg.targets ?? []).length ? cfg.targets.slice() : all.slice();
        const i = t.indexOf(key);
        if (i >= 0)
            t.splice(i, 1);
        else
            t.push(key);
        Config.rgb.targets = t;
    }
    function zoneOn(key) {
        const t = cfg.targets ?? [];
        return t.length === 0 || t.includes(key);
    }
}
