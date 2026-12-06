pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Services.Pipewire
import "../theme"

Singleton {
    id: root

    readonly property var sink: Pipewire.defaultAudioSink
    readonly property real volume: sink?.audio?.volume ?? 0
    readonly property bool muted: sink?.audio?.muted ?? false
    readonly property int percent: Math.round(volume * 100)
    readonly property string icon: muted ? "volume_off" : volume === 0 ? "volume_mute" : volume < 0.5 ? "volume_down" : "volume_up"

    readonly property var source: Pipewire.defaultAudioSource
    readonly property bool hasMic: source !== null
    readonly property real micVolume: source?.audio?.volume ?? 0
    readonly property bool micMuted: source?.audio?.muted ?? true

    readonly property var sinks: Pipewire.nodes.values.filter(n => n.isSink && !n.isStream && n.audio)
    readonly property var sources: Pipewire.nodes.values.filter(n => !n.isSink && !n.isStream && n.audio && (n.properties?.["media.class"]
                                                                                                             ?? "") === "Audio/Source")

    readonly property var streams: Pipewire.nodes.values.filter(n => n.isStream && n.isSink && n.audio)

    readonly property var apps: {
        const m = {};
        for (const n of streams) {
            const p = n.properties ?? {};
            const name = p["application.name"] || nameOf(n);
            if (!m[name])
                m[name] = {
                    name: name,
                    bin: p["application.process.binary"] || "",
                    icon: p["application.icon-name"] || "",
                    streams: []
                };
            m[name].streams.push(n);
        }
        return Object.values(m);
    }
    function appIcon(a) {
        const key = (a.bin || a.name).toLowerCase(), nm = a.name.toLowerCase();
        const e = DesktopEntries.heuristicLookup(a.bin) ?? DesktopEntries.heuristicLookup(a.name) ?? DesktopEntries.applications.values.find(
                  d => (d.id ?? "").toLowerCase().startsWith(key) || (d.name ?? "").toLowerCase().startsWith(nm));
        return Quickshell.iconPath(e?.icon || a.icon || a.name.toLowerCase(), true);
    }
    function appVolume(a) {
        return Math.max(0, ...a.streams.map(n => n.audio?.volume ?? 0));
    }
    function appMuted(a) {
        return a.streams.every(n => n.audio?.muted);
    }
    function setAppVolume(a, v) {
        for (const n of a.streams)
            if (n.audio) {
                n.audio.muted = false;
                n.audio.volume = v;
            }
    }
    function toggleAppMute(a) {
        const to = !appMuted(a);
        for (const n of a.streams)
            if (n.audio)
                n.audio.muted = to;
    }
    function nameOf(n) {
        return n?.nickname || n?.description || n?.name || "Unknown";
    }
    function iconOf(n) {
        const s = ((n?.description ?? "") + " " + (n?.name ?? "")).toLowerCase();
        if (s.includes("bluez") || s.includes("headset") || s.includes("headphone") || s.includes("buds"))
            return "headphones";
        if (s.includes("hdmi") || s.includes("displayport"))
            return "tv";
        if (s.includes("usb"))
            return "usb";
        return n?.isSink ? "speaker" : "mic";
    }
    function setVolume(v) {
        if (sink?.audio) {
            sink.audio.muted = false;
            sink.audio.volume = Math.max(0, Math.min(Config.sound.maxVolume / 100, v));
        }
    }
    function step(d) {
        setVolume(volume + d);
    }
    function setMicVolume(v) {
        if (source?.audio) {
            source.audio.muted = false;
            source.audio.volume = Math.max(0, Math.min(1, v));
        }
    }
    function toggleMute() {
        if (sink?.audio)
            sink.audio.muted = !sink.audio.muted;
    }
    function toggleMic() {
        if (source?.audio)
            source.audio.muted = !source.audio.muted;
    }
    function useSink(n) {
        Pipewire.preferredDefaultAudioSink = n;
    }
    function useSource(n) {
        Pipewire.preferredDefaultAudioSource = n;
    }

    PwObjectTracker {
        objects: [Pipewire.defaultAudioSink, Pipewire.defaultAudioSource].concat(root.sinks).concat(root.sources)
    }
}
