import QtQuick
import "components"
import "modules"
import "modules/notifs"
import "modules/clip"
import "modules/emoji"
import "theme"

Item {
    id: root

    property alias bar: bar
    property alias drawer: drawer
    property alias launcher: launcher
    property alias quick: quick
    property alias toasts: toasts
    property alias winMenu: winMenu
    property alias sheet: sheet
    property alias clipBoard: clipBoard
    property alias emoji: emoji
    property alias osd: osd
    // This screen is the one panels and pop-ups go to (see Bus.screen)
    property bool here: true

    readonly property int t: Theme.frame.size
    readonly property string style: Theme.bar.style
    readonly property int h: Theme.bar.height
    readonly property int r: Theme.bar.radius

    function section(item, x, y, m) {
        if (!item || !item.visible || item.width <= 0)
            return null;
        if (style === "band")
            return null;

        const rr = style === "pills" ? h / 2 : r;
        const o = {
            x: x,
            y: y,
            w: item.width,
            h: item.height,
            radius: rr,
            m: m,
            tl: item.joinLeft ? 0 : rr,
            bl: item.joinLeft ? 0 : rr,
            tr: item.joinRight ? 0 : rr,
            br: item.joinRight ? 0 : rr
        };

        if (item.joinLeft) {
            o.x -= 1;
            o.w += 1;
        }
        if (item.joinRight)
            o.w += 1;
        if (style === "pills")
            o.melt = false;
        return o;
    }

    function hang(secs, i, pan) {
        const sec = secs[i];
        if (!sec || !pan)
            return pan;

        if (pan.y > sec.y + sec.h + 14 || pan.y + pan.h < sec.y + sec.h)
            return pan;
        const p = Object.assign({}, pan);
        const rad = p.radius ?? 0;
        p.bl = p.bl ?? rad;
        p.br = p.br ?? rad;

        const under = x => secs.slice(0, 3).some(q => q && x >= q.x - 1 && x <= q.x + q.w + 1 && Math.abs(q.y + q.h - pan.y) < 16);
        p.tl = under(p.x) ? 0 : rad;
        p.tr = under(p.x + p.w) ? 0 : rad;

        p.y -= 1;
        p.h += 1;
        return p;
    }

    readonly property bool morph: Config.bar.panels === "morph"

    function grow(sec, pan) {
        const base = sec.y + sec.h;
        const shown = Math.max(0, Math.min(pan.h, pan.y + pan.h - base));
        if (shown <= 0.5)
            return null;
        const t = shown / pan.h;
        const e = 1 - Math.pow(1 - Math.min(1, t * 1.25), 3);
        const lerp = (a, b) => a + (b - a) * e;
        const x0 = lerp(sec.x, Math.min(sec.x, pan.x));
        const x1 = lerp(sec.x + sec.w, Math.max(sec.x + sec.w, pan.x + pan.w));
        const h = sec.h + shown;
        const R = Math.min(lerp(sec.radius, pan.radius ?? 26), (x1 - x0) / 2, h / 2);
        const o = Object.assign({}, sec, {
                                    x: x0,
                                    w: x1 - x0,
                                    h: h,
                                    radius: R,
                                    m: t > 0.5 ? pan.m : sec.m
                                });
        o.tl = x0 < sec.x - 0.5 || sec.tl > 0 ? Math.min(R, Math.max(sec.tl, lerp(sec.tl, R))) : 0;
        o.tr = x1 > sec.x + sec.w + 0.5 || sec.tr > 0 ? Math.min(R, Math.max(sec.tr, lerp(sec.tr, R))) : 0;
        o.bl = R;
        o.br = R;
        return o;
    }

    function islandOf(panel) {
        if (panel === quick)
            return quick.clockPage ? 1 : 2;
        if (panel === winMenu)
            return 0;
        if (panel === toasts)
            return Config.notifs.popupAt === "left" ? 0 : Config.notifs.popupAt === "right" ? 2 : 1;
        if (panel === sheet)
            return sheetIsland;
        return -1;
    }
    property vector4d attachOut: Qt.vector4d(0, 0, 0, 0)
    readonly property vector4d attach: (shapes, attachOut)

    readonly property real sheetX0: width - t - sheet.w
    readonly property int sheetIsland: {
        if (style !== "islands")
            return -1;
        const items = [bar.leftItem, bar.centerItem, bar.rightItem];
        for (let i = 2; i >= 0; i--) {
            const it = items[i];
            if (it && it.visible && it.x + it.width > sheetX0 && it.x < width - t)
                return i;
        }
        return -1;
    }
    readonly property bool sheetUnderIsland: {
        const items = [bar.leftItem, bar.centerItem, bar.rightItem];
        return items.some(it => it && it.visible && it.x + it.width > sheetX0 && it.x < width - t);
    }
    readonly property var shapes: {
        const secs = [root.section(bar.leftItem, bar.leftItem.x, bar.leftItem.y), root.section(bar.centerItem, bar.centerItem.x,
                                                                                               bar.centerItem.y), root.section(bar.rightItem,
                                                                                                                               bar.rightItem.x,
                                                                                                                               bar.rightItem.y)];

        const p6item = sheet.shape ? sheet : toasts, p7item = clipBoard.shape ? clipBoard : emoji.shape ? emoji : winMenu;
        const pans = {
            5: [quick, root.moved(quick.shape, quick)],
            6: [p6item, root.moved(sheet.shape ?? toasts.shape, p6item)],
            7: [p7item, root.moved(clipBoard.shape ?? emoji.shape ?? winMenu.shape, p7item)]
        };
        const out = [secs[0], secs[1], secs[2], root.moved(drawer.shape, drawer), launcher.shape ? root.moved(launcher.shape, launcher) : root.moved(osd.shape, osd), null, null, null];
        const hung = [0, 0, 0];
        for (const slot of [5, 6, 7]) {
            const [item, shape] = pans[slot];
            const i = root.islandOf(item);
            if (i >= 0 && shape && out[i] && root.morph) {
                const g = root.grow(secs[i], shape);
                if (g && (!out[i].grown || g.h > out[i].h))
                    out[i] = Object.assign(g, {
                                               grown: true
                                           });
                out[slot] = null;
            } else if (i >= 0 && shape && out[i]) {
                out[slot] = root.hang(out, i, shape);
                hung[slot - 5] = 1;
            } else
                out[slot] = shape;
        }
        attachOut = Qt.vector4d(hung[0], hung[1], hung[2], 0);
        return out;
    }
    function moved(shape, item) {
        return shape ? Object.assign({}, shape, {
                                         x: item.x + shape.x,
                                         y: item.y + shape.y
                                     }) : null;
    }

    LiquidSurface {
        anchors.fill: parent
        shadow: Config.bar.shadow
        frame: Qt.vector4d(root.t, root.style === "band" ? root.t + root.h : root.t, root.t, root.t)
        shapes: root.shapes
        attach: root.attach
    }

    Bar {
        id: bar
        anchors {
            left: parent.left
            right: parent.right
            top: parent.top
        }
    }

    QuickDrawer {
        id: quick
        anchors.fill: parent
        island: bar.rightItem
        center: bar.centerItem
    }

    ToastDrawer {
        id: toasts
        anchors.fill: parent
        leftIsland: bar.leftItem
        centerIsland: bar.centerItem
        rightIsland: bar.rightItem

        blocked: !root.here || sheet.panelItem.visible || (quick.shown && quick.clockPage && Config.notifs.popupAt === "clock") || (winMenu.shown
                                                                                                                            && Config.notifs.popupAt
                                                                                                                            === "left") || (
                     quick.shown && quick.page !== "wall" && Config.notifs.popupAt === "right")
    }

    NotifSheet {
        id: sheet
        anchors.fill: parent
        sheetTop: root.style === "band" ? root.t + root.h : root.sheetIsland >= 0 ? bar.y + Theme.bar.lift + root.t + root.h :
                                                                                    root.sheetUnderIsland ? Theme.reserveTop + 6 : root.t
    }

    ClipBoard {
        id: clipBoard
        anchors.fill: parent
        here: root.here
    }

    EmojiPicker {
        id: emoji
        anchors.fill: parent
        here: root.here
    }

    Osd {
        id: osd
        anchors.fill: parent
        blocked: !root.here || launcher.shown || (Config.osd.position !== "right" && (clipBoard.shown || emoji.shown))
    }

    WindowMenu {
        id: winMenu
        anchors.fill: parent
        island: bar.leftItem
    }

    MediaDrawer {
        id: drawer
        x: 0
        y: (root.height - height) / 2
    }

    LauncherDrawer {
        id: launcher
        anchors.fill: parent
    }
}
