import QtQuick
import QtQuick.Layouts
import M3Shapes
import Quickshell
import Quickshell.Widgets
import "../../components"
import "../../services"
import "../../theme"

Item {
    id: root

    readonly property bool shown: Clip.open
    function close() {
        Clip.open = false;
    }

    readonly property int w: Math.min(width - 160, 1040)
    readonly property int h: Math.min(height - 160, 560)
    readonly property var shape: !panel.visible ? null : {
                                                      x: panel.x,
                                                      y: panel.y,
                                                      w: w,
                                                      h: h,
                                                      radius: 30,
                                                      m: jelly.m
                                                  }

    property real offsetScale: shown ? 0 : 1
    Behavior on offsetScale {
        NumberAnimation {
            duration: 520 * Theme.anim.k
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Theme.anim.expressiveSpatial
        }
    }
    JellyBody {
        id: jelly
        amount: 0.1
        running: panel.visible
        px: panel.x + panel.width / 2
        py: panel.y + panel.height / 2
    }

    function look(e) {
        switch (e?.type) {
        case "image":
            return {
                icon: "image",
                shape: MaterialShape.Square,
                name: "Image",
                tone: Colors.tertiaryContainer,
                ink: Colors.textOnTertiaryContainer
            };
        case "link":
            return {
                icon: "link",
                shape: MaterialShape.Clover4Leaf,
                name: "Link",
                tone: Colors.primary,
                ink: Colors.textOnPrimary
            };
        case "color":
            return {
                icon: "palette",
                shape: MaterialShape.Sunny,
                name: "Colour",
                tone: Colors.secondaryContainer,
                ink: Colors.textOnSecondaryContainer
            };
        case "code":
            return {
                icon: "code",
                shape: MaterialShape.Cookie6Sided,
                name: "Code",
                tone: Colors.tertiaryContainer,
                ink: Colors.textOnTertiaryContainer
            };
        case "path":
            return {
                icon: "folder",
                shape: MaterialShape.Arch,
                name: "File",
                tone: Colors.secondaryContainer,
                ink: Colors.textOnSecondaryContainer
            };
        default:
            return {
                icon: "notes",
                shape: MaterialShape.Circle,
                name: "Text",
                tone: Colors.primaryContainer,
                ink: Colors.textOnPrimaryContainer
            };
        }
    }
    function colorOf(text) {
        const s = (text ?? "").trim();
        const m = s.match(/^rgba?\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)/i);
        if (m)
            return Qt.rgba(m[1] / 255, m[2] / 255, m[3] / 255, 1);
        return Qt.color(s.startsWith("#") ? s : "#" + s);
    }
    function hostOf(url) {
        const m = (url ?? "").match(/^\w+:\/\/([^/?#]+)/);
        return m ? m[1].replace(/^www\./, "") : url;
    }
    function size(b) {
        return b < 1024 ? b + " B" : b < 1048576 ? (b / 1024).toFixed(0) + " KB" : (b / 1048576).toFixed(1) + " MB";
    }
    function meta(e) {
        if (!e)
            return "";
        if (e.type === "image")
            return e.w + " × " + e.h + "  ·  " + size(e.bytes);
        if (e.type === "link")
            return hostOf(e.text.trim());
        if (e.type === "color")
            return colorOf(e.text).toString().toUpperCase();
        return e.chars + " characters" + (e.lines > 1 ? "  ·  " + e.lines + " lines" : "");
    }
    property real spin: 0
    NumberAnimation on spin {
        from: 0
        to: 360
        duration: 30000
        loops: Animation.Infinite
        running: panel.visible
    }

    readonly property Item panelItem: panel
    Item {
        id: panel
        x: (root.width - root.w) / 2

        y: root.height - Theme.frame.size - root.h + (root.h + 20) * root.offsetScale
        width: root.w
        height: root.h
        visible: root.offsetScale < 1

        Item {
            id: body
            anchors.fill: parent
            opacity: 1 - root.offsetScale
            transform: Matrix4x4 {
                matrix: jelly.matrixAround(root.w / 2, root.h / 2)
            }

            RowLayout {
                anchors {
                    fill: parent
                    margins: 18
                }
                spacing: 16

                ColumnLayout {
                    Layout.preferredWidth: 400
                    Layout.maximumWidth: 400
                    Layout.minimumWidth: 400
                    Layout.fillHeight: true
                    spacing: 10

                    Rectangle {
                        Layout.fillWidth: true
                        implicitHeight: 46
                        radius: 23
                        color: Colors.surfaceContainerHigh
                        RowLayout {
                            anchors {
                                fill: parent
                                leftMargin: 16
                                rightMargin: 10
                            }
                            spacing: 10
                            Icon {
                                name: "content_paste_search"
                                font.pixelSize: 20
                                color: Colors.primary
                            }
                            TextInput {
                                id: search
                                Layout.fillWidth: true
                                focus: root.shown
                                color: Colors.textOnSurface
                                font.family: Theme.font.family
                                font.pixelSize: Theme.font.normal
                                clip: true
                                text: Clip.query
                                onTextChanged: Clip.query = text
                                onVisibleChanged: if (visible)
                                                      forceActiveFocus()
                                Connections {
                                    target: Clip
                                    function onOpenChanged() {
                                        if (Clip.open) {
                                            search.text = "";
                                            Qt.callLater(() => search.forceActiveFocus());
                                        }
                                    }
                                }
                                Txt {
                                    visible: !parent.text
                                    text: "Search " + Clip.list.length + " clips"
                                    color: Colors.textOnSurfaceVariant
                                }
                                Keys.onPressed: e => {
                                    if (e.key === Qt.Key_Escape) {
                                        if (text)
                                            text = "";
                                        else
                                            root.close();
                                    } else if (e.key === Qt.Key_Down)
                                        Clip.move(1);
                                    else if (e.key === Qt.Key_Up)
                                        Clip.move(-1);
                                    else if (e.key === Qt.Key_PageDown)
                                        Clip.move(8);
                                    else if (e.key === Qt.Key_PageUp)
                                        Clip.move(-8);
                                    else if (e.key === Qt.Key_Tab)
                                        Clip.cycle(1);
                                    else if (e.key === Qt.Key_Backtab)
                                        Clip.cycle(-1);
                                    else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter)
                                        Clip.pick(Clip.entry);
                                    else if (e.key === Qt.Key_Delete)
                                        Clip.remove(Clip.entry);
                                    else if (e.key === Qt.Key_P && (e.modifiers & Qt.ControlModifier))
                                        Clip.pin(Clip.entry);
                                    else if (e.key === Qt.Key_O && (e.modifiers & Qt.ControlModifier))
                                        Clip.openIt(Clip.entry);
                                    else
                                        return;
                                    e.accepted = true;
                                }
                            }
                            Txt {
                                visible: Clip.results.length !== Clip.list.length
                                text: Clip.results.length
                                color: Colors.textOnSurfaceVariant
                                font.pixelSize: Theme.font.small
                            }
                        }
                    }

                    Flow {
                        Layout.fillWidth: true
                        spacing: 6
                        Repeater {
                            model: Clip.filters.filter(f => f.key === "" || Clip.count(f.key) > 0)
                            delegate: Rectangle {
                                required property var modelData
                                readonly property bool on: Clip.type === modelData.key
                                width: fr.implicitWidth + 20
                                height: 32
                                radius: on ? 10 : 16
                                color: on ? Colors.secondaryContainer : fm.containsMouse ? Colors.surfaceContainerHighest :
                                                                                           Colors.surfaceContainerHigh
                                Behavior on radius {
                                    Anim {
                                        type: "island"
                                    }
                                }
                                Behavior on color {
                                    ColorAnimation {
                                        duration: Theme.anim.fast
                                    }
                                }
                                Row {
                                    id: fr
                                    anchors.centerIn: parent
                                    spacing: 5
                                    Icon {
                                        name: parent.parent.modelData.icon
                                        font.pixelSize: 16
                                        anchors.verticalCenter: parent.verticalCenter
                                        color: parent.parent.on ? Colors.textOnSecondaryContainer : Colors.textOnSurfaceVariant
                                    }
                                    Txt {
                                        text: parent.parent.modelData.name
                                        font.pixelSize: Theme.font.small
                                        font.weight: Font.DemiBold
                                        anchors.verticalCenter: parent.verticalCenter
                                        color: parent.parent.on ? Colors.textOnSecondaryContainer : Colors.textOnSurface
                                    }
                                }
                                MouseArea {
                                    id: fm
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: {
                                        Clip.type = parent.modelData.key;
                                        Clip.current = 0;
                                    }
                                }
                            }
                        }
                    }

                    ListView {
                        id: listView
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        clip: true
                        spacing: 4
                        model: Clip.results
                        currentIndex: Clip.current
                        highlightMoveDuration: Theme.anim.fast
                        boundsBehavior: Flickable.StopAtBounds
                        highlight: Rectangle {
                            radius: 18
                            color: Colors.secondaryContainer
                        }
                        highlightFollowsCurrentItem: true
                        delegate: Item {
                            id: item
                            required property var modelData
                            required property int index
                            readonly property var lk: root.look(modelData)
                            readonly property bool on: ListView.isCurrentItem
                            width: listView.width
                            height: 58
                            Rectangle {
                                anchors.fill: parent
                                radius: 18
                                color: im.containsMouse && !item.on ? Colors.surfaceContainerHigh : "transparent"
                            }
                            RowLayout {
                                anchors {
                                    fill: parent
                                    leftMargin: 10
                                    rightMargin: 12
                                }
                                spacing: 12

                                Item {
                                    implicitWidth: 40
                                    implicitHeight: 40
                                    ClippingRectangle {
                                        anchors.fill: parent
                                        visible: item.modelData.type === "image"
                                        radius: 12
                                        color: Colors.surfaceContainerHighest
                                        Image {
                                            anchors.fill: parent
                                            fillMode: Image.PreserveAspectCrop
                                            asynchronous: true
                                            sourceSize: Qt.size(80, 80)
                                            source: item.modelData.type === "image" ? "file://" + item.modelData.path : ""
                                        }
                                    }
                                    MaterialShape {
                                        visible: item.modelData.type !== "image"
                                        anchors.centerIn: parent
                                        implicitSize: 40
                                        shape: item.lk.shape
                                        color: item.modelData.type === "color" ? root.colorOf(item.modelData.text) : item.lk.tone
                                        Icon {
                                            anchors.centerIn: parent
                                            visible: item.modelData.type !== "color"
                                            name: item.lk.icon
                                            font.pixelSize: 18
                                            color: item.lk.ink
                                        }
                                    }
                                }
                                ColumnLayout {
                                    Layout.fillWidth: true
                                    spacing: 1
                                    Txt {
                                        Layout.fillWidth: true
                                        text: item.modelData.type === "image" ? "Image  " + item.modelData.w + " × " + item.modelData.h :
                                                                                item.modelData.text.trim().replace(/\s+/g, " ")
                                        font.family: item.modelData.type === "code" ? "monospace" : Theme.font.family
                                        font.weight: item.on ? Font.DemiBold : Font.Normal
                                        color: item.on ? Colors.textOnSecondaryContainer : Colors.textOnSurface
                                        elide: Text.ElideRight
                                    }
                                    Txt {
                                        text: item.lk.name + "  ·  " + Notifs.ago(item.modelData.time)
                                        font.pixelSize: Theme.font.small - 1
                                        color: item.on ? Colors.textOnSecondaryContainer : Colors.textOnSurfaceVariant
                                        opacity: 0.8
                                    }
                                }
                                Icon {
                                    visible: item.modelData.pinned
                                    name: "push_pin"
                                    fill: 1
                                    font.pixelSize: 16
                                    color: Colors.primary
                                }
                            }
                            MouseArea {
                                id: im
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                acceptedButtons: Qt.LeftButton | Qt.MiddleButton

                                onClicked: m => {
                                    if (m.button === Qt.MiddleButton)
                                        Clip.remove(item.modelData);
                                    else
                                        Clip.current = item.index;
                                }
                                onDoubleClicked: Clip.pick(item.modelData)
                            }
                        }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    radius: 24
                    color: Colors.surfaceContainer
                    clip: true
                    readonly property var e: Clip.entry
                    readonly property var lk: root.look(e)

                    MaterialShape {
                        anchors {
                            right: parent.right
                            bottom: parent.bottom
                            rightMargin: -90
                            bottomMargin: -90
                        }
                        implicitSize: 360
                        shape: parent.lk.shape
                        color: parent.lk.tone
                        opacity: 0.08
                        rotation: root.spin
                        Behavior on color {
                            ColorAnimation {
                                duration: Theme.anim.medium
                            }
                        }
                    }

                    Column {
                        anchors.centerIn: parent
                        visible: !parent.e
                        spacing: 10
                        Icon {
                            anchors.horizontalCenter: parent.horizontalCenter
                            name: Config.clip.enabled ? "content_paste_off" : "block"
                            font.pixelSize: 48
                            color: Colors.textOnSurfaceVariant
                            opacity: 0.6
                        }
                        Txt {
                            anchors.horizontalCenter: parent.horizontalCenter
                            color: Colors.textOnSurfaceVariant
                            text: !Config.clip.enabled ? "Clipboard history is off (Settings → Notifications)" : Clip.query
                                                         ? "Nothing matches" : "Copy something and it lands here"
                        }
                    }

                    ColumnLayout {
                        visible: !!parent.e
                        anchors {
                            fill: parent
                            margins: 20
                        }
                        spacing: 14

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 12
                            MaterialShape {
                                implicitSize: 44
                                shape: parent.parent.parent.lk.shape
                                color: Clip.entry?.type === "color" ? root.colorOf(Clip.entry.text) : parent.parent.parent.lk.tone
                                rotation: root.spin
                                Icon {
                                    anchors.centerIn: parent
                                    rotation: -parent.rotation
                                    name: parent.parent.parent.parent.lk.icon
                                    font.pixelSize: 20
                                    color: Clip.entry?.type === "color" ? "transparent" : parent.parent.parent.parent.lk.ink
                                }
                            }
                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 0
                                Txt {
                                    text: parent.parent.parent.parent.lk.name
                                    font.pixelSize: Theme.font.large
                                    font.weight: Font.Bold
                                }
                                Txt {
                                    text: root.meta(Clip.entry) + "  ·  " + Notifs.ago(Clip.entry?.time ?? 0)
                                    font.pixelSize: Theme.font.small
                                    color: Colors.textOnSurfaceVariant
                                }
                            }
                        }

                        Item {
                            Layout.fillWidth: true
                            Layout.fillHeight: true

                            Image {
                                anchors.fill: parent
                                visible: Clip.entry?.type === "image"
                                fillMode: Image.PreserveAspectFit
                                asynchronous: true
                                source: visible ? "file://" + Clip.entry.path : ""
                                sourceSize.width: 900
                            }

                            Column {
                                anchors.centerIn: parent
                                visible: Clip.entry?.type === "color"
                                spacing: 14
                                MaterialShape {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    implicitSize: 150
                                    shape: MaterialShape.Sunny
                                    rotation: root.spin
                                    color: visible ? root.colorOf(Clip.entry.text) : "transparent"
                                }
                                Txt {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    readonly property color c: parent.visible ? root.colorOf(Clip.entry.text) : "black"
                                    text: c.toString().toUpperCase() + "   ·   rgb(" + Math.round(c.r * 255) + ", " + Math.round(c.g * 255)
                                          + ", " + Math.round(c.b * 255) + ")"
                                    font.family: "monospace"
                                    color: Colors.textOnSurfaceVariant
                                }
                            }

                            Column {
                                anchors.centerIn: parent
                                width: parent.width
                                visible: Clip.entry?.type === "link"
                                spacing: 8
                                Txt {
                                    width: parent.width
                                    horizontalAlignment: Text.AlignHCenter
                                    text: visible ? root.hostOf(Clip.entry.text.trim()) : ""
                                    font.pixelSize: 30
                                    font.weight: Font.Bold
                                    color: Colors.primary
                                    elide: Text.ElideRight
                                }
                                Txt {
                                    width: parent.width
                                    horizontalAlignment: Text.AlignHCenter
                                    text: Clip.full
                                    wrapMode: Text.WrapAnywhere
                                    maximumLineCount: 4
                                    elide: Text.ElideRight
                                    color: Colors.textOnSurfaceVariant
                                }
                            }

                            Flickable {
                                anchors.fill: parent
                                visible: ["text", "code", "path"].includes(Clip.entry?.type)
                                clip: true
                                contentHeight: full.implicitHeight
                                boundsBehavior: Flickable.StopAtBounds
                                Rectangle {
                                    visible: Clip.entry?.type === "code"
                                    width: parent.width
                                    height: full.implicitHeight
                                    radius: 14
                                    color: Qt.alpha(Colors.surfaceContainerHighest, 0.6)
                                }
                                Txt {
                                    id: full
                                    width: parent.width
                                    padding: Clip.entry?.type === "code" ? 14 : 2
                                    text: Clip.full
                                    textFormat: Text.PlainText
                                    wrapMode: Clip.entry?.type === "code" ? Text.WrapAnywhere : Text.Wrap
                                    font.family: Clip.entry?.type === "code" || Clip.entry?.type === "path" ? "monospace" :
                                                                                                              Theme.font.family
                                    font.pixelSize: Clip.entry?.type === "code" ? Theme.font.small : (Clip.entry?.chars ?? 0) < 80 ? 22 :
                                                                                                                                     Theme.font.normal
                                    lineHeight: 1.15
                                }
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 8
                            Act {
                                icon: "content_copy"
                                text: "Copy"
                                hint: "Enter"
                                filled: true
                                onClicked: Clip.pick(Clip.entry)
                            }
                            Act {
                                visible: ["link", "path", "image"].includes(Clip.entry?.type)
                                icon: Clip.entry?.type === "image" ? "edit" : "open_in_new"
                                text: Clip.entry?.type === "image" ? "Edit" : "Open"
                                hint: "Ctrl+O"
                                onClicked: Clip.openIt(Clip.entry)
                            }
                            Act {
                                icon: "push_pin"
                                text: Clip.entry?.pinned ? "Unpin" : "Pin"
                                hint: "Ctrl+P"
                                onClicked: Clip.pin(Clip.entry)
                            }
                            Item {
                                Layout.fillWidth: true
                            }
                            Act {
                                icon: "delete"
                                text: "Forget"
                                hint: "Del"
                                onClicked: Clip.remove(Clip.entry)
                            }
                        }
                    }
                }
            }
        }
    }

    component Act: Rectangle {
        property string icon
        property string text
        property string hint
        property bool filled: false
        signal clicked
        implicitWidth: ar.implicitWidth + 26
        implicitHeight: 40
        radius: am.pressed ? 12 : 20
        color: filled ? Colors.primary : am.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainerHigh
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
            id: ar
            anchors.centerIn: parent
            spacing: 7
            Icon {
                name: parent.parent.icon
                font.pixelSize: 18
                anchors.verticalCenter: parent.verticalCenter
                color: parent.parent.filled ? Colors.textOnPrimary : Colors.textOnSurface
            }
            Txt {
                text: parent.parent.text
                font.weight: Font.DemiBold
                anchors.verticalCenter: parent.verticalCenter
                color: parent.parent.filled ? Colors.textOnPrimary : Colors.textOnSurface
            }
            Txt {
                text: parent.parent.hint
                font.pixelSize: 10
                anchors.verticalCenter: parent.verticalCenter
                opacity: 0.6
                color: parent.parent.filled ? Colors.textOnPrimary : Colors.textOnSurfaceVariant
            }
        }
        MouseArea {
            id: am
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: parent.clicked()
        }
    }
}
