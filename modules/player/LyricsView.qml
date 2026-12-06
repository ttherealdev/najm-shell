import QtQuick
import M3Shapes
import "../../components"
import "../../services"
import "../../theme"

Item {
    id: root
    property bool shown: false
    property color accent: Colors.primary
    property color text: Colors.textOnSurface
    property color sub: Colors.textOnSurfaceVariant
    property color chip: Colors.surfaceContainerHigh

    property bool counted: false
    onShownChanged: sync()
    Component.onCompleted: sync()
    Component.onDestruction: if (counted)
                                 Lyrics.wanted -= 1
    function sync() {
        if (shown && !counted) {
            Lyrics.wanted += 1;
            counted = true;
        } else if (!shown && counted) {
            Lyrics.wanted -= 1;
            counted = false;
        }
    }

    readonly property bool ready: Lyrics.status === "ready" && Lyrics.lines.length > 0
    readonly property bool hasSynced: ready && Lyrics.synced
    readonly property bool hasPlain: ready && !Lyrics.synced
    readonly property int line: hasSynced ? Lyrics.indexAt(Media.position + 0.3) : -1

    ListView {
        id: lines
        anchors.fill: parent
        visible: root.hasSynced
        clip: true
        model: root.hasSynced ? Lyrics.lines : []
        currentIndex: Math.max(0, root.line)
        highlightRangeMode: ListView.ApplyRange
        preferredHighlightBegin: height / 2 - 24
        preferredHighlightEnd: height / 2 + 24
        highlightMoveDuration: 420
        highlightMoveVelocity: -1
        boundsBehavior: Flickable.StopAtBounds

        onMovementEnded: back.restart()
        Timer {
            id: back
            interval: 2500
            onTriggered: lines.positionViewAtIndex(lines.currentIndex, ListView.Center)
        }
        header: Item {
            width: 1
            height: lines.height / 2 - 24
        }
        footer: Item {
            width: 1
            height: lines.height / 2 - 24
        }
        delegate: Item {
            id: ln
            required property var modelData
            required property int index
            readonly property int d: Math.abs(index - root.line)
            readonly property bool now: index === root.line
            width: lines.width
            height: Math.max(30, words.implicitHeight + 10)
            Txt {
                id: words
                width: parent.width - 8
                anchors.centerIn: parent
                horizontalAlignment: Text.AlignHCenter
                text: ln.modelData.text || "♪"
                wrapMode: Text.Wrap
                font.pixelSize: ln.now ? 21 : 15
                font.weight: ln.now ? Font.Bold : Font.DemiBold
                color: ln.now ? root.accent : ln.index < root.line ? root.sub : root.text
                opacity: ln.now ? 1 : Math.max(0.2, 0.75 - ln.d * 0.13)
                Behavior on font.pixelSize {
                    Anim {
                        type: "fast"
                    }
                }
                Behavior on opacity {
                    Anim {
                        type: "fast"
                    }
                }
                Behavior on color {
                    ColorAnimation {
                        duration: Theme.anim.fast
                    }
                }
            }
            MouseArea {
                anchors.fill: parent
                cursorShape: Media.canSeek ? Qt.PointingHandCursor : Qt.ArrowCursor
                onClicked: if (Media.canSeek)
                               Media.seek(ln.modelData.time)
            }
        }
    }

    Flickable {
        anchors.fill: parent
        visible: root.hasPlain
        clip: true
        contentHeight: plainText.implicitHeight + 20
        boundsBehavior: Flickable.StopAtBounds
        Txt {
            id: plainText
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: root.hasPlain ? Lyrics.lines.map(l => l.text).join("\n") : ""
            wrapMode: Text.Wrap
            lineHeight: 1.25
            font.pixelSize: 15
            color: root.text
        }
    }

    Column {
        anchors.centerIn: parent
        width: parent.width
        visible: !root.ready
        spacing: 10
        MaterialShape {
            anchors.horizontalCenter: parent.horizontalCenter
            width: 64
            height: 64
            implicitSize: 64
            shape: Lyrics.status === "loading" ? MaterialShape.SoftBurst : MaterialShape.Cookie9Sided
            color: root.chip
            animationDuration: Theme.anim.island
            RotationAnimation on rotation {
                running: Lyrics.status === "loading" && root.shown
                loops: Animation.Infinite
                from: 0
                to: 360
                duration: 2400
            }
            Icon {
                anchors.centerIn: parent
                rotation: -parent.rotation
                name: Lyrics.status === "instrumental" ? "piano" : Lyrics.status === "loading" ? "lyrics" : "music_off"
                fill: 1
                font.pixelSize: 28
                color: root.accent
            }
        }
        Txt {
            anchors.horizontalCenter: parent.horizontalCenter
            text: !Media.active ? "Nothing playing" : Lyrics.status === "loading" ? "Finding the words…" : Lyrics.status === "instrumental"
                                                                                    ? "Instrumental" : Lyrics.status === "error"
                                                                                      ? "Couldn't reach lrclib.net" :
                                                                                        "No lyrics for this one"
            font.weight: Font.DemiBold
            color: root.text
        }
        Txt {
            anchors.horizontalCenter: parent.horizontalCenter
            visible: Lyrics.status !== "loading" && Media.active && Lyrics.status !== "instrumental"
            text: "From lrclib.net, a free library anyone can add to"
            font.pixelSize: 11
            color: root.sub
        }
    }
}
