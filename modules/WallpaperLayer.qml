import QtQuick
import QtMultimedia
import "../components"
import "../services"
import "../theme"

Item {
    id: root

    readonly property string fit: Config.wallpaper.fit

    property int front: 0
    property int back: 1
    property bool same: false
    property bool reverse: false
    property string committed: ""
    property string pathA: ""
    property string pathB: ""
    property int kindNow: 0
    readonly property bool running: anim.running

    readonly property var own: ({
                                    fade: 0,
                                    ripple: 1,
                                    burn: 2,
                                    glitch: 3,
                                    iris: 4,
                                    blinds: 5
                                })
    readonly property var ported: ["bounce", "chromatic-bloom", "circle-crop", "colour-distance", "crazy-parametric", "crosshatch",
        "crosswarp", "directional", "directional-scaled", "directional-wipe", "edge-transition", "fadecolor", "flyeye", "glitch-displace",
        "heat-melt", "ink-splash", "inkwell-drop", "liquid-ripple", "morph", "mosaic-tumble", "overexposure", "parametric-glitch", "perlin",
        "pixelate", "pixelfade-wave", "plasma-flow", "polar-function", "polka-dots-curtain", "puzzle-right", "randomsquares", "smoke",
        "soft-warp-fade", "static-fade", "voronoi-shatter", "wave-warp", "zoom-blur-pull", "skwd-glitch", "skwd-iris",
        "crossfade", "photo-cutout", "crop-relay", "paper-heart", "slat-turn", "sunlit-arcade"]
    property string portedNow: ""
    property var deck: []
    property string lastKind: ""
    function pickKind() {
        let c = Config.wallpaper.transition || "random";
        if (c === "random") {
            // A shuffled deck: every transition plays once before any repeats
            if (deck.length === 0) {
                const all = Object.keys(own).filter(k => k !== "fade").concat(ported);
                for (let i = all.length - 1; i > 0; i--) {
                    const j = Math.floor(Math.random() * (i + 1));
                    [all[i], all[j]] = [all[j], all[i]];
                }
                if (all[0] === lastKind && all.length > 1)
                    all.push(all.shift());
                deck = all;
            }
            c = deck[0];
            deck = deck.slice(1);
        }
        lastKind = c;
        console.info("najm wallpaper transition:", c);
        if (own[c] !== undefined) {
            portedNow = "";
            return own[c];
        }
        portedNow = c;
        if (c === "mosaic-tumble")
            thumbs.shuffle();
        return 9;
    }

    function show(p) {
        if (!p)
            return;
        waitReady.stop();
        cut();
        if (front === 0 && p === pathA || front === 1 && p === pathB)
            return;
        reverse = false;
        if (Wallpaper.preview === "")
            committed = p;
        back = front === 0 ? 1 : 0;
        if (back === 1)
            pathB = p;
        else
            pathA = p;
        const fancy = Wallpaper.preview === "" && Config.wallpaper.transition !== "fade";
        portedNow = "";
        kindNow = fancy ? pickKind() : 0;
        same = false;
        anim.duration = fancy ? Math.max(300, Config.wallpaper.transitionMs) : 420;
        anim.restart();
    }
    function flourish() {
        if (Config.wallpaper.transition === "fade")
            return;
        const old = committed, now = Wallpaper.path;
        committed = now;
        cut();
        portedNow = "";
        kindNow = pickKind();
        anim.duration = Math.max(300, Config.wallpaper.transitionMs);
        if (!old || old === now) {
            same = true;
            reverse = false;
            back = front;
            anim.restart();
            return;
        }
        same = false;
        reverse = true;
        back = front === 0 ? 1 : 0;
        if (back === 1)
            pathB = old;
        else
            pathA = old;
        waitReady.tries = 0;
        waitReady.restart();
    }
    Timer {
        id: waitReady
        property int tries: 0
        interval: 40
        repeat: true
        onTriggered: {
            tries++;
            const slot = root.back === 0 ? slotA : slotB;
            if (slot.ready || tries > 30) {
                stop();
                anim.restart();
            }
        }
    }
    Component.onCompleted: {
        committed = Wallpaper.path;
        pathA = Wallpaper.shown;
        front = 0;
    }
    Connections {
        target: Wallpaper
        function onShownChanged() {
            root.show(Wallpaper.shown);
        }
        function onFlourish() {
            root.flourish();
        }
    }

    property real t: 0
    NumberAnimation {
        id: anim
        target: root
        property: "t"
        from: 0
        to: 1
        easing.type: root.kindNow === 0 ? Easing.InOutQuad : root.kindNow === 9 ? Easing.InOutSine : Easing.Linear
        onFinished: root.settle()
    }
    // Jump a running transition to its end, so a new one can start cleanly
    function cut() {
        if (!anim.running)
            return;
        const o = Wallpaper.origin;
        anim.stop();
        settle();
        Wallpaper.origin = o;
    }
    function settle() {
        if (root.reverse) {
            if (root.back === 0)
                root.pathA = "";
            else
                root.pathB = "";
            root.back = root.front;
        } else if (!root.same) {
            const old = root.front;
            root.front = root.back;
            if (old === 0)
                root.pathA = "";
            else
                root.pathB = "";
        }
        root.same = false;
        root.reverse = false;
        root.t = 0;
        Wallpaper.origin = Qt.point(0.5, 0.5);
    }

    Rectangle {
        anchors.fill: parent
        color: Colors.surface
    }

    function isVideo(p) {
        return /\.(mp4|webm|mkv|mov|avi|m4v)$/i.test(p);
    }

    component Slot: Item {
        id: slot
        property string path
        anchors.fill: parent
        readonly property bool ready: imgL.item ? imgL.item.status === Image.Ready : vidL.item ? vidL.item.ready : false

        Loader {
            id: imgL
            anchors.fill: parent
            active: slot.path !== "" && !root.isVideo(slot.path)
            sourceComponent: Image {
                source: "file://" + slot.path
                asynchronous: true
                cache: false
                sourceSize: Qt.size(root.width, root.height)
                fillMode: root.fit === "fit" ? Image.PreserveAspectFit : root.fit === "center" ? Image.Pad : Image.PreserveAspectCrop
            }
        }
        Loader {
            id: vidL
            anchors.fill: parent
            active: slot.path !== "" && root.isVideo(slot.path)
            sourceComponent: Item {
                readonly property bool ready: player.mediaStatus === MediaPlayer.BufferedMedia || player.mediaStatus === MediaPlayer.LoadedMedia
                                              || player.mediaStatus === MediaPlayer.BufferingMedia
                MediaPlayer {
                    id: player
                    source: "file://" + slot.path
                    loops: MediaPlayer.Infinite
                    videoOutput: out
                    audioOutput: AudioOutput {
                        muted: true
                        volume: 0
                    }
                    onMediaStatusChanged: if (mediaStatus === MediaPlayer.LoadedMedia && !Wallpaper.paused)
                                              play()
                    Component.onCompleted: Wallpaper.paused ? pause() : play()
                }
                Connections {
                    target: Wallpaper
                    function onPausedChanged() {
                        Wallpaper.paused ? player.pause() : player.play();
                    }
                }
                VideoOutput {
                    id: out
                    anchors.fill: parent
                    fillMode: root.fit === "fit" ? VideoOutput.PreserveAspectFit : VideoOutput.PreserveAspectCrop
                }
            }
        }
    }

    Slot {
        id: slotA
        path: root.pathA
        visible: root.front === 0 || root.running && root.back === 0
    }
    Slot {
        id: slotB
        path: root.pathB
        visible: root.front === 1 || root.running && root.back === 1
    }

    ShaderEffectSource {
        id: srcA
        sourceItem: root.running ? slotA : null
        live: true
        hideSource: root.running
        visible: false
        width: root.width
        height: root.height
    }
    ShaderEffectSource {
        id: srcB
        sourceItem: root.running ? slotB : null
        live: true
        hideSource: root.running
        visible: false
        width: root.width
        height: root.height
    }

    QtObject {
        id: thumbs
        property var list: []
        function shuffle() {
            const l = Wallpaper.list.map(w => w.thumb).filter(x => x);
            for (let i = l.length - 1; i > 0; i--) {
                const j = Math.floor(Math.random() * (i + 1));
                [l[i], l[j]] = [l[j], l[i]];
            }
            list = l.slice(0, 20);
        }
    }
    Image {
        id: studioEnv
        visible: false
        width: 1536
        height: 1024
        smooth: false
        mipmap: false
        source: root.portedNow === "slat-turn" || root.portedNow === "sunlit-arcade" ? Qt.resolvedUrl(
                                                                                          "../shaders/transitions/studio-environment.png") : ""
    }
    Repeater {
        id: thumbImgs
        model: 20
        Image {
            required property int index
            visible: false
            width: 256
            height: 144
            sourceSize.width: 256
            source: root.portedNow === "mosaic-tumble" && thumbs.list[index] ? "file://" + thumbs.list[index] : ""
        }
    }

    ShaderEffect {
        anchors.fill: parent
        visible: root.running && root.kindNow === 9 && root.portedNow !== ""
        property var u_tex_old: (root.reverse ? root.back : root.front) === 0 ? srcA : srcB
        property var u_tex_new: (root.reverse ? root.front : root.back) === 0 ? srcA : srcB
        property real u_progress: root.t
        property size u_res: Qt.size(root.width, root.height)
        property var u_studio_environment: studioEnv
        property vector3d u_studio_surface: Qt.vector3d(Colors.surface.r, Colors.surface.g, Colors.surface.b)
        property vector3d u_studio_surface_variant: Qt.vector3d(Colors.surfaceContainerHigh.r, Colors.surfaceContainerHigh.g,
                                                                Colors.surfaceContainerHigh.b)
        property vector3d u_studio_primary_container: Qt.vector3d(Colors.primaryContainer.r, Colors.primaryContainer.g,
                                                                  Colors.primaryContainer.b)
        property vector3d u_studio_secondary_container: Qt.vector3d(Colors.secondaryContainer.r, Colors.secondaryContainer.g,
                                                                    Colors.secondaryContainer.b)
        property int u_thumb_count: root.portedNow === "mosaic-tumble" ? Math.min(20, thumbs.list.length) : 0
        property var u_tex_thumb_0: thumbImgs.itemAt(0) ?? srcA
        property var u_tex_thumb_1: thumbImgs.itemAt(1) ?? srcA
        property var u_tex_thumb_2: thumbImgs.itemAt(2) ?? srcA
        property var u_tex_thumb_3: thumbImgs.itemAt(3) ?? srcA
        property var u_tex_thumb_4: thumbImgs.itemAt(4) ?? srcA
        property var u_tex_thumb_5: thumbImgs.itemAt(5) ?? srcA
        property var u_tex_thumb_6: thumbImgs.itemAt(6) ?? srcA
        property var u_tex_thumb_7: thumbImgs.itemAt(7) ?? srcA
        property var u_tex_thumb_8: thumbImgs.itemAt(8) ?? srcA
        property var u_tex_thumb_9: thumbImgs.itemAt(9) ?? srcA
        property var u_tex_thumb_10: thumbImgs.itemAt(10) ?? srcA
        property var u_tex_thumb_11: thumbImgs.itemAt(11) ?? srcA
        property var u_tex_thumb_12: thumbImgs.itemAt(12) ?? srcA
        property var u_tex_thumb_13: thumbImgs.itemAt(13) ?? srcA
        property var u_tex_thumb_14: thumbImgs.itemAt(14) ?? srcA
        property var u_tex_thumb_15: thumbImgs.itemAt(15) ?? srcA
        property var u_tex_thumb_16: thumbImgs.itemAt(16) ?? srcA
        property var u_tex_thumb_17: thumbImgs.itemAt(17) ?? srcA
        property var u_tex_thumb_18: thumbImgs.itemAt(18) ?? srcA
        property var u_tex_thumb_19: thumbImgs.itemAt(19) ?? srcA
        fragmentShader: root.portedNow ? Qt.resolvedUrl("../shaders/transitions/" + root.portedNow + ".frag.qsb") : ""
    }

    ShaderEffect {
        anchors.fill: parent
        visible: root.running && root.kindNow !== 9
        property var from: (root.reverse ? root.back : root.front) === 0 ? srcA : srcB
        property var to: (root.reverse ? root.front : root.back) === 0 ? srcA : srcB
        property real progress: root.t
        property real kind: root.kindNow
        property real aspect: root.width / Math.max(1, root.height)
        property point origin: Wallpaper.origin
        property color accent: Colors.primary
        fragmentShader: Qt.resolvedUrl("../shaders/transition.frag.qsb")
    }
}
