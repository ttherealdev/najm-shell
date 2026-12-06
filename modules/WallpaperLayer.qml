import QtQuick
import QtMultimedia
import "../components"
import "../services"
import "../theme"

Item {
    id: root

    readonly property string fit: Config.wallpaper.fit

    property int front: 0
    property string pathA: ""
    property string pathB: ""

    function show(p) {
        if (!p)
            return;
        if (front === 0 && p === pathA || front === 1 && p === pathB)
            return;
        const to = front === 0 ? 1 : 0;
        if (to === 1)
            pathB = p;
        else
            pathA = p;
        fade.stop();
        fade.to = to;
        fade.start();
    }
    Component.onCompleted: {
        pathA = Wallpaper.shown;
        front = 0;
    }
    Connections {
        target: Wallpaper
        function onShownChanged() {
            root.show(Wallpaper.shown);
        }
    }

    property real t: 0
    NumberAnimation {
        id: fade
        target: root
        property: "t"
        duration: Theme.anim.slow * 1.6
        easing.type: Easing.InOutQuad
        onFinished: {
            root.front = fade.to;
            if (root.front === 0)
                root.pathB = "";
            else
                root.pathA = "";
        }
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

        Loader {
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
            anchors.fill: parent
            active: slot.path !== "" && root.isVideo(slot.path)
            sourceComponent: Item {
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
        path: root.pathA
        opacity: 1 - root.t
        visible: opacity > 0.001
    }
    Slot {
        path: root.pathB
        opacity: root.t
        visible: opacity > 0.001
    }
}
