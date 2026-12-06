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

    Component.onCompleted: Keyboard.wanted++
    Component.onDestruction: Keyboard.wanted--

    property bool adding: false
    property string query: ""
    property string openLayout: ""

    Group {
        title: "Layouts"
        note: Keyboard.active ? "On now: " + Keyboard.active : ""
        Repeater {
            model: Keyboard.layouts
            SettingRow {
                required property var modelData
                required property int index
                readonly property bool on: index === Keyboard.activeIndex
                icon: on ? "radio_button_checked" : "language"
                title: Keyboard.nameOf(modelData)
                subtitle: (modelData.layout + (modelData.variant ? " · " + modelData.variant : "")) + (on ? "  ·  in use" :
                                                                                                            "  ·  click to use")

                clickable: true
                onClicked: Keyboard.use(index)
                Row {
                    spacing: 4
                    IconButton {
                        icon: "arrow_upward"
                        visible: index > 0
                        onClicked: Keyboard.moveUp(index)
                    }
                    IconButton {
                        icon: "delete"
                        visible: Keyboard.layouts.length > 1
                        onClicked: Keyboard.remove(index)
                    }
                }
            }
        }
        SettingRow {
            icon: page.adding ? "close" : "add"
            title: page.adding ? "Cancel" : "Add a layout"
            subtitle: page.adding ? "" : Keyboard.all.length + " to choose from"
            clickable: true
            onClicked: {
                page.adding = !page.adding;
                page.query = "";
                page.openLayout = "";
            }
        }
    }

    Group {
        visible: page.adding
        title: "Add a layout"
        SettingRow {
            icon: "search"
            title: "Find"
            extra: Rectangle {
                width: parent ? parent.width : 0
                implicitHeight: 40
                radius: 14
                color: Colors.surfaceContainerHighest
                TextInput {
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
                    focus: page.adding
                    onTextChanged: page.query = text.toLowerCase()
                    Txt {
                        anchors.verticalCenter: parent.verticalCenter
                        visible: !parent.text
                        text: "Arabic, French, German, de, ru…"
                        color: Colors.textOnSurfaceVariant
                    }
                }
            }
        }
        Repeater {
            model: page.adding ? Keyboard.all.filter(l => !page.query || l.name.toLowerCase().includes(page.query) || l.code
                                                          === page.query).slice(0, 30) : []
            SettingRow {
                id: lr
                required property var modelData
                icon: "language"
                title: modelData.name
                subtitle: modelData.code + (modelData.variants.length ? "  ·  " + modelData.variants.length + " variants" : "")
                clickable: true
                onClicked: {
                    Keyboard.add(modelData.code, "");
                    page.adding = false;
                }
                IconButton {
                    visible: lr.modelData.variants.length > 0
                    icon: page.openLayout === lr.modelData.code ? "expand_less" : "tune"
                    onClicked: page.openLayout = page.openLayout === lr.modelData.code ? "" : lr.modelData.code
                }
                extra: Item {
                    width: parent ? parent.width : 0
                    implicitHeight: chips_2.implicitHeight
                    visible: page.openLayout === lr.modelData.code
                    Flow {
                        id: chips_2
                        width: parent.width
                        spacing: 6
                        Repeater {
                            model: page.openLayout === lr.modelData.code ? lr.modelData.variants : []
                            delegate: Rectangle {
                                required property var modelData
                                width: vt.implicitWidth + 22
                                height: 32
                                radius: 16
                                color: vm.containsMouse ? Colors.primaryContainer : Colors.surfaceContainerHighest
                                Behavior on color {
                                    ColorAnimation {
                                        duration: Theme.anim.fast
                                    }
                                }
                                Txt {
                                    id: vt
                                    anchors.centerIn: parent
                                    text: parent.modelData.name
                                    font.pixelSize: Theme.font.small
                                }
                                MouseArea {
                                    id: vm
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: {
                                        Keyboard.add(lr.modelData.code, parent.modelData.code);
                                        page.adding = false;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Group {
        title: "Switching"
        SettingRow {
            icon: "swap_horiz"
            title: "Switch with"
            subtitle: (Keyboard.switches.find(s => s.code === Config.keyboard.switchKey)?.name ?? (Config.keyboard.switchKey
                                                                                                   ? Config.keyboard.switchKey :
                                                                                                     "Nothing"))
                      + "  ·  or click the layout in the bar"
            extra: Item {
                width: parent ? parent.width : 0
                implicitHeight: chips_4.implicitHeight
                Flow {
                    id: chips_4
                    width: parent.width
                    spacing: 6
                    Repeater {
                        model: [
                            {
                                code: "",
                                name: "Nothing"
                            }
                        ].concat(["grp:caps_toggle", "grp:alt_shift_toggle", "grp:win_space_toggle", "grp:ctrl_shift_toggle",
                                  "grp:shifts_toggle", "grp:toggle", "grp:lalt_toggle", "grp:alt_caps_toggle", "grp:menu_toggle",
                                  "grp:rctrl_toggle"].map(c => Keyboard.switches.find(s => s.code === c)).filter(s => s))
                        delegate: Rectangle {
                            required property var modelData
                            readonly property bool on: Config.keyboard.switchKey === modelData.code
                            width: st.implicitWidth + 24
                            height: 34
                            radius: on ? 12 : 17
                            color: on ? Colors.primary : sm.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainer
                            Behavior on color {
                                ColorAnimation {
                                    duration: Theme.anim.fast
                                }
                            }
                            Behavior on radius {
                                Anim {
                                    type: "island"
                                }
                            }
                            Txt {
                                id: st
                                anchors.centerIn: parent
                                text: parent.modelData.name
                                font.pixelSize: Theme.font.small
                                font.weight: Font.DemiBold
                                color: parent.on ? Colors.textOnPrimary : Colors.textOnSurface
                            }
                            MouseArea {
                                id: sm
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: Config.keyboard.switchKey = parent.modelData.code
                            }
                        }
                    }
                }
            }
        }
        ToggleRow {
            icon: "translate"
            title: "Show the layout in the bar"
            subtitle: "With two or more; click it to switch"
            checked: Config.keyboard.showLayout
            onToggled: Config.keyboard.showLayout = !Config.keyboard.showLayout
        }
    }

    Group {
        title: "Typing"
        SliderSetting {
            icon: "hourglass_top"
            title: "Repeat after"
            subtitle: "How long a key is held before it repeats"
            from: 150
            to: 800
            step: 10
            unit: " ms"
            value: Config.keyboard.repeatDelay
            onMoved: v => Config.keyboard.repeatDelay = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        SliderSetting {
            icon: "speed"
            title: "Repeat speed"
            from: 10
            to: 80
            step: 1
            unit: " a second"
            value: Config.keyboard.repeatRate
            onMoved: v => Config.keyboard.repeatRate = v
            onDraggingChanged: if (host)
                                   host.dragging = dragging
        }
        ToggleRow {
            icon: "dialpad"
            title: "Num Lock on at start"
            checked: Config.keyboard.numlock
            onToggled: Config.keyboard.numlock = !Config.keyboard.numlock
        }
        SettingRow {
            icon: "edit_note"
            title: "Test here"
            extra: Rectangle {
                width: parent ? parent.width : 0
                implicitHeight: 40
                radius: 14
                color: Colors.surfaceContainerHighest
                TextInput {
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
                    Txt {
                        anchors.verticalCenter: parent.verticalCenter
                        visible: !parent.text
                        text: "Type to try the layout and the repeat"
                        color: Colors.textOnSurfaceVariant
                    }
                }
            }
        }
    }
}
