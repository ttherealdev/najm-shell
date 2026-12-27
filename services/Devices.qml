pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

// The CLI listens to the kernel and sends the notifications; here it only runs or not
Singleton {
    id: root
    readonly property var cfg: Config.devices
    readonly property var command: [Quickshell.shellDir + "/cli/target/release/najm", "devices", "watch"].concat(cfg.usbRemoved ? [] : ["--no-removed"], cfg.usbInputs ? [] :
                                                                                                                                                                      ["--no-inputs"])
    onCommandChanged: if (watcher.running) {
                          watcher.running = false;
                          again.restart();
                      }
    Timer {
        id: again
        interval: 100
        onTriggered: watcher.running = Qt.binding(() => root.on)
    }
    readonly property bool on: Config.ready && cfg.usb
    Process {
        id: watcher
        running: root.on
        command: root.command
        stderr: StdioCollector {
            onStreamFinished: if (text.trim())
                                  console.warn("usb:", text.trim())
        }
    }
}
