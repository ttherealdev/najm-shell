pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

Singleton {
    id: root

    property string query: ""
    property string category: "all"
    readonly property bool commandMode: query.startsWith(">")
    readonly property string search: (commandMode ? query.slice(1) : query).trim().toLowerCase()

    readonly property bool wallMode: commandMode && /^\s*wall(paper)?s?(\s|$)/i.test(query.slice(1))
    readonly property string wallRest: wallMode ? query.slice(1).replace(/^\s*wall(paper)?s?\s*/i, "").trim().toLowerCase() : ""
    onWallModeChanged: {
        Wallpaper.wanted += wallMode ? 1 : -1;
        if (!wallMode) {
            previewSoon.stop();
            Wallpaper.preview = "";
        }
    }
    readonly property var wallResults: {
        if (!wallMode)
        return [];
        let words = wallRest.split(/\s+/).filter(w => w);
        let kind = "";
        words = words.filter(w => {
                if (/^(animated|animation|video|videos|live|moving)$/.test(w)) {
                    kind = "video";
                    return false;
                }
                if (/^(image|images|still|stills|static|picture|pictures)$/.test(w)) {
                    kind = "image";
                    return false;
                }
                return true;
        });
        const text = words.join(" ");
        const pool = Wallpaper.list.filter(w => !kind || w.kind === kind);
        const ranked = text === "" ? pool : pool.map((w, i) => ({
                    w,
                    i,
                    s: root.scoreFor(text, w.name)
        })).filter(r => r.s > 0).sort((a, b) => b.s - a.s || a.i - b.i).map(r => r.w);
        return ranked.map(w => ({
                    id: w.path,
                    name: w.name,
                    subtitle: w.kind === "video" ? "Animated" : "Image",
                    image: "",
                    icon: w.kind === "video" ? "movie" : "image",
                    thumb: w.thumb ?? "",
                    kind: w.kind,
                    current: w.path === Wallpaper.path,
                    run: () => Wallpaper.set(w.path)
        }));
    }

    readonly property bool clipMode: commandMode && /^\s*(clip|clipboard|paste)(\s|$)/i.test(query.slice(1))
    readonly property bool schemeMode: commandMode && /^\s*(scheme|schemes|theme|colou?rs?)(\s|$)/i.test(query.slice(1))
    readonly property string schemeRest: schemeMode ? query.slice(1).replace(/^\s*\S+\s*/, "").trim().toLowerCase() : ""
    readonly property var schemeResults: {
        if (!schemeMode)
        return [];
        const c = Config.colors;
        const mine = (p, a) => c.preset === p && (a === undefined || (c.accent || "") === a);
        const strategies = [["auto", "From the wallpaper", "Neutral base on black & white pictures, its colour as accent"], ["vivid",
                "Wallpaper · vivid", "The most colourful part of the picture everywhere"], ["dominant", "Wallpaper · dominant",
                "What covers the most of the picture"],].map(([k, n, sub]) => ({
                    id: "strategy-" + k,
                    name: n,
                    subtitle: sub + (c.preset === "" && c.strategy === k ? "  ·  in use" : ""),
                    icon: "wallpaper",
                    keep: true,
                    run: () => {
                        Config.colors.preset = "";
                        Config.colors.accent = "";
                        Config.colors.strategy = k;
                    }
        }));
        let items = [];
        for (const p of Wallpaper.presets) {
            items.push({
                    id: "preset-" + p.key,
                    name: p.name,
                    subtitle: (p.dark ? "Dark" : "Light") + " · " + p.accents.length + " accents" + (mine(p.key) ? "  ·  in use" : ""),
                    icon: "palette",
                    keep: true,
                    words: p.name + " " + p.key,
                    run: () => Wallpaper.usePreset(p.key, "")
            });
            if (schemeRest !== "")
            for (const a of p.accents)
            items.push({
                    id: "preset-" + p.key + "-" + a.name,
                    name: p.name + " · " + a.name,
                    subtitle: a.color + (mine(p.key, a.name) ? "  ·  in use" : ""),
                    icon: "circle",
                    keep: true,
                    words: p.name + " " + p.key + " " + a.name,
                    run: () => Wallpaper.usePreset(p.key, a.name)
            });
        }
        items = strategies.concat(items);
        if (schemeRest === "")
        return items.map(i => Object.assign({
                    image: ""
                }, i));
        return items.map((it, i) => ({
                    it,
                    i,
                    s: schemeRest.split(/\s+/).reduce((t, w) => t + (root.scoreFor(w, it.words ?? it.name) > 0 ? root.scoreFor(w, it.words ?? it.name) :
                                -1e6), 0)
        })).filter(r => r.s > 0).sort((a, b) => b.s - a.s || a.i - b.i).map(r => Object.assign({
                    image: ""
                }, r.it));
    }

    property int wallIndex: 0
    readonly property var wallFocused: wallResults[wallIndex] ?? null
    onWallResultsChanged: {
        const i = wallResults.findIndex(w => w.id === Wallpaper.path);
        wallIndex = Math.max(0, wallRest === "" && i >= 0 ? i : 0);
    }
    function wallMove(d) {
        const n = wallResults.length;
        if (n)
        wallIndex = ((wallIndex + d) % n + n) % n;
    }
    function wallJump(i) {
        if (wallResults.length)
        wallIndex = Math.max(0, Math.min(wallResults.length - 1, i));
    }
    function wallApply() {
        if (wallFocused) {
            Wallpaper.set(wallFocused.id);
            launched();
        }
    }

    onWallFocusedChanged: previewSoon.restart()
    Timer {
        id: previewSoon
        interval: 220
        onTriggered: Wallpaper.preview = root.wallMode && Config.launcher.wallPreview && root.wallFocused && root.wallFocused.id
        !== Wallpaper.path ? root.wallFocused.id : ""
    }

    signal launched

    readonly property var categories: [
        {
            key: "all",
            name: "All",
            icon: "apps",
            match: []
        },
        {
            key: "internet",
            name: "Internet",
            icon: "language",
            match: ["Network", "WebBrowser", "Email", "Chat"]
        },
        {
            key: "dev",
            name: "Develop",
            icon: "code",
            match: ["Development", "IDE", "TextEditor"]
        },
        {
            key: "games",
            name: "Games",
            icon: "sports_esports",
            match: ["Game"]
        },
        {
            key: "media",
            name: "Media",
            icon: "play_circle",
            match: ["AudioVideo", "Audio", "Video", "Player"]
        },
        {
            key: "graphics",
            name: "Graphics",
            icon: "palette",
            match: ["Graphics", "Photography"]
        },
        {
            key: "office",
            name: "Office",
            icon: "description",
            match: ["Office", "Education"]
        },
        {
            key: "system",
            name: "System",
            icon: "memory",
            match: ["System", "Settings", "Monitor", "TerminalEmulator"]
        },
        {
            key: "utility",
            name: "Utilities",
            icon: "handyman",
            match: ["Utility", "Archiving", "FileManager"]
        }
    ]

    readonly property var apps: DesktopEntries.applications.values.filter(e => !e.noDisplay).sort((a, b) => a.name.localeCompare(
            b.name))

    function inCategory(e) {
        const c = categories.find(c => c.key === category);
        return !c || c.match.length === 0 || e.categories.some(x => c.match.includes(x));
    }
    function fromApp(e) {
        return {
            id: e.id,
            name: e.name,
            subtitle: e.genericName || e.comment || "",
            image: e.icon || "application-x-executable",
            icon: "",
            run: () => {
                root.launch(e);
                root.remember(e.id);
            }
        };
    }

    function launch(e) {
        if (!e.runInTerminal) {
            e.execute();
            return;
        }
        const cmd = (e.command && e.command.length) ? e.command : e.execString.split(" ").filter(w => w && !w.startsWith("%"));
        const term = (Config.apps.terminalCmd || "kitty").split(" ").filter(w => w);
        const dir = e.workingDirectory || Quickshell.env("HOME");
        Quickshell.execDetached({
                command: term.concat(["-e"]).concat(cmd.filter(w => !w.startsWith("%"))),
                workingDirectory: dir
        });
    }
    function sh(cmd) {
        Quickshell.execDetached(["sh", "-c", cmd]);
    }
    function terminal() {
        const t = apps.find(e => e.categories.includes("TerminalEmulator"));
        if (t)
        root.launch(t);
    }

    readonly property var commands: [
        {
            id: "settings",
            name: "Settings",
            subtitle: "Everything about the shell",
            icon: "tune",
            run: () => Bus.openSettings("")
        },
        {
            id: "settings-frame",
            name: "Frame & bar",
            subtitle: "Style, frame, melt",
            icon: "crop_free",
            run: () => Bus.openSettings("frame")
        },
        {
            id: "settings-motion",
            name: "Motion & jelly",
            subtitle: "Speed, how much panels wobble",
            icon: "animation",
            run: () => Bus.openSettings("motion")
        },
        {
            id: "player",
            name: "Player",
            subtitle: "Show or hide the music card",
            icon: "music_note",
            run: () => Bus.toggleDrawer()
        },
        {
            id: "lyrics",
            name: "Lyrics",
            subtitle: "The player, on the words",
            icon: "lyrics",
            run: () => Bus.toggleLyrics()
        },
        {
            id: "playpause",
            name: "Play / pause",
            subtitle: "The current player",
            icon: "play_pause",
            run: () => Media.togglePlaying()
        },
        {
            id: "next",
            name: "Next track",
            subtitle: "",
            icon: "skip_next",
            run: () => Media.next()
        },
        {
            id: "previous",
            name: "Previous track",
            subtitle: "",
            icon: "skip_previous",
            run: () => Media.previous()
        },
        {
            id: "switch",
            name: "Switch player",
            subtitle: "Spotify, YouTube, … in turn",
            icon: "swap_horiz",
            run: () => Media.select((Media.playerIndex + 1) % Math.max(1, Media.players.length))
        },
        {
            id: "wallpaper",
            name: "Wallpaper",
            subtitle: "Browse them right here (>wall animated, >wall image)",
            icon: "wallpaper",
            keep: true,
            run: () => root.query = ">wallpaper "
        },
        {
            id: "scheme",
            name: "Colour scheme",
            subtitle: "Wallpaper colours, Catppuccin, Gruvbox, Nord… (>scheme)",
            icon: "palette",
            keep: true,
            run: () => root.query = ">scheme "
        },
        {
            id: "wall-random",
            name: "Random wallpaper",
            subtitle: "Surprise me",
            icon: "shuffle",
            run: () => {
                Wallpaper.wanted += 1;
                Wallpaper.random();
                Wallpaper.wanted -= 1;
            }
        },
        {
            id: "settings-wallpaper",
            name: "Wallpaper & colours",
            subtitle: "Folders, pause on battery, scheme, variant",
            icon: "palette",
            run: () => Bus.openSettings("wallpaper")
        },
        {
            id: "monitor",
            name: "System monitor",
            subtitle: "CPU, memory, GPU, network, processes",
            icon: "monitor_heart",
            run: () => {
                Sys.open = true;
            }
        },
        {
            id: "clipboard",
            name: "Clipboard",
            subtitle: "Everything you copied, text and pictures (>clip)",
            icon: "content_paste",
            run: () => Clip.openRequested()
        },
        {
            id: "notifications",
            name: "Notifications",
            subtitle: "The notification centre",
            icon: "notifications",
            run: () => Notifs.centreRequested()
        },
        {
            id: "dnd",
            name: "Do not disturb",
            subtitle: "No pop-ups (critical ones still come)",
            icon: "do_not_disturb_on",
            run: () => Notifs.toggleDnd()
        },
        {
            id: "terminal",
            name: "Terminal",
            subtitle: "Open a terminal",
            icon: "terminal",
            run: () => root.terminal()
        },
        {
            id: "shot",
            name: "Screenshot",
            subtitle: "Pick a region, copied to the clipboard",
            icon: "screenshot_region",
            run: () => root.sh('sleep 0.3; grim -g "$(slurp)" - | wl-copy')
        },
        {
            id: "lock",
            name: "Lock",
            subtitle: "",
            icon: "lock",
            run: () => root.sh("loginctl lock-session")
        },
        {
            id: "sleep",
            name: "Sleep",
            subtitle: "",
            icon: "bedtime",
            run: () => root.sh("systemctl suspend")
        },
        {
            id: "logout",
            name: "Log out",
            subtitle: "",
            icon: "logout",
            confirm: true,
            run: () => root.sh("hyprctl dispatch exit")
        },
        {
            id: "reboot",
            name: "Restart",
            subtitle: "",
            icon: "restart_alt",
            confirm: true,
            run: () => root.sh("systemctl reboot")
        },
        {
            id: "poweroff",
            name: "Shut down",
            subtitle: "",
            icon: "power_settings_new",
            confirm: true,
            run: () => root.sh("systemctl poweroff")
        }
    ].map(c => Object.assign({
                image: ""
            }, c))

    readonly property var results: {
        if (wallMode)
        return wallResults;
        if (schemeMode)
        return schemeResults;
        if (commandMode)
        return rank(commands, c => [c.name, c.subtitle]);
        const pool = apps.filter(inCategory);
        if (search === "") {
            const ids = root.recent;
            const seen = pool.filter(e => ids.includes(e.id)).sort((a, b) => ids.indexOf(a.id) - ids.indexOf(b.id));
            return seen.concat(pool.filter(e => !ids.includes(e.id))).map(fromApp);
        }
        return rank(pool, e => [e.name, e.genericName, ...e.keywords]).map(fromApp);
    }

    function scoreFor(q, text) {
        const t = (text ?? "").toLowerCase();
        if (!t || !q)
        return 0;
        if (t.startsWith(q))
        return 4;
        if (t.split(/[\s\-_.]/).some(w => w.startsWith(q)))
        return 3;
        if (t.includes(q))
        return 2;
        let i = 0;
        for (const ch of t)
        if (ch === q[i])
        i++;
        return i === q.length ? 1 : 0;
    }
    function score(text) {
        return scoreFor(search, text);
    }
    function rank(items, fields) {
        if (search === "")
        return items;
        return items.map((item, i) => ({
                    item,
                    i,
                    s: Math.max(...fields(item).map(f => score(f)))
        })).filter(r => r.s > 0).sort((a, b) => b.s - a.s || a.i - b.i).map(r => r.item);
    }

    function activate(item) {
        if (!item)
        return;
        item.run();
        if (!item.keep)
        root.launched();
    }

    function remember(id) {
        recent = [id, ...recent.filter(r => r !== id)];
        Quickshell.execDetached([cli, "db", "recent-add", id]);
    }
    function cycleCategory(d) {
        const i = categories.findIndex(c => c.key === category);
        category = categories[(i + d + categories.length) % categories.length].key;
    }

    property string pendingQuery: ""
    function reset() {
        query = pendingQuery;
        category = "all";

        Qt.callLater(() => root.pendingQuery = "");
    }

    readonly property string cli: Quickshell.shellDir + "/cli/target/release/najm"
    property var recent: []
    function loadRecent() {
        if (!recentReader.running)
        recentReader.running = true;
    }
    Component.onCompleted: loadRecent()
    Process {
        id: recentReader
        command: [root.cli, "db", "recent-list", "--limit", "24"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    root.recent = JSON.parse(text).map(r => r.id);
                } catch (e) {}
            }
        }
    }
}
