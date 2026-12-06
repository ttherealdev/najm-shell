pragma Singleton
import QtQuick
import Quickshell

Singleton {
    id: root

    property int wanted: 0

    property var lines: []
    property bool synced: false
    property string status: "idle"

    readonly property string key: Media.active ? Media.title + "\u0001" + Media.artist : ""
    property var cache: ({})
    property int generation: 0

    onKeyChanged: refresh()
    onWantedChanged: refresh()

    function indexAt(seconds) {
        if (!synced) return -1
        let lo = 0, hi = lines.length - 1, found = -1
        while (lo <= hi) {
            const mid = (lo + hi) >> 1
            if (lines[mid].time <= seconds) { found = mid; lo = mid + 1 } else hi = mid - 1
        }
        return found
    }

    function apply(result) {
        lines = result.lines
        synced = result.synced
        status = result.status
    }

    function refresh() {
        generation++
        if (wanted <= 0 || key === "") { if (key === "") apply({ lines: [], synced: false, status: "idle" }); return }
        if (cache[key]) { apply(cache[key]); return }

        apply({ lines: [], synced: false, status: "loading" })
        const q = query(Media.title, Media.artist, Media.isBrowser)
        const gen = generation, k = key, len = Media.length
        const params = "track_name=" + encodeURIComponent(q.title) + (q.artist !== "" ? "&artist_name=" + encodeURIComponent(q.artist) : "")
        search(params, gen, list => {
            if (pick(list, len)) return finish(gen, k, list, len)

            search("q=" + encodeURIComponent((q.artist + " " + q.title).trim()), gen, list2 => finish(gen, k, list2, len))
        })
    }

    function search(params, gen, done) {
        const xhr = new XMLHttpRequest()
        xhr.onreadystatechange = () => {
            if (xhr.readyState !== XMLHttpRequest.DONE || gen !== generation) return
            if (xhr.status !== 200) { status = "error"; return }
            try { done(JSON.parse(xhr.responseText)) } catch (e) { status = "error" }
        }
        xhr.open("GET", "https://lrclib.net/api/search?" + params)
        xhr.setRequestHeader("User-Agent", "quickshell-media-drawer")
        xhr.send()
    }

    function finish(gen, k, list, len) {
        if (gen !== generation) return
        const hit = pick(list, len)
        let result
        if (!hit) result = { lines: [], synced: false, status: "none" }
        else if (hit.instrumental) result = { lines: [], synced: false, status: "instrumental" }
        else if (hit.syncedLyrics) result = { lines: parseLrc(hit.syncedLyrics), synced: true, status: "ready" }
        else result = { lines: hit.plainLyrics.split("\n").map(t => ({ time: -1, text: t })), synced: false, status: "ready" }
        cache[k] = result
        apply(result)
    }

    function pick(list, len) {
        if (!Array.isArray(list)) return null
        const usable = list.filter(r => r.syncedLyrics || r.plainLyrics || r.instrumental)
        const close = len > 0 ? usable.filter(r => Math.abs(r.duration - len) <= 20) : usable
        const pool = close.length > 0 ? close : usable.slice(0, 3)
        pool.sort((a, b) => (b.syncedLyrics ? 1 : 0) - (a.syncedLyrics ? 1 : 0)
                         || (len > 0 ? Math.abs(a.duration - len) - Math.abs(b.duration - len) : 0))
        return pool[0] ?? null
    }

    function parseLrc(text) {
        const out = []
        for (const raw of text.split("\n")) {
            const re = /\[(\d+):(\d+(?:\.\d+)?)\]/g
            const words = raw.replace(/\[[^\]]*\]/g, "").trim()
            let m
            while ((m = re.exec(raw)) !== null) out.push({ time: parseInt(m[1]) * 60 + parseFloat(m[2]), text: words })
        }
        return out.sort((a, b) => a.time - b.time)
    }

    function query(title, artist, fromBrowser) {
        const noise = /\s*[\(\[【]([^\)\]】]*?)(official|video|audio|lyrics?|visuali[sz]er|mv|m\/v|hd|hq|4k|remaster(ed)?|explicit|clip|color coded)([^\)\]】]*?)[\)\]】]/gi
        let t = title.replace(noise, "").replace(/\s*[|｜].*$/, "").replace(/\s+(ft|feat)\.?\s.*$/i, "").trim()
        let a = artist.replace(/\s*-\s*Topic$/i, "").replace(/VEVO$/i, "").replace(/\s*official$/i, "").trim()
        if (fromBrowser) {
            const dash = t.match(/^(.+?)\s+[-–—]\s+(.+)$/)
            if (dash) { a = dash[1].trim(); t = dash[2].trim() }
        }
        return { title: t, artist: a }
    }
}
