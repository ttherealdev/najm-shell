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
