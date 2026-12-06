import QtQuick

Item {
    id: m

    property string state: "hidden"
    property bool hoverOpens: true
    property int hoverDelay: 140
    property int leaveDelay: 350
    property bool hold: false

    readonly property bool shown: state !== "hidden"
    readonly property bool pinned: state === "open"
    signal moved(string from, string to)

    readonly property var table: ({
                                      hidden: {
                                          hoverHeld: "peek",
                                          pin: "open",
                                          toggle: "open"
                                      },
                                      peek: {
                                          leaveHeld: "hidden",
                                          pin: "open",
                                          toggle: "hidden",
                                          close: "hidden"
                                      },
                                      open: {
                                          unpin: "peek",
                                          toggle: "hidden",
                                          close: "hidden"
                                      }
                                  })

    function send(event) {
        const to = table[state]?.[event];
        if (!to)
            return false;
        if (event === "hoverHeld" && !hoverOpens)
            return false;
        if (event === "leaveHeld" && hold) {
            leaveTimer.restart();
            return false;
        }
        const from = state;
        state = to;
        moved(from, to);
        return true;
    }

    property bool inside: false
    function pointer(isInside) {
        inside = isInside;
        if (isInside) {
            leaveTimer.stop();
            if (state === "hidden")
                hoverTimer.restart();
        } else {
            hoverTimer.stop();
            if (state === "peek")
                leaveTimer.restart();
        }
    }
    Timer {
        id: hoverTimer
        interval: Math.max(0, m.hoverDelay)
        onTriggered: if (m.inside)
                         m.send("hoverHeld")
    }
    Timer {
        id: leaveTimer
        interval: m.leaveDelay
        onTriggered: if (!m.inside)
                         m.send("leaveHeld")
    }
}
