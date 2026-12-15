import QtQuick

// A najm plugin: najm sets `api`, and reads `commands` and `tile` (see docs/plugins.md).
QtObject {
    id: root
    property var api

    readonly property int focusMin: api ? api.value("focus") : 25
    readonly property int restMin: api ? api.value("rest") : 5
    property string phase: "idle"
    property int left: 0

    function start(p) {
        phase = p;
        left = (p === "focus" ? focusMin : restMin) * 60;
        if (api.value("dnd"))
            api.config.notifs.dnd = p === "focus";
        tick.restart();
    }
    function stop() {
        if (phase === "focus" && api.value("dnd"))
            api.config.notifs.dnd = false;
        phase = "idle";
        tick.stop();
    }
    function clock() {
        return Math.floor(left / 60) + ":" + String(left % 60).padStart(2, "0");
    }

    property Timer tick: Timer {
        interval: 1000
        repeat: true
        onTriggered: {
            if (--root.left > 0)
                return;
            const was = root.phase;
            root.api.notify(was === "focus" ? "Time for a break" : "Back to it", was === "focus" ? root.restMin + " minutes off" : root.focusMin
                                                                                                  + " minutes of focus", was === "focus" ? "coffee" : "timer");
            if (root.api.value("auto"))
                root.start(was === "focus" ? "rest" : "focus");
            else
                root.stop();
        }
    }

    readonly property var commands: [
        {
            name: "Focus",
            subtitle: phase === "focus" ? "Running · " + clock() + " left" : focusMin + " minutes, then a break",
            icon: "timer",
            run: () => root.start("focus")
        },
        {
            name: "Take a break",
            subtitle: restMin + " minutes",
            icon: "coffee",
            run: () => root.start("rest")
        },
        {
            name: "Stop the timer",
            subtitle: phase === "idle" ? "Not running" : "Ends this round",
            icon: "stop_circle",
            run: () => root.stop()
        }
    ]

    readonly property var tile: ({
            title: "Pomodoro",
            subtitle: phase === "idle" ? focusMin + " min focus" : (phase === "focus" ? "Focus · " : "Break · ") + clock(),
            icon: phase === "rest" ? "coffee" : "timer",
            active: phase !== "idle",
            toggle: () => phase === "idle" ? root.start("focus") : root.stop()
        })
}
