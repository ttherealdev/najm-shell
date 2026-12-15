pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import "../theme"

Singleton {
    id: root

    readonly property var cfg: Config.idle
    readonly property bool caffeine: cfg.caffeine
    readonly property int lockSecs: Math.max(0, cfg.lockAfter) * 60
    readonly property int offSecs: Math.max(0, cfg.screenOffAfter) * 60
    readonly property int sleepSecs: Math.max(0, cfg.sleepAfter) * 60
    readonly property int warnSecs: 30

    function toggleCaffeine() {
        cfg.caffeine = !cfg.caffeine;
    }
    function setCaffeine(on) {
        cfg.caffeine = on;
    }
    function lock() {
        Lock.lock();
    }

    // Idle only, so a Sleep you choose still works. `cat` waits on our stdin: when the shell goes, the lock goes too.
    Process {
        running: root.caffeine
        stdinEnabled: true
        command: ["systemd-inhibit", "--what=idle", "--who=najm", "--why=Caffeine", "--mode=block", "cat"]
    }
    // Locks left behind by older versions (they held sleep too, and outlived the shell)
    Component.onCompleted: Quickshell.execDetached(["pkill", "-f", "^[^ ]*systemd-inhibit --what=idle:sleep --who=bar --why=Caffeine sleep infinity$"])

    IdleMonitor {
        enabled: !root.caffeine && root.lockSecs > 0
        timeout: Math.max(1, root.lockSecs)
        respectInhibitors: true
        onIsIdleChanged: if (isIdle)
                             Lock.lock()
    }
    IdleMonitor {
        enabled: !root.caffeine && root.offSecs > 0
        timeout: Math.max(1, root.offSecs)
        respectInhibitors: true
        onIsIdleChanged: isIdle ? Hypr.screens(false) : Hypr.screens(true)
    }
    IdleMonitor {
        id: warnMon
        enabled: !root.caffeine && root.cfg.warn && root.sleepSecs > root.warnSecs
        timeout: Math.max(1, root.sleepSecs - root.warnSecs)
        respectInhibitors: true
    }
    IdleMonitor {
        id: sleepMon
        enabled: !root.caffeine && root.sleepSecs > 0
        timeout: Math.max(1, root.sleepSecs)
        respectInhibitors: true
        onIsIdleChanged: if (isIdle)
                             Lock.sleep()
    }

    readonly property bool warning: warnMon.enabled && warnMon.isIdle && !sleepMon.isIdle
    property int left: warnSecs
    onWarningChanged: {
        left = warnSecs;
        warning ? tick.start() : tick.stop();
    }
    Timer {
        id: tick
        interval: 1000
        repeat: true
        onTriggered: root.left = Math.max(0, root.left - 1)
    }

    IpcHandler {
        target: "caffeine"
        function toggle(): string {
            root.toggleCaffeine();
            return root.caffeine ? "on" : "off";
        }
        function on(): void {
            root.setCaffeine(true);
        }
        function off(): void {
            root.setCaffeine(false);
        }
        function status(): string {
            return root.caffeine ? "on" : "off";
        }
    }
}
