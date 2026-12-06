pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.Notifications
import "../theme"

Singleton {
    id: root

    readonly property string cli: Quickshell.shellDir + "/cli/target/release/najm"
    readonly property var cfg: Config.notifs

    property var list: []
    property var popups: []
    readonly property int unread: list.filter(e => !e.read).length

    readonly property bool dnd: cfg.dnd && (cfg.dndUntil <= 0 || now < cfg.dndUntil)
    readonly property string dndLabel: !dnd ? "" : cfg.dndUntil <= 0 ? "until you turn it off" : "until " + Qt.formatDateTime(new Date(
            cfg.dndUntil),
        Qt.locale(
        ).timeFormat(
            Locale.ShortFormat))
    function quietFor(ms) {
        cfg.dndUntil = Date.now() + ms;
        cfg.dnd = true;
    }
    function quietUntil(t) {
        cfg.dndUntil = t;
        cfg.dnd = true;
    }
    function quietOn() {
        cfg.dndUntil = 0;
        cfg.dnd = true;
    }
    function quietOff() {
        cfg.dnd = false;
        cfg.dndUntil = 0;
    }
    function morning() {
        const d = new Date();
        d.setHours(8, 0, 0, 0);
        if (d.getTime() <= Date.now())
        d.setDate(d.getDate() + 1);
        return d.getTime();
    }
    function laterToday() {
        return Date.now() + 3 * 3600000;
    }

    property real now: Date.now()
    Timer {
        interval: 30000
        repeat: true
        running: root.cfg.dnd && root.cfg.dndUntil > 0 || root.snoozed.length > 0
        onTriggered: {
            root.now = Date.now();
            if (root.cfg.dnd && root.cfg.dndUntil > 0 && root.now >= root.cfg.dndUntil)
            root.quietOff();
            root.wake();
        }
    }

    property var snoozed: []
    function snooze(key, until) {
        const e = find(key);
        if (!e)
        return;
        list = list.filter(x => x.key !== key);
        unpop(key);
        snoozed = snoozed.concat([Object.assign({}, e, {
                        until: until
        })]);
    }
    function unsnooze(key) {
        const e = snoozed.find(x => x.key === key);
        if (!e)
        return;
        snoozed = snoozed.filter(x => x.key !== key);
        const back = Object.assign({}, e, {
                read: false,
                time: Math.floor(Date.now() / 1000)
        });
        delete back.until;
        list = [back].concat(list);
        if (!dnd) {
            popups = [back.key].concat(popups).slice(0, Math.max(1, cfg.maxPopups));
            root.popped(back);
        }
    }
    function wake() {
        for (const e of snoozed)
        if (e.until <= Date.now())
        unsnooze(e.key);
    }

    function names(list, n) {
        const u = list.filter(x => x);
        if (u.length <= n)
        return u.join(", ");
        return u.slice(0, n).join(", ") + " and " + (u.length - n) + " other" + (u.length - n > 1 ? "s" : "");
    }
    function dismissAll(keys) {
        for (const k of keys)
        dismiss(k);
    }
    readonly property var apps: {
        const m = {};
        for (const e of list)
        m[e.app] = (m[e.app] ?? 0) + 1;
        return Object.keys(m).sort((a, b) => m[b] - m[a]).map(a => ({
                    app: a,
                    count: m[a]
        }));
    }
    signal popped(var entry)
    signal centreRequested

    function toggleDnd() {
        dnd ? quietOff() : quietOn();
    }
    function isMuted(app) {
        return (cfg.muted ?? []).includes(app);
    }
    function toggleMute(app) {
        const m = (cfg.muted ?? []).slice();
        const i = m.indexOf(app);
        i >= 0 ? m.splice(i, 1) : m.push(app);
        cfg.muted = m;
    }

    NotificationServer {
        keepOnReload: true
        actionsSupported: true
        actionIconsSupported: false
        bodyMarkupSupported: true
        bodyHyperlinksSupported: true
        imageSupported: true
        inlineReplySupported: true
        persistenceSupported: true
        onNotification: n => root.add(n)
    }

    property int seq: 0
    function add(n) {
        n.tracked = true;
        const e = {
            key: "n" + (++seq),
            hid: -1,
            n: n,
            app: n.appName || n.desktopEntry || "Unknown",
            appIcon: n.appIcon || n.desktopEntry || "",
            image: n.image || "",
            summary: n.summary || "",
            body: n.body || "",
            time: Math.floor(Date.now() / 1000),
            urgency: n.urgency === NotificationUrgency.Critical ? 2 : n.urgency === NotificationUrgency.Low ? 0 : 1,
            actions: (n.actions ?? []).map(a => ({
                        id: a.identifier,
                        text: a.text
            })),
            reply: !!n.hasInlineReply,
            replyHint: n.inlineReplyPlaceholder || "Reply",
            timeout: n.expireTimeout,
            read: false
        };

        const old = list.findIndex(x => x.n && x.n !== n && x.n.id === n.id && x.app === e.app);
        const next = list.slice();
        if (old >= 0) {
            e.key = next[old].key;
            e.hid = next[old].hid;
            next.splice(old, 1);
        }
        next.unshift(e);
        list = next;
        n.closed.connect(() => root.gone(e.key));
        if (cfg.history && !n.transient)
        save(e);
        if ((!dnd || e.urgency === 2) && !isMuted(e.app)) {
            popups = [e.key].concat(popups.filter(k => k !== e.key)).slice(0, Math.max(1, cfg.maxPopups));
            root.popped(e);
        }
    }

    function find(key) {
        return list.find(e => e.key === key) ?? null;
    }
    function patch(key, f) {
        list = list.map(e => e.key === key ? Object.assign({}, e, f) : e);
    }

    function gone(key) {
        unpop(key);
        const e = find(key);
        if (!e)
        return;
        if (cfg.history && e.hid >= 0)
        patch(key, {
                n: null,
                actions: [],
                reply: false
        });
        else
        list = list.filter(x => x.key !== key);
    }
    function unpop(key) {
        popups = popups.filter(k => k !== key);
    }

    function dismiss(key) {
        const e = find(key);
        if (!e)
        return;
        list = list.filter(x => x.key !== key);
        unpop(key);
        if (e.hid >= 0)
        run(["notif", "rm", String(e.hid)]);
        e.n?.dismiss();
    }
    function invoke(key, id) {
        const e = find(key);
        const a = e?.n?.actions?.find(x => x.identifier === id);
        if (a)
        a.invoke();
        if (e && !e.n?.resident)
        dismiss(key);
    }

    function view(key) {
        const e = find(key);
        if (!e)
        return;
        if (e.n?.actions?.some(a => a.identifier === "default")) {
            invoke(key, "default");
            return;
        }
        Hypr.dispatch(`hl.dsp.focus({ window = "class:(?i).*${e.app.replace(/[^\w-]/g, "")}.*" })`, `focuswindow class:(?i).*${e.app.replace(
        /[^\w-]/g, "")}.*`);
        markRead(key);
        unpop(key);
    }
    function reply(key, text) {
        const e = find(key);
        if (!e?.n || !text)
        return;
        e.n.sendInlineReply(text);
        if (!e.n.resident)
        dismiss(key);
    }
    function copy(key) {
        const e = find(key);
        if (e)
        Quickshell.execDetached(["wl-copy", "--", plain(e.summary + (e.body ? "\n" + e.body : ""))]);
    }
    function markRead(key) {
        const e = find(key);
        if (!e || e.read)
        return;
        patch(key, {
                read: true
        });
        if (e.hid >= 0)
        run(["notif", "read", String(e.hid)]);
    }
    function readAll() {
        if (!unread)
        return;
        list = list.map(e => e.read ? e : Object.assign({}, e, {
                    read: true
        }));
        run(["notif", "read", "all"]);
    }
    function clear(app) {
        for (const e of list)
        if (!app || e.app === app)
        e.n?.dismiss();
        list = app ? list.filter(e => e.app !== app) : [];
        popups = popups.filter(k => list.some(e => e.key === k));
        run(["notif", "clear"].concat(app ? ["--app", app] : []));
    }
    function plain(t) {
        return (t ?? "").replace(/<[^>]*>/g, "").replace(/&amp;/g, "&").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, '"');
    }
    function ago(t) {
        const s = Math.max(0, Math.floor(Date.now() / 1000) - t);
        return s < 60 ? "now" : s < 3600 ? Math.floor(s / 60) + "m" : s < 86400 ? Math.floor(s / 3600) + "h" : Math.floor(s / 86400) + "d";
    }

    property int shownBy: 0
    property int tick: 0
    Timer {
        interval: 30000
        repeat: true
        running: root.shownBy > 0
        onTriggered: root.tick++
    }

    function run(args) {
        Quickshell.execDetached([cli].concat(args));
    }
    function save(e) {
        const p = Qt.createQmlObject('import Quickshell.Io; Process {}', root);
        const img = e.image.startsWith("/") || e.image.startsWith("file://") ? e.image.replace("file://", "") : "";
        p.command = ["sh", "-c", 'printf %s "$1" | "$2" notif add', "sh", JSON.stringify({
                    app: e.app,
                    summary: e.summary,
                    body: e.body,
                    icon: e.appIcon,
                    image: img,
                    urgency: e.urgency
            }), cli];
        p.stdout = Qt.createQmlObject('import Quickshell.Io; StdioCollector {}', p);
        p.stdout.streamFinished.connect(() => {
                const id = parseInt(p.stdout.text);
                if (!isNaN(id)) {
                    const x = root.find(e.key);
                    if (x)
                    root.patch(e.key, {
                            hid: id
                    });
                }
                p.destroy();
        });
        p.running = true;
    }

    Process {
        running: true
        command: [root.cli, "notif", "list", "--limit", "200"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const old = JSON.parse(text).map(h => ({
                                key: "h" + h.hid,
                                hid: h.hid,
                                n: null,
                                app: h.app,
                                appIcon: h.icon,
                                image: h.image,
                                summary: h.summary,
                                body: h.body,
                                time: h.time,
                                urgency: h.urgency,
                                actions: [],
                                reply: false,
                                read: h.read
                    }));
                    root.list = root.list.concat(old.filter(o => !root.list.some(e => e.hid === o.hid)));
                } catch (e) {}
            }
        }
    }

    IpcHandler {
        target: "notifs"
        function toggle(): void {
            root.centreRequested();
        }
        function dnd(): void {
            root.toggleDnd();
        }
        function clear(): void {
            root.clear("");
        }
        function count(): int {
            return root.unread;
        }
    }
}
