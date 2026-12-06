pragma Singleton
pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.Mpris
import Quickshell.Services.Pipewire
import "../theme"

Singleton {
    id: root

    readonly property var players: Mpris.players.values.filter(p => !p.dbusName.startsWith("org.mpris.MediaPlayer2.playerctld"))

    property MprisPlayer player: null
    readonly property int playerIndex: players.indexOf(player)

    onPlayersChanged: if (!player || players.indexOf(player) < 0)
                          player = players.find(p => p.isPlaying) ?? players[0] ?? null

    Variants {
        model: root.players
        Connections {
            required property MprisPlayer modelData
            target: modelData
            function onIsPlayingChanged() {
                if (modelData.isPlaying && !(root.player?.isPlaying ?? false))
                    root.player = modelData;
            }
        }
    }

    function select(i) {
        if (i >= 0 && i < players.length)
            player = players[i];
    }

    readonly property bool active: player !== null
    readonly property bool playing: player?.isPlaying ?? false
    readonly property string title: player?.trackTitle ?? ""
    readonly property string artist: player?.trackArtist ?? ""
    readonly property string album: player?.trackAlbum ?? ""
    readonly property string artUrl: player?.trackArtUrl ?? ""
    readonly property real position: player?.position ?? 0
    readonly property real length: (player?.lengthSupported ?? false) ? player.length : 0
    readonly property bool canSeek: player?.canSeek ?? false
    readonly property bool canNext: player?.canGoNext ?? false
    readonly property bool canPrevious: player?.canGoPrevious ?? false
    readonly property bool isBrowser: isBrowserPlayer(player)
    readonly property string name: nameOf(player)
    readonly property real progress: length > 0 ? Math.max(0, Math.min(1, position / length)) : 0
    readonly property string trackKey: (player?.dbusName ?? "") + "|" + title + "|" + artist

    function time(s) {
        s = Math.max(0, Math.floor(Number.isFinite(s) ? s : 0));
        const m = Math.floor(s / 60), sec = String(s % 60).padStart(2, "0");
        return m >= 60 ? Math.floor(m / 60) + ":" + String(m % 60).padStart(2, "0") + ":" + sec : m + ":" + sec;
    }

    Timer {
        interval: 250
        repeat: true
        running: root.playing
        onTriggered: root.player.positionChanged()
    }

    function togglePlaying() {
        if (player?.canTogglePlaying)
            player.togglePlaying();
    }
    function next() {
        if (canNext)
            player.next();
    }
    function previous() {
        if (canPrevious)
            player.previous();
    }
    function seek(seconds) {
        if (canSeek)
            player.position = Math.max(0, Math.min(length, seconds));
    }

    readonly property bool shuffle: player?.shuffle ?? false
    readonly property bool shuffleSupported: (player?.shuffleSupported ?? false) && (player?.canControl ?? false)

    readonly property int loop: !player ? 0 : player.loopState === MprisLoopState.Playlist ? 1 : player.loopState === MprisLoopState.Track
                                                                                             ? 2 : 0
    readonly property bool loopSupported: (player?.loopSupported ?? false) && (player?.canControl ?? false)

    function toggleShuffle() {
        if (shuffleSupported)
            player.shuffle = !player.shuffle;
    }
    function cycleLoop() {
        if (!loopSupported)
            return;
        player.loopState = loop === 0 ? MprisLoopState.Playlist : loop === 1 ? MprisLoopState.Track : MprisLoopState.None;
    }

    property int wanted: 0
    property var streams: []
    function matchStreams() {
        if (!player || wanted <= 0)
            return [];
        const keys = [player.desktopEntry, player.identity].filter(k => k).map(k => k.toLowerCase());
        return Pipewire.nodes.values.filter(n => {
            const p = n.properties ?? {};
            if (!n.isStream || p["media.class"] !== "Stream/Output/Audio")
                return false;
            const tokens = [p["application.name"], p["application.process.binary"]].filter(t => t).map(t => t.toLowerCase());
            return tokens.some(t => keys.some(k => k.includes(t) || t.includes(k)));
        });
    }
    function refreshStreams() {
        const next = matchStreams();
        const ids = a => a.map(n => n.id).sort().join(",");
        if (ids(next) !== ids(streams))
            streams = next;
    }
    Timer {
        id: streamSettle
        interval: 250
        onTriggered: root.refreshStreams()
    }
    Connections {
        target: Pipewire.nodes
        enabled: root.wanted > 0
        function onValuesChanged() {
            streamSettle.restart();
        }
    }
    onWantedChanged: streamSettle.restart()
    onPlayerChanged: streamSettle.restart()
    PwObjectTracker {
        objects: root.streams
    }

    readonly property bool volumeSupported: streams.length > 0 || ((player?.volumeSupported ?? false) && (player?.canControl ?? false))
    readonly property real volume: streams.length > 0 ? (streams[0].audio?.volume ?? 0) : (player?.volume ?? 0)
    readonly property bool muted: streams.length > 0 && (streams[0].audio?.muted ?? false)

    function setVolume(v) {
        v = Math.max(0, Math.min(1, v));
        if (streams.length > 0) {
            for (const n of streams)
                if (n.audio) {
                    n.audio.volume = v;
                    if (v > 0)
                        n.audio.muted = false;
                }
        } else if (volumeSupported) {
            player.volume = v;
        }
    }
    function stepVolume(direction) {
        setVolume(volume + direction * 0.05);
    }
    function toggleMute() {
        for (const n of streams)
            if (n.audio)
                n.audio.muted = !muted;
    }

    readonly property var browserIds: ["firefox", "zen", "librewolf", "floorp", "chromium", "chrome", "brave", "vivaldi", "edge", "opera",
        "thorium", "helium"]

    function isBrowserPlayer(p) {
        if (!p)
            return false;
        const id = ((p.desktopEntry || "") + " " + (p.identity || "") + " " + p.dbusName).toLowerCase();
        return browserIds.some(b => id.includes(b));
    }
    function urlOf(p) {
        return p?.metadata?.["xesam:url"] ?? "";
    }
    function isYouTube(p) {
        return /(^|\.|\/)(youtube\.com|youtu\.be)/.test(urlOf(p));
    }
    function entryOf(p) {
        return p?.desktopEntry ? DesktopEntries.byId(p.desktopEntry) : null;
    }

    function nameOf(p) {
        if (!p)
            return "";
        if (isYouTube(p))
            return /music\.youtube\.com/.test(urlOf(p)) ? "YouTube Music" : "YouTube";
        return entryOf(p)?.name || p.identity || "Player";
    }
    function iconOf(p) {
        const icon = entryOf(p)?.icon ?? p?.desktopEntry ?? "";
        return icon !== "" ? Quickshell.iconPath(icon, true) : "";
    }
    function glyphOf(p) {
        return isYouTube(p) ? "smart_display" : isBrowserPlayer(p) ? "web" : "music_note";
    }

    readonly property var entries: players.map(p => ({
        name: nameOf(p),
        icon: isYouTube(p) ? "" : iconOf(p),
        glyph: glyphOf(p),
        playing: p.isPlaying
    }))

    readonly property string cli: Quickshell.shellDir + "/cli/target/release/najm"
    readonly property string paletteFile: artUrl === "" ? "" : Quickshell.env("HOME") + "/.cache/najm/scheme/player-" + Qt.md5(artUrl + (
                                                                                                                                   Colors.isDark
                                                                                                                                   ? "|dark" :
                                                                                                                                     "|light"))
                                                          + ".json"
    property var palette: ({})
    function tone(role) {
        return palette[role] ?? Colors[role];
    }

    onPaletteFileChanged: if (paletteFile === "")
                              palette = {}
    FileView {
        id: paletteView
        path: root.paletteFile
        onLoaded: {
            try {
                root.palette = JSON.parse(text()).colors ?? {};
            } catch (e) {
                root.palette = {};
            }
        }
        onLoadFailed: paletteGen.start()
    }
    Process {
        id: paletteGen
        property string target: ""
        function start() {
            if (root.paletteFile === "" || (running && target === root.paletteFile))
                return;
            target = root.paletteFile;
            command = ["sh", "-c",
                       "b=\"$1\"; [ -x \"$b\" ] || b=bar; exec \"$b\" scheme \"$2\" --mode \"$4\" --variant tonal-spot --out \"$3\"", "sh",
                       root.cli, root.artUrl, target, Colors.isDark ? "dark" : "light"];
            running = true;
        }
        onExited: code => {
            if (code === 0 && target === root.paletteFile)
                paletteView.reload();
            else if (target !== root.paletteFile)
                start();
        }
    }
}
