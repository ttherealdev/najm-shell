import QtQuick
import QtQuick.Layouts
import M3Shapes
import Quickshell
import Quickshell.Widgets
import "../../components"
import "../../services"
import "../../theme"

Rectangle {
    id: card
    required property var entry
    property bool popup: false
    property bool compact: false
    property bool selected: false
    signal timedOut

    readonly property var e: entry
    readonly property bool critical: e.urgency === 2
    readonly property bool live: !!e.n
    readonly property bool hidden: popup && Config.notifs.privacy
    readonly property bool hovered: hover.hovered
    readonly property string picture: {
        const i = e.image ?? "";
        if (!Config.notifs.showImages || !i || i.startsWith("image://icon/"))
            return "";
        return i.startsWith("/") ? "file://" + i : i;
    }
    readonly property string appIcon: {
        const i = e.appIcon ?? "";
        if (!i)
            return Quickshell.iconPath((e.app ?? "").toLowerCase(), true);
        if (i.startsWith("/"))
            return "file://" + i;
        if (/^(file|image|qrc|https?):/.test(i))
            return i;
        return Quickshell.iconPath(i, true) || Quickshell.iconPath(i.toLowerCase(), true);
    }
    readonly property color tone: critical ? Colors.error : e.urgency === 0 ? Colors.secondaryContainer : Colors.primary
    readonly property color toneInk: critical ? Colors.surface : e.urgency === 0 ? Colors.textOnSecondaryContainer : Colors.textOnPrimary

    property bool leaving: false
    property real fold: 1
    function leave(then) {
        if (leaving)
            return;
        leaving = true;
        out.then = then;
        out.start();
    }
    SequentialAnimation {
        id: out
        property var then: null
        ParallelAnimation {
            NumberAnimation {
                target: card
                property: "x"
                to: card.width + 24
                duration: 240
                easing.type: Easing.InCubic
            }
            NumberAnimation {
                target: card
                property: "scale"
                to: 0.94
                duration: 240
                easing.type: Easing.InCubic
            }
        }
        NumberAnimation {
            target: card
            property: "fold"
            to: 0
            duration: 220
            easing.type: Easing.InOutCubic
        }
        ScriptAction {
            script: if (out.then)
                        out.then()
        }
    }

    property bool sweep: false
    property int sweepDelay: 0
    onSweepChanged: if (sweep)
                        sweepTimer.start()
    Timer {
        id: sweepTimer
        interval: card.sweepDelay
        onTriggered: card.leave(null)
    }

    implicitHeight: (col.implicitHeight + (compact ? 20 : 28)) * fold
    clip: leaving
    radius: compact ? 18 : 24
    color: popup ? "transparent" : hover.hovered ? Colors.surfaceContainerHighest : e.read ? Colors.surfaceContainer :
                                                                                             Colors.surfaceContainerHigh
    border.width: selected ? 2 : critical && !popup ? 1.5 : 0
    border.color: selected ? Colors.primary : Colors.error

    scale: leaving ? scale : hover.hovered && !popup && !drag.active ? 1.012 : 1
    Behavior on scale {
        enabled: !card.leaving
        Anim {
            type: "island"
        }
    }

    Rectangle {
        z: -1
        x: -card.x
        width: card.width
        height: card.height
        radius: card.radius
        color: Colors.errorContainer
        opacity: Math.min(1, Math.max(0, card.x) / (card.width * 0.3))
        visible: card.x > 1
        Row {
            anchors {
                left: parent.left
                leftMargin: 18
                verticalCenter: parent.verticalCenter
            }
            spacing: 8
            Icon {
                name: card.x > card.width * 0.35 ? "delete_forever" : "delete"
                font.pixelSize: 22
                color: Colors.textOnErrorContainer
                anchors.verticalCenter: parent.verticalCenter
                scale: card.x > card.width * 0.35 ? 1.2 : 1
                Behavior on scale {
                    Anim {
                        type: "island"
                    }
                }
            }
            Txt {
                text: card.x > card.width * 0.35 ? "Let go to dismiss" : "Dismiss"
                font.weight: Font.DemiBold
                color: Colors.textOnErrorContainer
                anchors.verticalCenter: parent.verticalCenter
            }
        }
    }
    Behavior on color {
        ColorAnimation {
            duration: Theme.anim.fast
        }
    }

    x: drag.active ? x : 0
    opacity: 1 - Math.max(0, x) / (width * 0.9)
    Behavior on x {
        enabled: !drag.active && !card.leaving
        Anim {
            type: "emphasized"
        }
    }
    DragHandler {
        id: drag
        enabled: !card.leaving && !card.replying
        xAxis.minimum: 0
        yAxis.enabled: false
        onActiveChanged: if (!active) {
                             if (card.x > card.width * 0.35) {
                                 const k = card.e.key;
                                 card.leave(() => Notifs.dismiss(k));
                             } else
                                 card.x = 0;
                         }
    }
    HoverHandler {
        id: hover
        onHoveredChanged: if (!hovered)
                              unhover.restart()
                          else
                              unhover.stop()
    }
    Timer {
        id: unhover
        interval: 1200
        onTriggered: card.snoozing = false
    }
    TapHandler {
        enabled: !card.replying && !card.leaving
        onTapped: Notifs.view(card.e.key)
    }

    readonly property int life: critical && Config.notifs.criticalStays ? 0 : e.timeout > 0 ? e.timeout : Config.notifs.timeout * 1000
    property real remaining: 1
    NumberAnimation on remaining {
        running: card.popup && card.life > 0
        paused: running && (card.hovered || card.replying || card.snoozing)
        from: 1
        to: 0
        duration: card.life
        onFinished: card.timedOut()
    }

    property bool snoozing: false
    readonly property var snoozeChoices: [
        {
            label: "1 hour",
            icon: "schedule",
            at: () => Date.now() + 3600000
        },
        {
            label: "3 hours",
            icon: "more_time",
            at: () => Notifs.laterToday()
        },
        {
            label: "Tomorrow 9:00",
            icon: "wb_twilight",
            at: () => {
                const d = new Date();
                d.setDate(d.getDate() + 1);
                d.setHours(9, 0, 0, 0);
                return d.getTime();
            }
        }
    ]
    property bool replying: false
    property bool copied: false
    Timer {
        id: copiedTimer
        interval: 1400
        onTriggered: card.copied = false
    }
    readonly property var buttons: {
        const out = [], acts = live ? e.actions : [];
        if (acts.some(a => a.id === "default") && (hovered || popup))
            out.push({
                         kind: "open",
                         text: "Open",
                         icon: "open_in_new"
                     });
        for (const a of acts)
            if (a.id !== "default" && a.text)
                out.push({
                             kind: "app",
                             id: a.id,
                             text: a.text,
                             icon: ""
                         });
        if (live && e.reply)
            out.push({
                         kind: "reply",
                         text: "Reply",
                         icon: "reply"
                     });
        if (hovered && (e.summary || e.body))
            out.push({
                         kind: "copy",
                         text: "",
                         icon: "content_copy"
                     });
        return out;
    }

    ColumnLayout {
        id: col
        anchors {
            left: parent.left
            right: parent.right
            top: parent.top
            margins: card.compact ? 10 : 14
        }
        spacing: 10
        opacity: card.fold

        RowLayout {
            Layout.fillWidth: true
            spacing: 12

            MaterialShape {
                visible: !card.compact
                Layout.alignment: Qt.AlignTop
                implicitSize: 44
                shape: card.critical ? MaterialShape.Burst : card.e.urgency === 0 ? MaterialShape.Circle : MaterialShape.Cookie9Sided
                color: card.tone

                rotation: card.hovered ? 40 : 0
                Behavior on rotation {
                    Anim {
                        type: "island"
                    }
                }
                IconImage {
                    id: ic
                    anchors.centerIn: parent
                    rotation: -parent.rotation
                    implicitSize: 24
                    source: card.appIcon
                    visible: status === Image.Ready
                }
                Icon {
                    anchors.centerIn: parent
                    visible: !ic.visible
                    name: card.critical ? "priority_high" : "notifications"
                    fill: 1
                    font.pixelSize: 20
                    color: card.toneInk
                }
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 2
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 6
                    visible: !card.compact
                    Txt {
                        text: card.e.app
                        font.pixelSize: Theme.font.small
                        font.weight: Font.DemiBold
                        color: card.critical ? Colors.error : Colors.primary
                        elide: Text.ElideRight
                        Layout.maximumWidth: 170
                    }

                    Rectangle {
                        visible: !card.e.read && !card.popup
                        width: 7
                        height: 7
                        radius: 4
                        color: Colors.primary
                        SequentialAnimation on opacity {
                            running: parent.visible && card.visible
                            loops: Animation.Infinite
                            NumberAnimation {
                                to: 0.35
                                duration: 900
                                easing.type: Easing.InOutSine
                            }
                            NumberAnimation {
                                to: 1
                                duration: 900
                                easing.type: Easing.InOutSine
                            }
                        }
                    }
                    Txt {
                        text: (Notifs.tick, Notifs.ago(card.e.time))
                        font.pixelSize: Theme.font.small
                        color: Colors.textOnSurfaceVariant
                    }
                    Item {
                        Layout.fillWidth: true
                    }
                }
                Txt {
                    Layout.fillWidth: true
                    text: card.hidden ? "New notification" : card.e.summary
                    font.weight: Font.Bold
                    elide: Text.ElideRight
                }
                Txt {
                    Layout.fillWidth: true
                    visible: text !== "" && !card.hidden
                    text: card.e.body
                    textFormat: Text.StyledText
                    color: Colors.textOnSurfaceVariant
                    font.pixelSize: Theme.font.small
                    wrapMode: Text.Wrap
                    maximumLineCount: card.hovered && !card.popup ? 12 : card.compact ? 1 : 3
                    elide: Text.ElideRight
                    linkColor: Colors.primary
                    onLinkActivated: l => Qt.openUrlExternally(l)
                }
            }

            ClippingRectangle {
                visible: card.picture !== "" && pic.status === Image.Ready && !card.hidden
                Layout.alignment: Qt.AlignTop
                implicitWidth: card.compact ? 40 : 58
                implicitHeight: implicitWidth
                radius: 14
                color: Colors.surfaceContainerHighest
                Image {
                    id: pic
                    anchors.fill: parent
                    fillMode: Image.PreserveAspectCrop
                    source: card.picture
                    asynchronous: true
                    sourceSize: Qt.size(116, 116)
                }
            }

            Column {
                Layout.alignment: Qt.AlignTop
                spacing: 2
                opacity: card.hovered ? 1 : 0
                visible: opacity > 0
                Behavior on opacity {
                    Anim {
                        type: "fast"
                    }
                }
                Small {
                    icon: "close"
                    onClicked: {
                        const k = card.e.key;
                        card.leave(() => Notifs.dismiss(k));
                    }
                }
                Small {
                    icon: "snooze"
                    on: card.snoozing
                    onClicked: card.snoozing = !card.snoozing
                }
            }
        }

        Flow {
            Layout.fillWidth: true
            visible: card.snoozing
            spacing: 6
            Repeater {
                model: card.snoozing ? card.snoozeChoices : []
                delegate: Pill {
                    required property var modelData
                    text: modelData.label
                    icon: modelData.icon
                    tonal: true
                    onClicked: {
                        const k = card.e.key, at = modelData.at();
                        card.leave(() => Notifs.snooze(k, at));
                    }
                }
            }
        }

        Flow {
            Layout.fillWidth: true
            visible: card.buttons.length > 0 && !card.replying && !card.snoozing && !card.hidden
            spacing: 6
            Repeater {
                model: card.buttons
                delegate: Pill {
                    required property var modelData
                    text: modelData.kind === "copy" ? (card.copied ? "Copied" : "") : modelData.text
                    icon: modelData.kind === "copy" && card.copied ? "check" : modelData.icon
                    tonal: modelData.kind === "open"
                    onClicked: {
                        const k = card.e.key;
                        if (modelData.kind === "open")
                            Notifs.invoke(k, "default");
                        else if (modelData.kind === "app")
                            Notifs.invoke(k, modelData.id);
                        else if (modelData.kind === "reply") {
                            card.replying = true;
                            Qt.callLater(() => field.forceActiveFocus());
                        } else if (modelData.kind === "copy") {
                            Notifs.copy(k);
                            card.copied = true;
                            copiedTimer.restart();
                        }
                    }
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            visible: card.replying
            implicitHeight: 42
            radius: 21
            color: Colors.surfaceContainerHighest
            RowLayout {
                anchors {
                    fill: parent
                    leftMargin: 14
                    rightMargin: 5
                }
                TextInput {
                    id: field
                    Layout.fillWidth: true
                    color: Colors.textOnSurface
                    font.family: Theme.font.family
                    font.pixelSize: Theme.font.normal
                    clip: true
                    Txt {
                        visible: !parent.text
                        text: card.e.replyHint ?? "Reply"
                        color: Colors.textOnSurfaceVariant
                    }
                    Keys.onReturnPressed: send()
                    Keys.onEscapePressed: {
                        card.replying = false;
                        text = "";
                    }
                    function send() {
                        const t = text.trim();
                        if (!t)
                            return;
                        const k = card.e.key;
                        card.replying = false;
                        text = "";
                        card.leave(() => Notifs.reply(k, t));
                    }
                }
                IconButton {
                    icon: "send"
                    kind: "filled"
                    size: 32
                    iconSize: 16
                    onClicked: field.send()
                }
            }
        }

        Rectangle {
            visible: card.popup && card.life > 0
            Layout.fillWidth: true
            implicitHeight: 3
            radius: 2
            color: Colors.surfaceContainerHighest
            Rectangle {
                width: parent.width * card.remaining
                height: parent.height
                radius: 2
                color: card.critical ? Colors.error : Colors.primary
            }
        }
    }

    component Small: Rectangle {
        property string icon
        property bool on: false
        signal clicked
        width: 28
        height: 28
        radius: 14
        color: on ? Colors.secondaryContainer : sa.containsMouse ? Colors.surfaceContainerHighest : "transparent"
        Behavior on color {
            ColorAnimation {
                duration: Theme.anim.fast
            }
        }
        Icon {
            anchors.centerIn: parent
            name: parent.icon
            font.pixelSize: 16
            color: Colors.textOnSurfaceVariant
        }
        MouseArea {
            id: sa
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: parent.clicked()
        }
    }
    component Pill: Rectangle {
        property string text
        property string icon: ""
        property bool tonal: false
        signal clicked
        width: pr.implicitWidth + (text ? 24 : 16)
        height: 32
        radius: pa.pressed ? 10 : 16
        color: tonal ? Colors.secondaryContainer : pa.containsMouse ? Colors.primaryContainer : Colors.surfaceContainerHighest
        Behavior on color {
            ColorAnimation {
                duration: Theme.anim.fast
            }
        }
        Behavior on radius {
            Anim {
                type: "fast"
            }
        }
        Row {
            id: pr
            anchors.centerIn: parent
            spacing: 6
            Icon {
                visible: parent.parent.icon !== ""
                name: parent.parent.icon
                font.pixelSize: 16
                anchors.verticalCenter: parent.verticalCenter
                color: parent.parent.tonal ? Colors.textOnSecondaryContainer : Colors.textOnSurface
            }
            Txt {
                visible: parent.parent.text !== ""
                text: parent.parent.text
                font.pixelSize: Theme.font.small
                font.weight: Font.DemiBold
                anchors.verticalCenter: parent.verticalCenter
                color: parent.parent.tonal ? Colors.textOnSecondaryContainer : Colors.textOnSurface
            }
        }
        MouseArea {
            id: pa
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: parent.clicked()
        }
    }
}
