pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

Singleton {
    id: root

    property string zone: ""
    property var zones: []
    property int wanted: 0
    property string error: ""
    onWantedChanged: if (wanted > 0) {
                         reader.running = true;
                         if (!zones.length)
                             lister.running = true;
                     }
    Component.onCompleted: reader.running = true

    Process {
        id: reader
        command: ["timedatectl", "show", "-p", "Timezone", "--value"]
        stdout: StdioCollector {
            onStreamFinished: root.zone = text.trim()
        }
    }
    Process {
        id: lister
        command: ["timedatectl", "list-timezones"]
        stdout: StdioCollector {
            onStreamFinished: root.zones = text.trim().split("\n")
        }
    }

    function setZone(z) {
        error = "";
        setter.command = ["kitty", "--class", "najm-auth", "-o", "initial_window_width=60c", "-o", "initial_window_height=8c", "--title",
                          "Set the time zone", "sh", "-c",
                          'echo "Time zone → $1"; sudo timedatectl set-timezone "$1" && echo "Done." || { echo "Failed."; sleep 3; }; sleep 0.8',
                          "sh", z];
        setter.running = true;
    }
    Process {
        id: setter
        stderr: StdioCollector {
            onStreamFinished: if (text.trim())
                                  root.error = text.trim().split("\n").pop()
        }
        onExited: reader.running = true
    }

    readonly property string timeFormat: (Config.region.clock24 ? "HH:mm" : "h:mm") + (Config.region.seconds ? ":ss" : "") + (
                                             Config.region.clock24 ? "" : " AP")
}
