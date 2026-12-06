pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

Singleton {
    id: root

    property bool locked: false
    property bool preview: false

    function lock() {
        preview = false;
        locked = true;
    }
    function showPreview() {
        if (!locked)
            preview = true;
    }

    function sleep() {
        if (Config.idle.lockBeforeSleep)
            lock();
        suspendLater.restart();
    }
    Timer {
        id: suspendLater
        interval: 700
        onTriggered: Quickshell.execDetached(["systemctl", "suspend"])
    }

    Process {
        id: logind
        running: true

        command: ["setpriv", "--pdeathsig", "TERM", "--", "gdbus", "monitor", "--system", "--dest", "org.freedesktop.login1"]
        stdout: SplitParser {
            onRead: line => {
                if (line.includes(".Session.Lock ("))
                    root.lock();
                else if (line.includes(".PrepareForSleep (true") && Config.idle.lockBeforeSleep)
                    root.lock();
            }
        }
        onRunningChanged: if (!running)
                              relisten.restart()
    }
    Timer {
        id: relisten
        interval: 3000
        onTriggered: logind.running = true
    }

    IpcHandler {
        target: "lock"
        function lock(): void {
            root.lock();
        }
        function preview(): void {
            root.showPreview();
        }
        function closePreview(): void {
            root.preview = false;
        }
        function sleep(): void {
            root.sleep();
        }
        function status(): string {
            return root.locked ? "locked" : "unlocked";
        }
    }
}
