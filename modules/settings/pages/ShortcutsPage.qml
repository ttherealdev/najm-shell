import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Io
import ".."
import "../../../components"
import "../../../services"
import "../../../theme"

ColumnLayout {
    id: page
    property var host
    spacing: Theme.spacing.xl

    readonly property string cli: Quickshell.shellDir + "/cli/target/release/najm"
    property var info: ({
                            groups: [],
                            binds: [],
                            conflicts: []
                        })
    property string query: ""
    property string recording: ""
    property int recordingSlot: -1
    property string checkText: ""

    function load() {
        reader.running = true;
    }
    Component.onCompleted: load()
    Process {
        id: reader
        command: [page.cli, "hypr", "binds", "--json"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    page.info = JSON.parse(text);
                } catch (e) {}
            }
        }
    }
    function run(args) {
        const p = Qt.createQmlObject('import Quickshell.Io; Process {}', page);
        p.command = [cli].concat(args);
        p.exited.connect(() => {
            page.load();
            p.destroy();
        });
        p.running = true;
    }
    function setKeys(id, keys) {
        run(["hypr", "bind", id].concat(keys));
    }
    function reset(id) {
        run(["hypr", "bind", id, "--reset"]);
    }
    function conflictFor(key) {
        const n = norm(key);
        return info.conflicts.find(c => norm(c.keys) === n);
    }
    function norm(k) {
        const p = k.split("+").map(s => s.trim()).filter(s => s);
        const last = (p.pop() ?? "").toLowerCase();
        return p.map(s => s.toUpperCase()).sort().concat([last]).join("+");
    }

    function pretty(k) {
        const names = {
            SUPER: "Super",
            SHIFT: "Shift",
            CTRL: "Ctrl",
            ALT: "Alt",
            "mouse:272": "Left drag",
            "mouse:273": "Right drag",
            mouse_down: "Scroll down",
            mouse_up: "Scroll up",
            "{ws}": "1…0",
            Return: "Enter",
            Escape: "Esc",
            Page_Down: "PgDn",
            Page_Up: "PgUp",
            bracketleft: "[",
            bracketright: "]",
            Backslash: "\\",
            Slash: "/",
            Comma: ",",
            Period: ".",
            Minus: "−",
            Equal: "=",
            grave: "`",
            Left: "←",
            Right: "→",
            Up: "↑",
            Down: "↓",
            XF86AudioRaiseVolume: "Vol +",
            XF86AudioLowerVolume: "Vol −",
            XF86AudioMute: "Mute",
            XF86AudioMicMute: "Mic mute",
            XF86AudioPlay: "Play",
            XF86AudioPause: "Pause",
            XF86AudioNext: "Next",
            XF86AudioPrev: "Prev",
            XF86MonBrightnessUp: "Bright +",
            XF86MonBrightnessDown: "Bright −"
        };
        return k.split("+").map(s => s.trim()).filter(s => s).map(s => names[s] ?? names[s.toUpperCase()] ?? s);
    }

    function startRecording(id, slot) {
        recording = id;
        recordingSlot = slot;
        Hypr.dispatch(`hl.dsp.submap("najm_rec")`, "submap najm_rec");
        catcher.forceActiveFocus();
        safety.restart();
    }
    function stopRecording() {
        if (!recording)
            return;
        recording = "";
        Hypr.dispatch(`hl.dsp.submap("reset")`, "submap reset");
        safety.stop();
    }
    Component.onDestruction: stopRecording()
    Timer {
        id: safety
        interval: 15000
        onTriggered: page.stopRecording()
    }

    readonly property var keyNames: ({
                                         [Qt.Key_Return]: "Return",
                                         [Qt.Key_Enter]: "Return",
                                         [Qt.Key_Space]: "Space",
                                         [Qt.Key_Tab]: "TAB",
                                         [Qt.Key_Backtab]: "TAB",
                                         [Qt.Key_Escape]: "Escape",
                                         [Qt.Key_Backspace]: "Backspace",
                                         [Qt.Key_Delete]: "Delete",
                                         [Qt.Key_Insert]: "Insert",
                                         [Qt.Key_Home]: "Home",
                                         [Qt.Key_End]: "End",
                                         [Qt.Key_PageUp]: "Page_Up",
                                         [Qt.Key_PageDown]: "Page_Down",
                                         [Qt.Key_Left]: "Left",
                                         [Qt.Key_Right]: "Right",
                                         [Qt.Key_Up]: "Up",
                                         [Qt.Key_Down]: "Down",
                                         [Qt.Key_Print]: "Print",
                                         [Qt.Key_Slash]: "Slash",
                                         [Qt.Key_Backslash]: "Backslash",
                                         [Qt.Key_Comma]: "Comma",
                                         [Qt.Key_Period]: "Period",
                                         [Qt.Key_Minus]: "Minus",
                                         [Qt.Key_Equal]: "Equal",
                                         [Qt.Key_BracketLeft]: "bracketleft",
                                         [Qt.Key_BracketRight]: "bracketright",
                                         [Qt.Key_QuoteLeft]: "grave",
                                         [Qt.Key_Apostrophe]: "apostrophe",
                                         [Qt.Key_Semicolon]: "semicolon"
                                     })
    function keyName(e) {
        if (keyNames[e.key])
            return keyNames[e.key];
        if (e.key >= Qt.Key_F1 && e.key <= Qt.Key_F24)
            return "F" + (e.key - Qt.Key_F1 + 1);
        if (e.key >= Qt.Key_A && e.key <= Qt.Key_Z)
            return String.fromCharCode(e.key);
        if (e.key >= Qt.Key_0 && e.key <= Qt.Key_9)
            return String.fromCharCode(e.key);
        return "";
    }
    Item {
        id: catcher
        width: 0
        height: 0
        focus: page.recording !== ""
        Keys.onPressed: e => {
            e.accepted = true;
            if ([Qt.Key_Meta, Qt.Key_Super_L, Qt.Key_Super_R, Qt.Key_Shift, Qt.Key_Control, Qt.Key_Alt, Qt.Key_AltGr].includes(e.key))
                return;
            const mods = [];
            if (e.modifiers & Qt.MetaModifier)
                mods.push("SUPER");
            if (e.modifiers & Qt.ControlModifier)
                mods.push("CTRL");
            if (e.modifiers & Qt.ShiftModifier)
                mods.push("SHIFT");
            if (e.modifiers & Qt.AltModifier)
                mods.push("ALT");

            if (!mods.length && e.key === Qt.Key_Escape) {
                page.stopRecording();
                return;
            }
            const b = page.info.binds.find(x => x.id === page.recording);
            if (!mods.length && e.key === Qt.Key_Backspace && b) {
                const keys = b.keys.slice();
                if (page.recordingSlot >= 0)
                    keys.splice(page.recordingSlot, 1);
                page.setKeys(b.id, keys);
                page.stopRecording();
                return;
            }
            const k = page.keyName(e);
            if (!k || !b)
                return;
            const combo = mods.concat([k]).join(" + ");
            const keys = b.keys.slice();
            if (page.recordingSlot >= 0)
                keys[page.recordingSlot] = combo;
            else
                keys.push(combo);
            page.setKeys(b.id, keys);
            page.stopRecording();
        }
    }

    Group {
        title: "Shortcuts"
        note: page.info.conflicts.length ? page.info.conflicts.length + " clash — fix them below" : page.info.binds.length
                                           + " shortcuts · Hyprland config: najm hypr"
        SettingRow {
            icon: "search"
            title: "Find a shortcut"
            subtitle: "By what it does, or its keys"
            extra: Rectangle {
                width: parent ? parent.width : 0
                implicitHeight: 40
                radius: 14
                color: Colors.surfaceContainerHighest
                TextInput {
                    id: search
                    anchors {
                        fill: parent
                        leftMargin: 14
                        rightMargin: 14
                    }
                    verticalAlignment: TextInput.AlignVCenter
                    color: Colors.textOnSurface
                    font.family: Theme.font.family
                    font.pixelSize: Theme.font.normal
                    clip: true
                    onTextChanged: page.query = text.toLowerCase()
                    Txt {
                        anchors.verticalCenter: parent.verticalCenter
                        visible: !parent.text
                        text: "terminal, screenshot, super + q…"
                        color: Colors.textOnSurfaceVariant
                    }
                }
            }
        }
        SettingRow {
            icon: "health_and_safety"
            title: "Check the config"
            subtitle: page.checkText || "Errors, clashing shortcuts, missing apps (najm hypr check)"
            clickable: true
            onClicked: checker.running = true
            IconButton {
                icon: "refresh"
                onClicked: {
                    page.run(["hypr", "reload"]);
                    page.checkText = "Reloaded";
                }
            }
        }
    }
    Process {
        id: checker
        command: ["sh", "-c", '"$1" hypr check 2>&1 | sed "s/\\x1b\\[[0-9;]*m//g" | grep -E "✗|!|All good|problem" | head -4', "sh",
            page.cli]
        stdout: StdioCollector {
            onStreamFinished: page.checkText = text.trim().split("\n").map(s => s.trim()).join("  ·  ") || "All good"
        }
    }

    Repeater {
        model: page.info.groups
        delegate: Group {
            id: grp
            required property var modelData
            readonly property var shown: page.info.binds.filter(b => b.group === modelData && (!page.query || b.desc.toLowerCase().includes(
                                                                                                   page.query) || b.keys.join(
                                                                                                   " ").toLowerCase().includes(page.query)
                                                                                               || b.id.includes(page.query)))
            visible: shown.length > 0
            title: modelData
            Repeater {
                model: grp.shown
                delegate: SettingRow {
                    id: row
                    required property var modelData
                    readonly property bool rec: page.recording === modelData.id
                    icon: ({
                               Shell: "dashboard",
                               Apps: "apps",
                               Windows: "select_window",
                               "Focus & move": "open_with",
                               Workspaces: "view_column",
                               Capture: "screenshot_region",
                               Media: "music_note",
                               "Fn keys": "keyboard_alt",
                               System: "settings_power"
                           })[modelData.group] ?? "keyboard"
                    title: modelData.desc
                    subtitle: rec ? "Press the new shortcut · Esc cancels · Backspace removes it" : modelData.keys.length === 0 ? "Off" :
                                                                                                                                  modelData.changed
                                                                                                                                  ? "Changed by you" :
                                                                                                                                    ""

                    Flow {
                        Layout.maximumWidth: 360
                        spacing: 6
                        layoutDirection: Qt.RightToLeft

                        IconButton {
                            icon: "add"
                            size: 30
                            iconSize: 16
                            visible: !row.rec && !row.modelData.keys.some(k => k.includes("{ws}"))
                            onClicked: page.startRecording(row.modelData.id, -1)
                        }
                        IconButton {
                            icon: "undo"
                            size: 30
                            iconSize: 16
                            visible: row.modelData.changed && !row.rec
                            onClicked: page.reset(row.modelData.id)
                        }
                        Repeater {
                            model: row.rec && row.modelData.keys.length === 0 ? [""] : row.modelData.keys
                            delegate: Rectangle {
                                id: chip
                                required property var modelData
                                required property int index
                                readonly property bool live: row.rec && (page.recordingSlot === index || (page.recordingSlot === -1
                                                                                                          && modelData === ""))
                                readonly property var clash: modelData ? page.conflictFor(modelData) : null
                                width: keyRow.implicitWidth + 12
                                height: 30
                                radius: 10
                                color: live ? Colors.primary : clash ? Colors.errorContainer : chipMa.containsMouse
                                                                       ? Colors.surfaceContainerHighest : Colors.surfaceContainer
                                border.width: live ? 0 : 1
                                border.color: Colors.outlineVariant
                                Behavior on color {
                                    ColorAnimation {
                                        duration: Theme.anim.fast
                                    }
                                }
                                Row {
                                    id: keyRow
                                    anchors.centerIn: parent
                                    spacing: 4
                                    Repeater {
                                        model: chip.live ? ["…"] : page.pretty(chip.modelData)
                                        delegate: Rectangle {
                                            required property var modelData
                                            width: Math.max(22, kt.implicitWidth + 10)
                                            height: 22
                                            radius: 6
                                            color: chip.live ? "transparent" : Colors.surfaceContainerHighest
                                            Txt {
                                                id: kt
                                                anchors.centerIn: parent
                                                text: parent.modelData
                                                font.pixelSize: Theme.font.small
                                                font.weight: Font.DemiBold
                                                color: chip.live ? Colors.textOnPrimary : chip.clash ? Colors.textOnErrorContainer :
                                                                                                       Colors.textOnSurface

                                            }
                                        }
                                    }
                                }
                                MouseArea {
                                    id: chipMa
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    cursorShape: Qt.PointingHandCursor
                                    acceptedButtons: Qt.LeftButton | Qt.RightButton
                                    enabled: !chip.modelData.includes("{ws}")
                                    onClicked: m => {
                                        if (m.button === Qt.RightButton) {
                                            const keys = row.modelData.keys.slice();
                                            keys.splice(chip.index, 1);
                                            page.setKeys(row.modelData.id, keys);
                                        } else
                                            page.startRecording(row.modelData.id, chip.index);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
