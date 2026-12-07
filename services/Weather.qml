pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

Singleton {
    id: root

    readonly property bool enabled: Config.weather.enabled
    readonly property bool auto: Config.weather.city.trim() === ""
    property string guess: ""
    function wantGuess() {
        if (!guess && !guesser.running)
            guesser.running = true;
    }
    Process {
        id: guesser
        command: [Quickshell.shellDir + "/cli/target/release/najm", "weather", "--guess"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    root.guess = JSON.parse(text).city ?? "";
                } catch (e) {}
            }
        }
    }
    property var data: null
    readonly property bool ready: !!data && !data.error && !!data.now
    readonly property string error: data?.error ?? ""
    readonly property bool loading: proc.running
    readonly property var now: ready ? data.now : null
    readonly property string deg: data?.deg ?? "°"
    readonly property string temp: ready ? Math.round(now.temp) + "°" : ""

    function refresh(force) {
        if (!enabled && !force)
            return;
        proc.force = !!force;
        if (proc.running)
            proc.again = true;
        else
            proc.running = true;
    }

    readonly property string want: [Config.weather.enabled, Config.weather.city.trim().toLowerCase(), Config.weather.units].join("|")
    onWantChanged: settle.restart()
    Timer {
        id: settle
        interval: 900
        onTriggered: {
            if (!root.enabled) {
                root.data = null;
                return;
            }
            root.refresh(false);
        }
    }
    Component.onCompleted: settle.restart()

    Timer {
        running: root.enabled
        repeat: true
        interval: 15 * 60 * 1000
        onTriggered: root.refresh(false)
    }

    Process {
        id: proc
        property bool force: false
        property bool again: false
        command: [Quickshell.shellDir + "/cli/target/release/najm", "weather"].concat(force ? ["--refresh"] : [])
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    root.data = JSON.parse(text);
                } catch (e) {
                    root.data = {
                        error: "The weather couldn't be read"
                    };
                }
            }
        }
        onExited: if (again) {
                      again = false;
                      Qt.callLater(() => proc.running = true);
                  }
    }
}
