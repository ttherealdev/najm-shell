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
    readonly property bool urlBody: /^https?:\/\/\S+$/.test((e.body ?? "").trim())
    readonly property string picture: {
        const i = e.image ?? "";
        if (!Config.notifs.showImages || !i || i.startsWith("image://icon/"))
            return "";
        return i.startsWith("/") ? "file://" + i : i;
    }
    // najm's own device notifications use its icons, not the icon theme's
    readonly property string glyph: e.app !== "USB" ? "" : ({
                                                                "drive-removable-media-usb": "usb",
                                                                "phone": "smartphone",
                                                                "input-keyboard": "keyboard",
                                                                "input-mouse": "mouse",
                                                                "input-gaming": "sports_esports",
                                                                "audio-headphones": "headphones",
                                                                "camera-web": "videocam",
                                                                "printer": "print",
                                                                "bluetooth": "bluetooth",
                                                                "network-wired": "lan"
                                                            })[e.appIcon || (e.image ?? "").replace("image://icon/", "")] ?? "usb"
    readonly property string appIcon: {
        if (glyph)
            return "";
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
            leftMargin: card.compact ? 12 : 16
            rightMargin: card.compact ? 10 : 12
            topMargin: card.compact ? 10 : 14
        }
        spacing: card.compact ? 6 : 8
        opacity: card.fold

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            MaterialShape {
                Layout.alignment: Qt.AlignVCenter
                implicitSize: card.compact ? 24 : 28
                shape: card.critical ? MaterialShape.Burst : card.e.urgency === 0 ? MaterialShape.Circle : MaterialShape.Cookie9Sided
                color: ic.visible ? Qt.alpha(card.tone, 0.18) : card.tone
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
                    implicitSize: card.compact ? 15 : 17
                    source: card.appIcon
                    visible: status === Image.Ready
                }
                Icon {
                    anchors.centerIn: parent
                    rotation: -parent.rotation
                    visible: !ic.visible
                    name: card.critical ? "priority_high" : card.glyph || "notifications"
                    fill: 1
                    font.pixelSize: card.compact ? 14 : 16
                    color: card.toneInk
                }
            }
            Txt {
                text: card.e.app || "Notification"
                font.pixelSize: Theme.font.small
                font.weight: Font.DemiBold
                color: card.critical ? Colors.error : Colors.textOnSurface
                elide: Text.ElideRight
                Layout.maximumWidth: 180
            }
            Rectangle {
                visible: !card.e.read && !card.popup
                implicitWidth: 6
                implicitHeight: 6
                radius: 3
                color: Colors.primary
            }
            Txt {
                text: "· " + (Notifs.tick, Notifs.ago(card.e.time))
                font.pixelSize: Theme.font.small
                color: Colors.textOnSurfaceVariant
            }
            Item {
                Layout.fillWidth: true
            }
            Row {
                spacing: 2
                opacity: card.hovered ? 1 : 0
                visible: opacity > 0
                Behavior on opacity {
                    Anim {
                        type: "fast"
                    }
                }
                Small {
                    icon: "snooze"
                    on: card.snoozing
                    onClicked: card.snoozing = !card.snoozing
                }
                Small {
                    icon: "close"
                    onClicked: {
                        const k = card.e.key;
                        card.leave(() => Notifs.dismiss(k));
                    }
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.rightMargin: 4
            spacing: 14

            ColumnLayout {
                Layout.fillWidth: true
                Layout.alignment: Qt.AlignTop
                spacing: 3
                Txt {
                    Layout.fillWidth: true
                    text: card.hidden ? "New notification" : card.e.summary
                    font.pixelSize: card.compact ? Theme.font.normal : Theme.font.normal + 1
                    font.weight: Font.Bold
                    elide: Text.ElideRight
                }
                RowLayout {
                    Layout.fillWidth: true
                    visible: card.urlBody && !card.hidden
                    spacing: 5
                    Icon {
                        name: "link"
                        font.pixelSize: 15
                        color: Colors.primary
                    }
                    Txt {
                        Layout.fillWidth: true
                        text: card.urlBody ? card.e.body.trim().replace(/^https?:\/\/(www\.)?/, "") : ""
                        textFormat: Text.PlainText
                        elide: Text.ElideRight
                        font.pixelSize: Theme.font.small + 0.5
                        color: Colors.primary
                        HoverHandler {
                            cursorShape: Qt.PointingHandCursor
                        }
                        TapHandler {
                            onTapped: Qt.openUrlExternally(card.e.body.trim())
                        }
                    }
                }
                Txt {
                    Layout.fillWidth: true
                    visible: text !== "" && !card.hidden && !card.urlBody
                    text: card.e.body
                    textFormat: Text.StyledText
                    color: Colors.textOnSurfaceVariant
                    font.pixelSize: Theme.font.small + 0.5
                    lineHeight: 1.12
                    wrapMode: Text.WrapAtWordBoundaryOrAnywhere
                    maximumLineCount: card.hovered && !card.popup ? 12 : card.compact ? 1 : 3
                    elide: Text.ElideRight
                    linkColor: Colors.primary
                    onLinkActivated: l => Qt.openUrlExternally(l)
                }
            }

            ClippingRectangle {
                visible: card.picture !== "" && pic.status === Image.Ready && !card.hidden
                Layout.alignment: Qt.AlignTop
                implicitWidth: card.compact ? 44 : 64
                implicitHeight: implicitWidth
                radius: card.compact ? 12 : 16
                color: Colors.surfaceContainerHighest
                Image {
                    id: pic
                    anchors.fill: parent
                    fillMode: Image.PreserveAspectCrop
                    source: card.picture
                    asynchronous: true
                    sourceSize: Qt.size(128, 128)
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
            Layout.topMargin: 2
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
                Input {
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
            Layout.rightMargin: 4
            Layout.topMargin: 2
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
