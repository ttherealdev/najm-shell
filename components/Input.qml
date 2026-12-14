import QtQuick
import "../theme"

// The one text input used across najm. A TextInput with:
//  · clicking anywhere on its pill/box focuses it, with the cursor where you clicked
//  · an accent cursor that stays solid while typing and breathes when idle
//  · mouse selection, double-click selects a word, themed selection colours
//  · a clear button while there's text (clearable)
//  · commitOnBlur: "edited" fires when leaving the field, not only on Enter
TextInput {
    id: input

    property bool clearable: true
    property bool commitOnBlur: false
    // How many ancestors up to look for the box to make clickable
    property int catchDepth: 3
    signal edited(string text)
    signal cleared

    color: Colors.textOnSurface
    font.family: Theme.font.family
    font.pixelSize: Theme.font.normal
    verticalAlignment: TextInput.AlignVCenter
    clip: true
    selectByMouse: true
    mouseSelectionMode: TextInput.SelectCharacters
    selectionColor: Qt.alpha(Colors.primary, 0.38)
    selectedTextColor: Colors.textOnSurface
    rightPadding: clearBtn.visible ? clearBtn.width + 4 : 0

    // ── Cursor ──────────────────────────────────────────────────────────
    property bool typing: false
    onTextEdited: {
        typing = true;
        idle.restart();
    }
    onCursorPositionChanged: {
        typing = true;
        idle.restart();
    }
    Timer {
        id: idle
        interval: 600
        onTriggered: input.typing = false
    }
    cursorDelegate: Rectangle {
        id: caret
        width: 2
        radius: 1
        color: Colors.primary
        visible: input.activeFocus && input.selectionStart === input.selectionEnd
        opacity: 1
        SequentialAnimation on opacity {
            running: input.activeFocus && !input.typing
            loops: Animation.Infinite
            alwaysRunToEnd: false
            NumberAnimation {
                to: 0.15
                duration: 520
                easing.type: Easing.InOutSine
            }
            NumberAnimation {
                to: 1
                duration: 520
                easing.type: Easing.InOutSine
            }
        }
        Connections {
            target: input
            function onTypingChanged() {
                if (input.typing)
                    caret.opacity = 1;
            }
        }
        Behavior on x {
            NumberAnimation {
                duration: 70
                easing.type: Easing.OutCubic
            }
        }
    }

    // ── Commit and clear ───────────────────────────────────────────────
    onAccepted: edited(text)
    onActiveFocusChanged: if (!activeFocus) {
                              deselect();
                              if (commitOnBlur)
                                  edited(text);
                          }

    Item {
        id: clearBtn
        visible: input.clearable && input.text !== "" && !input.readOnly && input.echoMode === TextInput.Normal
        anchors {
            right: parent.right
            verticalCenter: parent.verticalCenter
        }
        width: 24
        height: 24
        Rectangle {
            anchors.fill: parent
            radius: 12
            color: clearMouse.containsMouse ? Colors.surfaceContainerHighest : "transparent"
        }
        Icon {
            anchors.centerIn: parent
            name: "close"
            font.pixelSize: 16
            color: clearMouse.containsMouse ? Colors.textOnSurface : Colors.textOnSurfaceVariant
        }
        MouseArea {
            id: clearMouse
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: {
                input.clear();
                input.forceActiveFocus();
                input.cleared();
                if (input.commitOnBlur)
                    input.edited("");
            }
        }
    }

    // ── The whole box is clickable ─────────────────────────────────────
    // Put a catcher behind the nearest box around us (not into a Layout, where it would take up a cell)
    function box() {
        let p = parent;
        for (let i = 0; p && i < catchDepth; i++, p = p.parent) {
            const s = String(p);
            if (p.radius !== undefined && !/Layout/.test(s))
                return p;
        }
        return null;
    }
    Component {
        id: catcherComp
        MouseArea {
            anchors.fill: parent
            z: -1
            cursorShape: Qt.IBeamCursor
            onPressed: m => {
                const pt = mapToItem(input, m.x, m.y);
                input.forceActiveFocus();
                if (pt.x < 0)
                    input.cursorPosition = 0;
                else if (pt.x > input.width)
                    input.cursorPosition = input.length;
                else
                    input.cursorPosition = input.positionAt(pt.x, input.height / 2);
            }
        }
    }
    Component.onCompleted: {
        const b = box();
        if (b)
            catcherComp.createObject(b);
    }
}
