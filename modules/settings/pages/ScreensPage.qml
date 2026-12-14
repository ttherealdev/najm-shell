import QtQuick
import QtQuick.Layouts
import ".."
import "../../../components"
import "../../../services"
import "../../../theme"

ColumnLayout {
    id: page
    property var host
    spacing: Theme.spacing.xl

    readonly property var c: Config.look
    Component.onCompleted: {
        Display.refresh();
        Display.probe();
    }

    property string chosen: ""
    readonly property var mon: Display.monitors.find(m => m.name === chosen) ?? Display.monitors.find(m => m.name === Display.focused)
                               ?? Display.monitors[0] ?? null
    readonly property string out: mon?.name ?? ""
    readonly property string method: out ? Display.methodOf(out) : "gamma"
    readonly property bool external: out !== "" && out !== Display.internal

    function drag(d) {
        if (page.host)
            page.host.dragging = d;
    }

    // ── Your screens, to scale ─────────────────────────────────────────
    Rectangle {
        Layout.fillWidth: true
        implicitHeight: 190
        radius: Theme.radius.large
        color: Colors.surfaceContainer
        clip: true
        Item {
            id: arr
            anchors.fill: parent
            anchors.margins: 24
            readonly property var box: {
                const ms = Display.monitors.filter(m => !m.disabled);
                if (!ms.length)
                    return {
                        x0: 0,
                        y0: 0,
                        k: 1,
                        ox: 0,
                        oy: 0
                    };
                const sz = m => (m.transform % 2 ? [m.height, m.width] : [m.width, m.height]).map(v => v / m.scale);
                let x0 = 1e9, y0 = 1e9, x1 = -1e9, y1 = -1e9;
                for (const m of ms) {
                    const [w, h] = sz(m);
                    x0 = Math.min(x0, m.x);
                    y0 = Math.min(y0, m.y);
                    x1 = Math.max(x1, m.x + w);
                    y1 = Math.max(y1, m.y + h);
                }
                const k = Math.min(width / (x1 - x0), height / (y1 - y0));
                return {
                    x0,
                    y0,
                    k,
                    ox: (width - (x1 - x0) * k) / 2,
                    oy: (height - (y1 - y0) * k) / 2,
                    sz
                };
            }
            Repeater {
                model: Display.monitors.filter(m => !m.disabled)
                Rectangle {
                    id: scr
                    required property var modelData
                    readonly property bool on: modelData.name === page.out
                    readonly property var s: arr.box.sz ? arr.box.sz(modelData) : [1, 1]
                    x: arr.box.ox + (modelData.x - arr.box.x0) * arr.box.k + 3
                    y: arr.box.oy + (modelData.y - arr.box.y0) * arr.box.k + 3
                    width: s[0] * arr.box.k - 6
                    height: s[1] * arr.box.k - 6
                    radius: 14
                    color: on ? Colors.primaryContainer : Colors.surfaceContainerHigh
                    border.width: on ? 2 : 0
                    border.color: Colors.primary
                    // Brightness and night light, roughly as they look
                    Rectangle {
                        anchors.fill: parent
                        radius: parent.radius
                        color: "#000000"
                        opacity: (1 - Display.level(scr.modelData.name)) * 0.6
                    }
                    Rectangle {
                        anchors.fill: parent
                        radius: parent.radius
                        color: "#ff8a2a"
                        opacity: Night.amount * (6500 - Config.night.temperature) / 6500 * 0.35
                    }
                    Column {
                        anchors.centerIn: parent
                        spacing: 2
                        Txt {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: scr.modelData.name
                            font.weight: Font.Bold
                            color: scr.on ? Colors.textOnPrimaryContainer : Colors.textOnSurface
                        }
                        Txt {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: scr.modelData.width + " × " + scr.modelData.height + " · " + Math.round(scr.modelData.refreshRate) + " Hz"
                                  + (scr.modelData.scale !== 1 ? " · " + scr.modelData.scale + "×" : "")
                            font.pixelSize: Theme.font.small
                            color: scr.on ? Colors.textOnPrimaryContainer : Colors.textOnSurfaceVariant
                        }
                        Txt {
                            anchors.horizontalCenter: parent.horizontalCenter
                            text: (scr.modelData.make + " " + scr.modelData.model).trim()
                            font.pixelSize: Theme.font.small - 1
                            color: scr.on ? Colors.textOnPrimaryContainer : Colors.textOnSurfaceVariant
                            opacity: 0.8
                        }
                    }
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: page.chosen = scr.modelData.name
                    }
                }
            }
        }
    }

    // Waiting for a yes after a change
    Rectangle {
        visible: Display.pending !== null
        Layout.fillWidth: true
        implicitHeight: 64
        radius: Theme.radius.large
        color: Colors.tertiaryContainer
        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 18
            anchors.rightMargin: 12
            spacing: 10
            Icon {
                name: "timer"
                font.pixelSize: 22
                color: Colors.textOnTertiaryContainer
            }
            Txt {
                Layout.fillWidth: true
                text: "Keep these settings? Going back in " + Display.countdown + " s"
                font.weight: Font.DemiBold
                color: Colors.textOnTertiaryContainer
            }
            Btn {
                text: "Go back"
                onClicked: Display.revert()
            }
            Btn {
                text: "Keep"
                strong: true
                onClicked: Display.keep()
            }
        }
    }

    Group {
        title: "Brightness"
        note: page.mon ? page.out + " · " + Display.methodName(page.method) : ""
        SliderSetting {
            enabled: page.out !== ""
            icon: "brightness_6"
            title: "Brightness"
            subtitle: page.method === "gamma" ? "Dims the picture in software: the backlight stays the same" : page.method === "ddc" ?
                                                    "Sets the monitor's own brightness, like its buttons do" : "The screen's backlight"
            from: page.method === "gamma" ? 0.2 : 0.01
            to: 1
            step: 0.01
            shownScale: 100
            unit: "%"
            resetTo: 1
            value: Display.level(page.out)
            onMoved: v => Display.setLevel(page.out, v, true)
            onDraggingChanged: page.drag(dragging)
        }
        SettingRow {
            icon: "settings_brightness"
            title: "How"
            subtitle: Display.cfg.brightnessMode === "auto" ? "The best this screen has: backlight, then the monitor itself, then software" :
                                                             Display.cfg.brightnessMode === "gamma" ? "Always dim in software" :
                                                                                                       "Only the hardware way"
            Segmented {
                value: Display.cfg.brightnessMode === "auto" ? "auto" : Display.cfg.brightnessMode === "gamma" ? "gamma" : "hw"
                options: [
                    {
                        key: "auto",
                        name: "Auto"
                    },
                    {
                        key: "hw",
                        name: "Hardware"
                    },
                    {
                        key: "gamma",
                        name: "Software"
                    }
                ]
                onPicked: k => Display.cfg.brightnessMode = k === "hw" ? (page.external ? "ddc" : "backlight") : k
            }
        }
        SettingRow {
            visible: page.external && Display.ddc[page.out] === undefined && !Display.probing
            icon: "info"
            title: Display.hasDdcutil ? "This monitor didn't answer over DDC/CI" : "Real monitor brightness needs ddcutil"
            subtitle: Display.hasDdcutil ? "Turn DDC/CI on in the monitor's own menu, then look again" :
                                           "NixOS: hardware.i2c.enable = true, add ddcutil, and your user to the i2c group. Until then it dims in software"
            clickable: true
            onClicked: Display.probe()
            Icon {
                name: "refresh"
                font.pixelSize: 20
                color: Colors.textOnSurfaceVariant
            }
        }
        SliderSetting {
            icon: "keyboard"
            title: "Brightness keys step"
            from: 1
            to: 20
            step: 1
            unit: "%"
            resetTo: 5
            value: Display.cfg.step
            onMoved: v => Display.cfg.step = v
            onDraggingChanged: page.drag(dragging)
        }
    }

    Group {
        visible: Plugins.on("night")
        title: "Night light"
        SettingRow {
            icon: "nightlight"
            title: "Night light"
            subtitle: Night.label + (Night.active ? " · " + Night.temperature + " K" : "")
            clickable: true
            onClicked: if (page.host)
                           page.host.openSub(page.host.pages.findIndex(p => p.key === "night"))
            Icon {
                name: "chevron_right"
                font.pixelSize: 22
                color: Colors.textOnSurfaceVariant
            }
        }
    }

    Group {
        visible: page.mon !== null
        title: "Mode"
        note: "Changes wait " + Display.pendingFor + " s for a yes, then go back by themselves"
        SettingRow {
            icon: "aspect_ratio"
            title: "Resolution"
            subtitle: page.mon ? page.mon.width + " × " + page.mon.height : ""
            extra: Chips {
                options: {
                    const seen = {}, out = [];
                    for (const m of page.mon?.modes ?? []) {
                        const k = m.w + "x" + m.h;
                        if (!seen[k]) {
                            seen[k] = true;
                            out.push({
                                         key: k,
                                         name: m.w + " × " + m.h
                                     });
                        }
                    }
                    return out;
                }
                value: page.mon ? page.mon.width + "x" + page.mon.height : ""
                onPicked: k => {
                    const best = page.mon.modes.filter(m => m.w + "x" + m.h === k).sort((a, b) => b.hz - a.hz)[0];
                    Display.configure(page.out, {
                                          mode: k + "@" + best.hz.toFixed(2)
                                      });
                }
            }
        }
        SettingRow {
            icon: "speed"
            title: "Refresh rate"
            subtitle: page.mon ? Number(page.mon.refreshRate).toFixed(2) + " Hz" : ""
            extra: Chips {
                options: (page.mon?.modes ?? []).filter(m => m.w === page.mon.width && m.h === page.mon.height).map(m => ({
                                                                                                                    key: m.hz.toFixed(2),
                                                                                                                    name: m.hz.toFixed(
                                                                                                                              m.hz % 1 ? 2 : 0)
                                                                                                                    + " Hz"
                                                                                                                }))
                value: page.mon ? Number(page.mon.refreshRate).toFixed(2) : ""
                onPicked: k => Display.configure(page.out, {
                                                     mode: page.mon.width + "x" + page.mon.height + "@" + k
                                                 })
            }
        }
        SettingRow {
            icon: "zoom_in"
            title: "Scale"
            subtitle: "Bigger text and controls on high-density screens"
            extra: Chips {
                options: [1, 1.25, 1.5, 1.75, 2].map(v => ({
                                                              key: String(v),
                                                              name: Math.round(v * 100) + "%"
                                                          }))
                value: page.mon ? String(page.mon.scale) : ""
                onPicked: k => Display.configure(page.out, {
                                                     scale: +k
                                                 })
            }
        }
        SettingRow {
            icon: "screen_rotation"
            title: "Rotation"
            Segmented {
                value: page.mon ? String(page.mon.transform % 4) : "0"
                options: [
                    {
                        key: "0",
                        name: "Normal"
                    },
                    {
                        key: "1",
                        name: "90°"
                    },
                    {
                        key: "2",
                        name: "180°"
                    },
                    {
                        key: "3",
                        name: "270°"
                    }
                ]
                onPicked: k => Display.configure(page.out, {
                                                     transform: +k
                                                 })
            }
        }
        ToggleRow {
            visible: page.mon?.hardwareDetails?.vrrCapable ?? false
            icon: "motion_blur"
            title: "Variable refresh rate"
            subtitle: "FreeSync / G-Sync: smoother games, no tearing"
            checked: page.mon?.vrr ?? false
            onToggled: Display.configure(page.out, {
                                             vrr: page.mon.vrr ? 0 : 1
                                         })
        }
        SettingRow {
            visible: Display.monitors.length > 1 && page.mon !== null
            icon: "view_quilt"
            title: "Place it"
            subtitle: "Next to " + (Display.monitors.find(m => m.name !== page.out)?.name ?? "")
            Segmented {
                options: [
                    {
                        key: "left",
                        name: "Left"
                    },
                    {
                        key: "right",
                        name: "Right"
                    },
                    {
                        key: "above",
                        name: "Above"
                    },
                    {
                        key: "below",
                        name: "Below"
                    }
                ]
                onPicked: k => {
                    const o = Display.monitors.find(m => m.name !== page.out);
                    const me = page.mon;
                    const ow = (o.transform % 2 ? o.height : o.width) / o.scale, oh = (o.transform % 2 ? o.width : o.height) / o.scale;
                    const mw = (me.transform % 2 ? me.height : me.width) / me.scale, mh = (me.transform % 2 ? me.width : me.height) / me.scale;
                    const p = k === "left" ? [o.x - mw, o.y] : k === "right" ? [o.x + ow, o.y] : k === "above" ? [o.x, o.y - mh] : [o.x, o.y
                                                                                                                                    + oh];
                    Display.configure(page.out, {
                                          position: Math.round(p[0]) + "x" + Math.round(p[1])
                                      });
                }
            }
        }
    }

    Group {
        title: "Cursor"
        note: "Bibata Modern · switches with dark and light"
        SettingRow {
            icon: "arrow_selector_tool"
            title: "Style"
            subtitle: page.c.cursor === "auto" ? "White on dark themes, black on light ones" : page.c.cursor.replace("Bibata-", "").replace(
                                                     /-/g, " ")
            extra: Item {
                width: parent ? parent.width : 0
                implicitHeight: cursorChips.implicitHeight
                Flow {
                    id: cursorChips
                    width: parent.width
                    spacing: 8
                    Repeater {
                        model: [
                            {
                                k: "auto",
                                t: "Follow dark / light",
                                i: "contrast"
                            },
                            {
                                k: "Bibata-Modern-Ice",
                                t: "Ice (white)",
                                i: "light_mode"
                            },
                            {
                                k: "Bibata-Modern-Classic",
                                t: "Classic (black)",
                                i: "dark_mode"
                            },
                            {
                                k: "Bibata-Modern-Amber",
                                t: "Amber",
                                i: "wb_sunny"
                            },
                            {
                                k: "Bibata-Original-Ice",
                                t: "Sharp white",
                                i: "change_history"
                            },
                            {
                                k: "Bibata-Original-Classic",
                                t: "Sharp black",
                                i: "change_history"
                            }
                        ]
                        delegate: Rectangle {
                            required property var modelData
                            readonly property bool on: page.c.cursor === modelData.k
                            width: crow.implicitWidth + 24
                            height: 38
                            radius: on ? 12 : 19
                            color: on ? Colors.primary : cmm.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainer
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
                                id: crow
                                anchors.centerIn: parent
                                spacing: 6
                                Icon {
                                    name: parent.parent.modelData.i
                                    font.pixelSize: 16
                                    anchors.verticalCenter: parent.verticalCenter
                                    color: parent.parent.on ? Colors.textOnPrimary : Colors.textOnSurfaceVariant
                                }
                                Txt {
                                    text: parent.parent.modelData.t
                                    font.weight: Font.DemiBold
                                    anchors.verticalCenter: parent.verticalCenter
                                    color: parent.parent.on ? Colors.textOnPrimary : Colors.textOnSurface
                                }
                            }
                            MouseArea {
                                id: cmm
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: {
                                    page.c.cursor = parent.modelData.k;
                                    Wallpaper.themeApps();
                                }
                            }
                        }
                    }
                }
            }
        }
        SliderSetting {
            icon: "format_size"
            title: "Size"
            from: 16
            to: 48
            step: 4
            unit: " px"
            value: page.c.cursorSize
            onMoved: v => page.c.cursorSize = v
            onDraggingChanged: {
                if (host)
                    host.dragging = dragging;
                if (!dragging)
                    Wallpaper.themeApps();
            }
        }
    }


    component Btn: Rectangle {
        id: btn
        property string text
        property bool strong: false
        signal clicked
        implicitWidth: bt.implicitWidth + 32
        implicitHeight: 40
        radius: 20
        color: strong ? Colors.textOnTertiaryContainer : bm.containsMouse ? Qt.alpha(Colors.textOnTertiaryContainer, 0.12) : "transparent"
        border.width: strong ? 0 : 1
        border.color: Colors.textOnTertiaryContainer
        Txt {
            id: bt
            anchors.centerIn: parent
            text: btn.text
            font.weight: Font.DemiBold
            color: btn.strong ? Colors.tertiaryContainer : Colors.textOnTertiaryContainer
        }
        MouseArea {
            id: bm
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: btn.clicked()
        }
    }
    component Chips: Flow {
        id: chips
        property var options: []
        property string value: ""
        signal picked(string key)
        width: parent ? parent.width : 400
        spacing: 8
        Repeater {
            model: chips.options
            Rectangle {
                id: chip
                required property var modelData
                readonly property bool on: chips.value === modelData.key
                width: cl.implicitWidth + 26
                height: 36
                radius: on ? 12 : 18
                color: on ? Colors.primary : chm.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainer
                Behavior on radius {
                    Anim {
                        type: "island"
                    }
                }
                Txt {
                    id: cl
                    anchors.centerIn: parent
                    text: chip.modelData.name
                    font.weight: Font.DemiBold
                    color: chip.on ? Colors.textOnPrimary : Colors.textOnSurface
                }
                MouseArea {
                    id: chm
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: if (!chip.on)
                                   chips.picked(chip.modelData.key)
                }
            }
        }
    }
}
