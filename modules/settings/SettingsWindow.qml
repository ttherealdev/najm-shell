import QtQuick
import QtQuick.Layouts
import QtQuick.Shapes
import QtQuick.Effects
import M3Shapes
import Quickshell
import "../../components"
import "../../services"
import "../../theme"
import "Pages.js" as Pages

FloatingWindow {
    id: win
    signal dismissed
    title: "Bar settings"
    implicitWidth: Theme.settings.width
    implicitHeight: Theme.settings.height
    minimumSize: Qt.size(900, 600)
    color: Colors.surface
    onVisibleChanged: if (!visible)
                          dismissed()

    property string startPage: ""
    readonly property var pluginShapes: [MaterialShape.Cookie6Sided, MaterialShape.Sunny, MaterialShape.Puffy, MaterialShape.Clover4Leaf,
        MaterialShape.SoftBurst, MaterialShape.Gem]
    // Each plugin also gets its own page in the Plugins tab
    readonly property var pages: Pages.all().filter(p => !p.plugin || Plugins.on(p.plugin)).concat(Plugins.list.map((p, i) => ({
                                                                                                                          key: "plugin-" + p.id,
                                                                                                                          tab: "plugins",
                                                                                                                          group: "Plugins",
                                                                                                                          title: p.name,
                                                                                                                          subtitle: (p.enabled ? "On" : p.installed ? "Off" : "Not installed") + " · " + (p.what ?? ""),
                                                                                                                          icon: p.icon || "extension",
                                                                                                                          shape: pluginShapes[i % pluginShapes.length],
                                                                                                                          source: "pages/PluginPage.qml",
                                                                                                                          pluginId: p.id
                                                                                                                      })))
    onPagesChanged: {
        let i = pages.findIndex(p => p.key === Bus.lastSettingsPage);
        // its page went away (plugin removed): back to the plugin list
        if (i < 0 && Bus.lastSettingsPage.startsWith("plugin-"))
            i = pages.findIndex(p => p.key === "plugins");
        if (i >= 0 && i !== page) {
            page = i;
            shownPage = i;
        }
    }

    property int page: Math.max(0, pages.findIndex(p => p.key === (startPage || Bus.lastSettingsPage)))
    property int shownPage: page
    readonly property var current: pages[shownPage]

    readonly property var tabs: Pages.tabs().filter(t => pages.some(p => p.tab === t.key))
    readonly property int tabIndex: Math.max(0, tabs.findIndex(t => t.key === pages[page].tab))
    readonly property var tabPages: pages.map((p, i) => Object.assign({
                                                                          index: i
                                                                      }, p)).filter(p => p.tab === pages[page].tab)
    property var lastInTab: ({})
    onPageChanged: {
        const l = Object.assign({}, lastInTab);
        l[pages[page].tab] = page;
        lastInTab = l;
        Bus.lastSettingsPage = pages[page].key;
    }

    property bool hub: false
    property bool shownHub: false
    readonly property bool sectioned: tabPages.length > 1
    function goTab(i) {
        const key = tabs[i].key;
        const first = pages.findIndex(p => p.tab === key);
        const many = pages.filter(p => p.tab === key).length > 1;
        if (many) {
            if (hub && pages[page].tab === key)
                return;
            slideY = i > tabIndex ? 26 : -26;
            slideX = 0;
            hub = true;
            if (page !== first)
                page = first;
            swap.restart();
        } else {
            hub = false;
            go(first);
        }
    }
    function openSub(i) {
        slideX = 30;
        slideY = 0;
        hub = false;
        if (i === page)
            swap.restart();
        else {
            page = i;
            swap.restart();
        }
    }
    onStartPageChanged: if (startPage !== "")
                            go(Math.max(0, pages.findIndex(p => p.key === startPage)))

    property bool dragging: false
    readonly property string previewPart: (bodyHover.hovered || dragging) ? current.key : ""

    property real slideY: 0
    property real slideX: 0
    function go(i) {
        if (i >= 0 && i < pages.length && i !== page) {
            slideY = i > page ? 26 : -26;
            slideX = 0;
            page = i;
            hub = false;
            swap.restart();
        }
    }
    function back() {
        if (sectioned && !hub) {
            hub = true;
            slideX = -30;
            slideY = 0;
            swap.restart();
        }
    }

    property real pageT: 1
    property real pageX: 0
    property real pageY: 0
    property real pageScale: 1
    SequentialAnimation {
        id: swap
        NumberAnimation {
            target: win
            property: "pageT"
            to: 0
            duration: Theme.anim.fast
            easing.type: Easing.InCubic
        }
        ScriptAction {
            script: {
                win.shownPage = win.page;
                win.shownHub = win.hub;
                win.pageScale = Theme.settings.fadeThroughScale;
                win.pageX = win.slideX;
                win.pageY = win.slideY;
                flick.scrollTo(0, false);
            }
        }
        ParallelAnimation {
            NumberAnimation {
                target: win
                property: "pageX"
                to: 0
                duration: Theme.anim.medium
                easing.type: Easing.OutCubic
            }
            NumberAnimation {
                target: win
                property: "pageY"
                to: 0
                duration: Theme.anim.medium
                easing.type: Easing.OutCubic
            }
            NumberAnimation {
                target: win
                property: "pageT"
                to: 1
                duration: Theme.anim.medium
                easing.type: Easing.BezierSpline
                easing.bezierCurve: Theme.anim.standard
            }
            NumberAnimation {
                target: win
                property: "pageScale"
                to: 1
                duration: Theme.anim.medium
                easing.type: Easing.BezierSpline
                easing.bezierCurve: Theme.anim.emphasizedDecel
            }
        }
    }

    property string seekTitle: ""
    function jump(key, title) {
        go(pages.findIndex(p => p.key === key));
        seekTitle = title;
        if (title)
            seek.restart();
    }
    function findRow(item, title) {
        if (!item)
            return null;
        if (item.title === title && item.width > 0 && item.visible)
            return item;
        for (const c of item.children) {
            const f = findRow(c, title);
            if (f)
                return f;
        }
        return null;
    }
    Timer {
        id: seek
        interval: 90
        repeat: true
        property int tries: 0
        onRunningChanged: if (running)
                              tries = 0
        onTriggered: {
            if (++tries > 25) {
                stop();
                return;
            }
            if (swap.running || !pageLoader.item)
                return;
            const row = win.findRow(pageLoader.item, win.seekTitle);
            if (!row)
                return;
            stop();
            const p = row.mapToItem(flick.contentItem, 0, 0);
            flick.scrollTo(p.y - flick.height * 0.3);
            glow.x = p.x;
            glow.y = p.y;
            glow.width = row.width;
            glow.height = row.height;
            glow.radius = Math.min(row.height / 2, 22);
            glowPulse.restart();
        }
    }

    function openSearch(seed) {
        const p = rail.pill.mapToItem(content, 0, 0);
        search.from = Qt.rect(p.x, p.y, rail.pill.width, rail.pill.height);
        search.to = Qt.rect(panel.x, panel.y, panel.width, panel.height);
        search.show(seed);
    }

    Item {
        id: content
        anchors.fill: parent
        focus: true

        TapHandler {
            gesturePolicy: TapHandler.DragThreshold
            onPressedChanged: {
                if (!pressed || search.open)
                    return;
                const f = win.activeFocusItem;
                if (!f || f === content || f.cursorPosition === undefined)
                    return;
                const p = f.mapFromItem(content, point.position.x, point.position.y);
                if (p.x < -4 || p.y < -4 || p.x > f.width + 4 || p.y > f.height + 4)
                    content.forceActiveFocus();
            }
        }

        Keys.onPressed: e => {
            if (e.key === Qt.Key_Escape) {
                search.open ? search.hide() : win.sectioned && !win.hub ? win.back() : (win.visible = false);
            } else if ((e.modifiers & Qt.ControlModifier) && e.key === Qt.Key_F)
                openSearch("");
            else if (e.key === Qt.Key_Slash)
                openSearch("");
            else if (e.key === Qt.Key_Up)
                win.go(win.page - 1);
            else if (e.key === Qt.Key_Down)
                win.go(win.page + 1);
            else if (!(e.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) && e.text.length === 1 && e.text.charCodeAt(
                         0) > 32 && e.text.charCodeAt(0) !== 127)
                openSearch(e.text);
            else
                return;
            e.accepted = true;
        }

        Rail {
            id: rail
            anchors {
                left: parent.left
                top: parent.top
                bottom: parent.bottom
                margins: Theme.spacing.md
            }
            width: Theme.settings.railWidth
            pages: win.tabs
            current: win.tabIndex

            searchOpen: search.open
            onSearchRequested: win.openSearch("")
            onSelected: i => win.goTab(i)
        }

        Rectangle {
            id: panel
            anchors {
                left: rail.right
                right: parent.right
                top: parent.top
                bottom: parent.bottom
                margins: Theme.spacing.md
            }
            radius: Theme.radius.large
            color: Colors.surfaceContainerLow
            layer.enabled: true
            layer.effect: MultiEffect {
                maskEnabled: true
                maskInverted: true
                maskSource: bite
                maskThresholdMin: 0.5
                maskSpreadAtMin: 1
            }

            SmoothFlickable {
                id: flick
                anchors.fill: parent
                contentHeight: body.implicitHeight + Theme.settings.padding * 2

                HoverHandler {
                    id: bodyHover
                }

                Rectangle {
                    id: glow
                    z: 10
                    color: "transparent"
                    border.width: 3
                    border.color: Colors.primary
                    opacity: 0
                    SequentialAnimation {
                        id: glowPulse
                        NumberAnimation {
                            target: glow
                            property: "opacity"
                            to: 1
                            duration: 160
                        }
                        SequentialAnimation {
                            loops: 2
                            NumberAnimation {
                                target: glow
                                property: "opacity"
                                to: 0.35
                                duration: 380
                                easing.type: Easing.InOutSine
                            }
                            NumberAnimation {
                                target: glow
                                property: "opacity"
                                to: 1
                                duration: 380
                                easing.type: Easing.InOutSine
                            }
                        }
                        PauseAnimation {
                            duration: 500
                        }
                        NumberAnimation {
                            target: glow
                            property: "opacity"
                            to: 0
                            duration: 600
                        }
                    }
                    Rectangle {
                        anchors.fill: parent
                        radius: parent.radius
                        color: Colors.primary
                        opacity: 0.08
                    }
                }

                ColumnLayout {
                    id: body
                    x: Theme.settings.padding
                    y: Theme.settings.padding
                    width: flick.width - Theme.settings.padding * 2
                    spacing: Theme.spacing.xl
                    opacity: win.pageT
                    scale: win.pageScale
                    transform: Translate {
                        x: win.pageX
                        y: win.pageY
                    }
                    transformOrigin: Item.Top

                    RowLayout {
                        Layout.fillWidth: true
                        Layout.rightMargin: Theme.settings.notch - Theme.settings.padding + Theme.spacing.sm
                        spacing: Theme.spacing.lg
                        IconButton {
                            visible: win.sectioned && !win.shownHub
                            icon: "arrow_back"
                            kind: "tonal"
                            onClicked: win.back()
                        }
                        MaterialShape {
                            Layout.preferredWidth: Theme.settings.headerShapeSize
                            Layout.preferredHeight: Theme.settings.headerShapeSize
                            implicitSize: Theme.settings.headerShapeSize
                            shape: win.shownHub ? win.tabs[win.tabIndex].shape : win.current.shape
                            color: Colors.primaryContainer
                            animationDuration: Theme.anim.island
                            animationEasing.type: Easing.OutBack
                            animationEasing.overshoot: Theme.anim.overshoot
                            NumberAnimation on rotation {
                                from: 0
                                to: 360
                                duration: 30000
                                loops: Animation.Infinite
                                running: win.visible
                            }
                            Icon {
                                anchors.centerIn: parent
                                rotation: -parent.rotation
                                name: win.shownHub ? win.tabs[win.tabIndex].icon : win.current.icon
                                fill: 1
                                font.pixelSize: 30
                                color: Colors.textOnPrimaryContainer
                            }
                        }
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 2
                            Txt {
                                visible: win.sectioned && !win.shownHub
                                HoverHandler {
                                    id: crumbHover
                                    cursorShape: Qt.PointingHandCursor
                                }
                                TapHandler {
                                    onTapped: win.back()
                                }
                                font.underline: crumbHover.hovered
                                text: win.tabs[win.tabIndex].title.toUpperCase()
                                font.pixelSize: Theme.font.small
                                font.weight: Font.Bold
                                font.letterSpacing: 1.5
                                color: Colors.primary
                            }
                            Txt {
                                text: win.shownHub ? win.tabs[win.tabIndex].title : win.current.title
                                font.pixelSize: 30
                                font.weight: Font.Bold
                            }
                            Txt {
                                Layout.fillWidth: true
                                text: win.shownHub ? win.tabs[win.tabIndex].subtitle : win.current.subtitle
                                color: Colors.textOnSurfaceVariant
                                elide: Text.ElideRight
                            }
                        }
                    }

                    Group {
                        visible: win.shownHub
                        title: win.tabPages.length + " pages"
                        Repeater {
                            model: win.shownHub ? win.tabPages : []
                            SettingRow {
                                required property var modelData
                                icon: modelData.icon
                                title: modelData.title
                                subtitle: modelData.subtitle
                                clickable: true
                                onClicked: win.openSub(modelData.index)
                                Icon {
                                    anchors.verticalCenter: parent.verticalCenter
                                    name: "chevron_right"
                                    font.pixelSize: 24
                                    color: Colors.textOnSurfaceVariant
                                }
                            }
                        }
                    }

                    Rectangle {
                        visible: win.current.preview === true && !win.shownHub
                        Layout.fillWidth: true
                        implicitHeight: preview.height + 24
                        radius: Theme.radius.large
                        color: Colors.surfaceContainer
                        ScreenPreview {
                            id: preview
                            x: 12
                            y: 12
                            width: Math.min(parent.width * 0.62, 520)
                            height: implicitHeight
                            part: win.previewPart
                        }
                        Column {
                            anchors {
                                left: preview.right
                                leftMargin: Theme.spacing.lg
                                right: parent.right
                                rightMargin: Theme.spacing.lg
                                verticalCenter: parent.verticalCenter
                            }
                            spacing: 6
                            Icon {
                                name: win.previewPart !== "" ? "visibility" : "touch_app"
                                fill: 1
                                font.pixelSize: 22
                                color: Colors.primary
                            }
                            Txt {
                                width: parent.width
                                wrapMode: Text.Wrap
                                text: win.previewPart !== "" ? "Showing your " + win.current.title.toLowerCase() + " live" :
                                                               "Your screen, live"
                                font.weight: Font.DemiBold
                            }
                            Txt {
                                width: parent.width
                                wrapMode: Text.Wrap
                                text: "Point at a setting below and its part lights up here. Changes apply the moment you make them."
                                font.pixelSize: Theme.font.small
                                color: Colors.textOnSurfaceVariant
                            }
                        }
                    }

                    Loader {
                        id: pageLoader
                        visible: !win.shownHub
                        Layout.fillWidth: true
                        source: win.current.source
                        onLoaded: item.host = win
                    }
                }
            }
        }

        Item {
            id: bite
            x: panel.x
            y: panel.y
            width: panel.width
            height: panel.height
            visible: false
            layer.enabled: true
            Shape {
                id: notch
                readonly property real n: Theme.settings.notch
                readonly property real f: Theme.settings.notchRadius
                readonly property real rn: Theme.settings.notch / 2 - 4
                x: bite.width - n - f
                y: 0
                width: n + f
                height: n + f
                preferredRendererType: Shape.CurveRenderer
                ShapePath {
                    strokeWidth: -1
                    fillColor: "white"
                    startX: 0
                    startY: 0
                    PathArc {
                        x: notch.f
                        y: notch.f
                        radiusX: notch.f
                        radiusY: notch.f
                    }
                    PathLine {
                        x: notch.f
                        y: notch.n - notch.rn
                    }
                    PathArc {
                        x: notch.f + notch.rn
                        y: notch.n
                        radiusX: notch.rn
                        radiusY: notch.rn
                        direction: PathArc.Counterclockwise
                    }
                    PathLine {
                        x: notch.width - notch.f
                        y: notch.n
                    }
                    PathArc {
                        x: notch.width
                        y: notch.height
                        radiusX: notch.f
                        radiusY: notch.f
                    }
                    PathLine {
                        x: notch.width
                        y: 0
                    }
                    PathLine {
                        x: 0
                        y: 0
                    }
                }
            }
        }

        Item {
            readonly property real size: Theme.settings.notch - Theme.spacing.md
            x: panel.x + panel.width - Theme.settings.notch + (Theme.settings.notch - size) / 2 + 4
            y: panel.y + (Theme.settings.notch - size) / 2 - 4
            width: size
            height: size
            MaterialShape {
                id: closeShape
                anchors.fill: parent
                implicitSize: parent.size
                shape: closeMouse.pressed ? MaterialShape.Circle : closeMouse.containsMouse ? MaterialShape.Cookie9Sided :
                                                                                              MaterialShape.Cookie6Sided

                color: closeMouse.containsMouse ? Colors.errorContainer : Colors.surfaceContainerHigh
                rotation: closeMouse.containsMouse ? 60 : 0
                scale: closeMouse.pressed ? 0.86 : 1
                animationDuration: Theme.anim.island
                animationEasing.type: Easing.OutBack
                Behavior on color {
                    ColorAnimation {
                        duration: Theme.anim.fast
                    }
                }
                Behavior on rotation {
                    Anim {
                        type: "island"
                    }
                }
                Behavior on scale {
                    Anim {
                        type: "fast"
                    }
                }
            }
            Icon {
                anchors.centerIn: parent
                name: "close"
                font.pixelSize: 24
                rotation: -closeShape.rotation
                color: closeMouse.containsMouse ? Colors.textOnErrorContainer : Colors.textOnSurface
                Behavior on color {
                    ColorAnimation {
                        duration: Theme.anim.fast
                    }
                }
            }
            MouseArea {
                id: closeMouse
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: win.visible = false
            }
        }

        SearchPalette {
            id: search
            anchors.fill: parent
            pages: win.pages
            onJump: (key, title) => win.jump(key, title)
            onClosed: content.forceActiveFocus()
        }
    }
}
