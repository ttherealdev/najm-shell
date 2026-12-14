pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

// Night light and software dimming, both through hyprsunset's colour matrix.
// najm runs its own `hyprsunset -i` only while something needs it, and drives it with `hyprctl hyprsunset ...`.
Singleton {
    id: root
    readonly property var cfg: Config.night

    // Software brightness for screens without hardware control (set by Display), 0.2..1
    property real gamma: 1
    // While a settings slider is held, show the chosen warmth right away
    property bool preview: false
    // "Off until tomorrow" style overrides: -1 none, 0 forced off, 1 forced on; cleared at the next schedule edge
    property int force: -1

    function mins(s) {
        const m = /^(\d{1,2}):(\d{2})/.exec(s || "");
        return m ? (+m[1]) * 60 + (+m[2]) : -1;
    }
    function hhmm(m) {
        m = ((m % 1440) + 1440) % 1440;
        return String(Math.floor(m / 60)).padStart(2, "0") + ":" + String(m % 60).padStart(2, "0");
    }
    readonly property var today: Weather.data?.days?.[0] ?? null
    readonly property bool sunKnown: !!today && mins(today.sunset) >= 0 && mins(today.sunrise) >= 0
    readonly property bool bySun: cfg.schedule === "sun" && sunKnown
    readonly property int startMin: bySun ? mins(today.sunset) : mins(cfg.from)
    readonly property int endMin: bySun ? mins(today.sunrise) : mins(cfg.to)

    property int now: 0
    function tick() {
        const d = new Date();
        now = d.getHours() * 60 + d.getMinutes();
    }
    Timer {
        interval: 30000
        running: true
        repeat: true
        triggeredOnStart: true
        onTriggered: root.tick()
    }

    // 0 by day, 1 at night, easing in and out over `fade` minutes at the edges
    readonly property real scheduled: {
        if (cfg.schedule === "always")
            return 1;
        const s = startMin, e = endMin, n = now, f = Math.max(1, cfg.fade);
        if (s < 0 || e < 0 || s === e)
            return 0;
        const inside = s < e ? n >= s && n < e : n >= s || n < e;
        if (!inside)
            return 0;
        const since = (n - s + 1440) % 1440, until = (e - n + 1440) % 1440;
        return Math.min(1, (since + 1) / f, until / f);
    }
    readonly property bool nightNow: scheduled > 0
    onNightNowChanged: force = -1
    readonly property real amount: !cfg.enabled || !Plugins.on("night") ? 0 : preview ? 1 : force === 0 ? 0 : force === 1 ? 1 : scheduled
    readonly property bool active: amount > 0
    readonly property int temperature: Math.round(6500 - (6500 - cfg.temperature) * amount)

    readonly property string label: {
        if (!cfg.enabled)
            return "Off";
        if (cfg.schedule === "always")
            return force === 0 ? "Off for now" : "On";
        if (force === 0)
            return "Off until " + hhmm(startMin);
        if (force === 1 || active)
            return "On until " + hhmm(endMin);
        return "From " + hhmm(startMin);
    }

    // One switch for the quick panel: flips what's happening right now
    function toggle() {
        if (!cfg.enabled) {
            cfg.enabled = true;
            force = nightNow || cfg.schedule === "always" ? -1 : 1;
        } else if (active)
            force = 0;
        else
            force = nightNow || cfg.schedule === "always" ? -1 : 1;
    }

    // hyprsunset runs only while it changes something
    readonly property bool needed: amount > 0 || gamma < 0.995
    property bool up: false
    Process {
        id: sunset
        running: root.needed
        command: ["hyprsunset", "-i"]
        onStarted: settle.restart()
        onExited: {
            root.up = false;
            sent = "";
            if (root.needed)
                again.restart();
        }
        property string sent: ""
    }
    Timer {
        id: settle
        interval: 350
        onTriggered: {
            root.up = true;
            push.restart();
        }
    }
    Timer {
        id: again
        interval: 2000
        onTriggered: if (root.needed)
                         sunset.running = true
    }

    readonly property string want: temperature + "|" + Math.round(gamma * 100)
    onWantChanged: push.restart()
    Timer {
        id: push
        interval: 40
        onTriggered: {
            if (!root.up || sunset.sent === root.want)
                return;
            sunset.sent = root.want;
            const t = root.temperature, g = Math.round(Math.max(0.2, root.gamma) * 100);
            Quickshell.execDetached(["sh", "-c", (t >= 6450 ? "hyprctl hyprsunset identity" : "hyprctl hyprsunset temperature " + t)
                                     + " >/dev/null; hyprctl hyprsunset gamma " + g + " >/dev/null"]);
        }
    }

    IpcHandler {
        target: "night"
        function toggle(): void {
            root.toggle();
        }
        function on(): void {
            root.cfg.enabled = true;
            root.force = root.nightNow ? -1 : 1;
        }
        function off(): void {
            root.force = root.cfg.enabled && root.nightNow ? 0 : -1;
        }
        function status(): string {
            return root.label + (root.active ? " · " + root.temperature + "K" : "");
        }
    }
}
