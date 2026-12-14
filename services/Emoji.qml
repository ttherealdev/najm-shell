pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

// Emoji and GIF picker. Emoji data: emojibase (MIT), trimmed into assets/emoji/emoji.json.
// GIFs: Klipy (Tenor-compatible API) or GIPHY, with the user's own free key.
Singleton {
    id: root
    readonly property var cfg: Config.emoji
    readonly property string cli: Quickshell.shellDir + "/cli/target/release/najm"

    property bool open: false
    property string tab: "emoji"     // emoji | gif
    property string query: ""
    onOpenChanged: if (open && !Plugins.on("emoji"))
                       open = false;
                   else if (open) {
                       rescan();
                       query = "";
                       current = 0;
                       if (tab === "gif")
                           gifSearch(true);
                   }

    // ── Emoji data ─────────────────────────────────────────────────────
    property var groups: []
    property var all: []
    readonly property bool loaded: all.length > 0
    FileView {
        path: Quickshell.shellDir + "/assets/emoji/emoji.json"
        onLoaded: {
            try {
                const d = JSON.parse(text());
                root.groups = d.groups;
                // keep the search text in one lowercase field
                root.all = d.list.map((e, i) => Object.assign(e, {
                                                                  i: i,
                                                                  k: (e.n + " " + (e.t ?? "")).toLowerCase()
                                                              }));
            } catch (e) {
                console.warn("emoji data:", e);
            }
        }
    }
    readonly property var sections: [
        {
            key: "recent",
            name: "Recent",
            icon: "schedule",
            g: -1
        },
        {
            key: "smileys",
            name: "Smileys",
            icon: "sentiment_satisfied",
            g: 0
        },
        {
            key: "people",
            name: "People",
            icon: "waving_hand",
            g: 1
        },
        {
            key: "nature",
            name: "Animals & nature",
            icon: "pets",
            g: 3
        },
        {
            key: "food",
            name: "Food & drink",
            icon: "restaurant",
            g: 4
        },
        {
            key: "travel",
            name: "Travel & places",
            icon: "flight",
            g: 5
        },
        {
            key: "activities",
            name: "Activities",
            icon: "sports_soccer",
            g: 6
        },
        {
            key: "objects",
            name: "Objects",
            icon: "lightbulb",
            g: 7
        },
        {
            key: "symbols",
            name: "Symbols",
            icon: "emoji_symbols",
            g: 8
        },
        {
            key: "flags",
            name: "Flags",
            icon: "flag",
            g: 9
        }
    ]

    // With a skin tone chosen, show and copy the toned version
    function glyph(e) {
        return e && cfg.skin > 0 && e.s ? e.s[cfg.skin - 1] : e ? e.e : "";
    }
    readonly property var recentList: (cfg.recent ?? []).map(c => all.find(e => e.e === c)).filter(e => e)

    function score(q, e) {
        const n = e.n.toLowerCase();
        if (n === q)
            return 6;
        if (n.startsWith(q))
            return 5;
        if (n.split(/[\s:-]+/).some(w => w.startsWith(q)))
            return 4;
        if ((" " + e.k).includes(" " + q))
            return 3;
        if (e.k.includes(q))
            return 2;
        return 0;
    }
    // Every word has to match; ":smile" works like a shortcode
    function find(text, limit) {
        const words = text.toLowerCase().replace(/^:|:$/g, "").split(/\s+/).filter(w => w);
        if (!words.length)
            return [];
        const out = [];
        for (const e of all) {
            let s = 0;
            for (const w of words) {
                const v = score(w, e);
                if (!v) {
                    s = 0;
                    break;
                }
                s += v;
            }
            if (s > 0)
                out.push({
                             e,
                             s
                         });
        }
        out.sort((a, b) => b.s - a.s || a.e.i - b.e.i);
        return out.slice(0, limit ?? 400).map(r => r.e);
    }

    // The grid, as rows for a ListView: { head } or { items: [emoji…], start }
    property int columns: 11
    readonly property var flat: {
        if (!loaded)
            return [];
        const q = query.trim();
        if (q !== "")
            return find(q);
        let out = recentList.slice(0, columns * 2);
        for (const s of sections)
            if (s.g >= 0)
                out = out.concat(all.filter(e => e.g === s.g));
        return out;
    }
    readonly property var rows: {
        const out = [];
        const q = query.trim();
        let n = 0;
        const push = (title, key, list) => {
            if (!list.length)
                return;
            out.push({
                         head: title,
                         key: key
                     });
            for (let i = 0; i < list.length; i += columns) {
                out.push({
                             items: list.slice(i, i + columns),
                             start: n + i,
                             key: key
                         });
            }
            n += list.length;
        };
        if (q !== "")
            push(flat.length ? flat.length + " found" : "", "results", flat);
        else if (loaded) {
            push("Recent", "recent", recentList.slice(0, columns * 2));
            for (const s of sections)
                if (s.g >= 0)
                    push(s.name, s.key, all.filter(e => e.g === s.g));
        }
        return out;
    }
    readonly property int count: flat.length
    property int current: 0
    onQueryChanged: {
        current = 0;
        if (tab === "gif")
            gifSoon.restart();
    }
    readonly property var focused: flat[current] ?? null
    function move(dx, dy) {
        if (!count)
            return;
        // dy walks rows of the grid, keeping the column
        if (dy !== 0) {
            const r = rowOf(current), col = current - rows[r].start;
            let t = r;
            do
                t += dy;
            while (t >= 0 && t < rows.length && !rows[t].items)
            if (t < 0 || t >= rows.length)
                return;
            current = rows[t].start + Math.min(col, rows[t].items.length - 1);
        } else
            current = Math.max(0, Math.min(count - 1, current + dx));
    }
    function rowOf(i) {
        for (let r = 0; r < rows.length; r++)
            if (rows[r].items && i >= rows[r].start && i < rows[r].start + rows[r].items.length)
                return r;
        return 0;
    }
    function firstOf(key) {
        const r = rows.find(x => x.items && x.key === key);
        return r ? r.start : -1;
    }

    // ── Copy, and remember ────────────────────────────────────────────
    function copyText(t) {
        Quickshell.execDetached(["wl-copy", "--", t]);
    }
    function pick(e, keep) {
        if (!e)
            return;
        const g = glyph(e);
        copyText(g);
        const r = [e.e].concat((cfg.recent ?? []).filter(x => x !== e.e)).slice(0, 36);
        cfg.recent = r;
        if (!keep)
            done();
    }
    function done() {
        open = false;
        if (cfg.paste)
            pasteSoon.restart();
    }
    // Optional: paste into the window that had focus (Ctrl+V through ydotool)
    Timer {
        id: pasteSoon
        interval: 220
        onTriggered: Quickshell.execDetached(["ydotool", "key", "29:1", "47:1", "47:0", "29:0"])
    }

    // ── Emoji fonts ───────────────────────────────────────────────────
    property var fonts: []
    readonly property string font: cfg.font !== "" && fonts.includes(cfg.font) ? cfg.font : fonts.includes("Noto Color Emoji")
                                                                                     ? "Noto Color Emoji" : (fonts[0] ?? "Noto Color Emoji")
    function styleName(f) {
        const names = {
            "Noto Color Emoji": "Google",
            "Twitter Color Emoji": "Twemoji",
            "Apple Color Emoji": "WhatsApp",
            "OpenMoji Color": "OpenMoji",
            "Blobmoji": "Blobs",
            "SerenityOS Emoji": "Pixel"
        };
        return names[f] ?? f.replace(/ Color Emoji| Emoji| Color/g, "");
    }
    // Installed emoji fonts; looked up again when the picker or its settings open (new fonts after a rebuild)
    function rescan() {
        if (!fontLister.running)
            fontLister.running = true;
    }
    Process {
        id: fontLister
        running: true
        command: ["sh", "-c", "fc-cache >/dev/null 2>&1; fc-list :charset=1f600 family | sort -u"]
        stdout: StdioCollector {
            onStreamFinished: {
                const names = text.split("\n").map(l => l.split(",")[0].trim()).filter(l => /emoji|moji/i.test(l));
                // Noto first, then the rest by name
                root.fonts = names.sort((x, y) => (x === "Noto Color Emoji" ? -1 : y === "Noto Color Emoji" ? 1 : x.localeCompare(y)));
            }
        }
    }
    // Qt asks fontconfig for emoji that Inter lacks; without this rule it gets DejaVu's old black-and-white ones.
    readonly property string fontconf: `<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
<!-- Written by najm (Settings › Launcher, emoji & player › Emoji & GIFs) -->
<fontconfig>
  <match target="pattern">
    <test qual="any" name="family"><string>Inter</string></test>
    <edit name="family" mode="append" binding="strong"><string>${font}</string></edit>
  </match>
  <alias binding="strong">
    <family>emoji</family>
    <prefer><family>${font}</family></prefer>
  </alias>
</fontconfig>
`
    FileView {
        id: fontFile
        path: Quickshell.env("HOME") + "/.config/fontconfig/conf.d/60-najm-emoji.conf"
        onLoaded: root.fontText = text()
        onLoadFailed: root.fontText = ""
    }
    property string fontText: "?"
    // Write it once the installed fonts are known and it differs
    readonly property bool fontStale: fonts.length > 0 && fontText !== "?" && fontText !== fontconf
    onFontStaleChanged: if (fontStale)
                            writeFont.restart()
    Timer {
        id: writeFont
        interval: 300
        onTriggered: {
            Quickshell.execDetached(["sh", "-c", 'mkdir -p "$(dirname "$1")" && printf "%s" "$2" > "$1"', "sh", fontFile.path,
                                     root.fontconf]);
            root.fontText = root.fontconf;
            root.fontRestart = true;
        }
    }
    // The shell reads fonts at start, so a new style shows in the rest of najm after a restart
    property bool fontRestart: false

    // ── GIFs ─────────────────────────────────────────────────────────
    readonly property string provider: cfg.gifProvider
    readonly property string key: provider === "giphy" ? cfg.giphyKey : cfg.klipyKey
    readonly property bool gifReady: key.trim() !== ""
    property var gifs: []
    property bool gifLoading: false
    property string gifError: ""
    property string gifNext: ""
    property int gifCurrent: 0
    readonly property var gifFocused: gifs[gifCurrent] ?? null
    property int gifToken: 0

    onTabChanged: if (open && tab === "gif" && gifs.length === 0)
                      gifSearch(true)
    Timer {
        id: gifSoon
        interval: 380
        onTriggered: root.gifSearch(true)
    }

    function gifUrl(fresh) {
        const q = encodeURIComponent(query.trim());
        const k = encodeURIComponent(key.trim());
        if (provider === "giphy") {
            const off = fresh ? 0 : gifs.length;
            return query.trim() === "" ? `https://api.giphy.com/v1/gifs/trending?api_key=${k}&limit=36&offset=${off}&rating=${cfg.rating}`
                                       : `https://api.giphy.com/v1/gifs/search?api_key=${k}&q=${q}&limit=36&offset=${off}&rating=${cfg.rating}`;
        }
        const pos = !fresh && gifNext ? "&pos=" + encodeURIComponent(gifNext) : "";
        const filter = cfg.rating === "g" ? "high" : cfg.rating === "pg" ? "medium" : cfg.rating === "r" ? "off" : "low";
        return (query.trim() === "" ? `https://api.klipy.com/v2/featured?key=${k}` : `https://api.klipy.com/v2/search?q=${q}&key=${k}`)
                + `&limit=36&media_filter=tinygif,gif,nanogif,mp4&contentfilter=${filter}` + pos;
    }
    // Both shapes boil down to { id, title, thumb, url, w, h }
    function parse(j) {
        if (provider === "giphy")
            return {
                list: (j.data ?? []).map(g => ({
                                                   id: g.id,
                                                   title: g.title || "GIF",
                                                   thumb: g.images?.fixed_width_downsampled?.url || g.images?.fixed_width?.url || "",
                                                   url: g.images?.original?.url || g.images?.downsized?.url || "",
                                                   mp4: g.images?.original?.mp4 || g.images?.downsized_small?.mp4 || "",
                                                   w: +(g.images?.fixed_width?.width || 200),
                                                   h: +(g.images?.fixed_width?.height || 150)
                                               })),
                next: ""
            };
        return {
            list: (j.results ?? []).map(r => {
                                            const m = r.media_formats ?? {};
                                            const t = m.tinygif ?? m.nanogif ?? m.gif ?? {};
                                            const d = t.dims ?? [200, 150];
                                            return {
                                                id: r.id,
                                                title: r.content_description || r.title || "GIF",
                                                thumb: t.url || "",
                                                url: (m.gif ?? t).url || "",
                                                mp4: (m.mp4 ?? m.tinymp4 ?? {}).url || "",
                                                w: +d[0] || 200,
                                                h: +d[1] || 150
                                            };
                                        }),
            next: j.next ?? ""
        };
    }
    function gifSearch(fresh) {
        if (!gifReady) {
            gifs = [];
            gifError = "";
            return;
        }
        if (!fresh && (gifLoading || (provider !== "giphy" && !gifNext)))
            return;
        const token = ++gifToken;
        gifLoading = true;
        gifError = "";
        const x = new XMLHttpRequest();
        x.onreadystatechange = () => {
            if (x.readyState !== XMLHttpRequest.DONE || token !== root.gifToken)
                return;
            root.gifLoading = false;
            if (x.status !== 200) {
                root.gifError = x.status === 401 || x.status === 403 ? "The API key was refused" : x.status === 429 ?
                                                                           "Too many searches this hour (the free key's limit)" : x.status
                                                                           === 0 ? "No connection" : "The GIF service answered " + x.status;
                return;
            }
            try {
                const p = root.parse(JSON.parse(x.responseText));
                const list = p.list.filter(g => g.thumb && g.url);
                root.gifs = fresh ? list : root.gifs.concat(list.filter(g => !root.gifs.some(o => o.id === g.id)));
                root.gifNext = p.next;
                if (fresh)
                    root.gifCurrent = 0;
            } catch (e) {
                root.gifError = "Couldn't read the answer";
            }
        };
        x.open("GET", gifUrl(fresh));
        x.send();
    }
    function gifMore() {
        gifSearch(false);
    }
    // Every way to take a GIF along (najm gif …: cli/src/gif.rs)
    readonly property var gifActions: [
        {
            key: "gif",
            name: "GIF",
            note: "The animation itself, as a file",
            icon: "gif_box"
        },
        {
            key: "link",
            name: "Link",
            note: "Chats turn it into the GIF",
            icon: "link"
        },
        {
            key: "mp4",
            name: "Video",
            note: "MP4: much smaller, plays the same",
            icon: "movie"
        },
        {
            key: "sticker",
            name: "WhatsApp sticker",
            note: "Animated 512 px WebP for WhatsApp’s Create sticker",
            icon: "sticky_note_2"
        },
        {
            key: "still",
            name: "Still sticker",
            note: "First frame as a 512 px WebP sticker",
            icon: "crop_square"
        },
        {
            key: "tg",
            name: "Telegram sticker",
            note: "3 s WebM video sticker, for @Stickers",
            icon: "send"
        },
        {
            key: "save",
            name: "Save",
            note: "Keep it in Pictures › GIFs",
            icon: "download"
        }
    ]
    function actionOf(k) {
        return gifActions.find(a => a.key === k) ?? gifActions[0];
    }
    // The default (Enter / click); "file" is the old name for "gif"
    readonly property string gifDefault: cfg.gifCopy === "file" ? "gif" : (gifActions.some(a => a.key === cfg.gifCopy) ? cfg.gifCopy : "gif")

    property string gifBusy: ""      // id being made
    property string gifDone: ""      // id just copied
    property string gifStatus: ""
    property bool gifFailed: false
    function gifPick(g, keep) {
        gifDo(g, gifDefault, keep);
    }
    function gifDo(g, how, keep) {
        if (!g || gifBusy !== "")
            return;
        const a = actionOf(how);
        if (how === "link") {
            copyText(g.url);
            finish(g, "Link copied", keep);
            return;
        }
        gifBusy = g.id;
        gifFailed = false;
        gifStatus = how === "sticker" ? "Making the sticker…" : how === "tg" ? "Making the Telegram sticker…" : how === "mp4" ?
                                                                                 "Getting the video…" : how === "save" ? "Saving…" :
                                                                                                         "Getting the GIF…";
        maker.keep = keep;
        maker.g = g;
        maker.how = how;
        maker.command = [cli, "gif", how, g.url, "--id", String(g.id), "--mp4", g.mp4 ?? "", "--title", (g.title || "gif").slice(0, 60)];
        maker.running = true;
    }
    function finish(g, text, keep) {
        gifBusy = "";
        gifDone = g.id;
        gifStatus = text;
        doneSoon.keep = keep;
        doneSoon.restart();
    }
    Timer {
        id: doneSoon
        property bool keep: false
        interval: 650
        onTriggered: {
            root.gifDone = "";
            if (!keep && root.open)
                root.done();
            else
                root.gifStatus = "";
        }
    }
    Process {
        id: maker
        property var g
        property string how
        property bool keep
        stdout: StdioCollector {
            id: makerOut
        }
        stderr: StdioCollector {
            id: makerErr
        }
        onExited: code => {
            if (code === 0) {
                const where = makerOut.text.trim().replace(Quickshell.env("HOME"), "~");
                root.finish(g, how === "save" ? "Saved to " + where : how === "sticker" || how === "still" ? "Sticker ready · WhatsApp: 😊 › Stickers › Create, pick it from Pictures › Stickers"
                                                                                                              : how === "tg" ? "Saved and copied: send it to @Stickers" : "Copied, paste it anywhere", keep);
            } else {
                root.gifBusy = "";
                root.gifFailed = true;
                root.gifStatus = (makerErr.text.trim().split("\n").pop() || "That didn't work").replace(/^Error: /, "");
            }
        }
    }

    IpcHandler {
        target: "emoji"
        function toggle(): void {
            root.open = !root.open;
        }
        function open(): void {
            root.open = true;
        }
        function gif(): void {
            root.tab = "gif";
            root.open = true;
        }
        function close(): void {
            root.open = false;
        }
    }
}
