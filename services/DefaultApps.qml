pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

Singleton {
    id: root
    readonly property string cli: Quickshell.shellDir + "/cli/target/release/najm"
    property var roles: []
    property int wanted: 0
    onWantedChanged: if (wanted > 0)
                         refresh()
    function refresh() {
        lister.running = true;
    }
    Process {
        id: lister
        command: [root.cli, "apps", "list"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    root.roles = JSON.parse(text).roles;
                } catch (e) {}
            }
        }
    }
    function role(key) {
        return roles.find(r => r.key === key) ?? null;
    }

    function set(key, id) {
        setter.key = key;
        setter.command = [cli, "apps", "set", key, id];
        setter.environment = {
            NAJM_TERMINAL: Config.apps.terminalCmd || "kitty"
        };
        setter.running = true;
    }
    Process {
        id: setter
        property string key
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const r = JSON.parse(text);
                    if (["terminal", "browser", "files", "editor"].includes(r.role)) {
                        Config.apps[r.role] = r.id;
                        Config.apps[r.role + "Cmd"] = r.command;
                        reload.restart();
                    }
                } catch (e) {}
                root.refresh();
            }
        }
    }

    Timer {
        id: reload
        interval: 400
        onTriggered: Quickshell.execDetached([root.cli, "hypr", "reload"])
    }
}
