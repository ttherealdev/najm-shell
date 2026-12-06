import QtQuick
import Quickshell
import Quickshell.Wayland
import Quickshell.Services.Pam
import "../../components"
import "../../services"
import "../../theme"

Scope {
    id: root

    property string buffer: ""
    property string phase: "idle"
    property string message: ""
    property int fails: 0
    readonly property string user: Quickshell.env("USER") ?? ""

    function submit() {
        if (phase === "checking" || phase === "success" || buffer === "")
            return;
        phase = "checking";
        message = "";
        pam.start();
    }
    function close() {
        if (Lock.preview && !Lock.locked) {
            Lock.preview = false;
            reset();
        }
    }
    function reset() {
        buffer = "";
        phase = "idle";
        message = "";
    }

    PamContext {
        id: pam
        onResponseRequiredChanged: if (responseRequired)
                                       respond(root.buffer)
        onPamMessage: if (messageIsError)
                          root.message = message
        onCompleted: result => {
            if (result === PamResult.Success) {
                root.phase = "success";
                root.fails = 0;
                leave.restart();
            } else {
                root.fails++;
                root.phase = "error";
                root.buffer = "";
                if (!root.message)
                    root.message = root.fails >= 3 ? "Too many tries: your account may be paused for a few minutes" : "Wrong password";
                calm.restart();
            }
        }
        onError: () => {
            root.phase = "error";
            root.buffer = "";
            root.message = "Couldn't check the password";
            calm.restart();
        }
    }

    Timer {
        id: leave
        interval: 520
        onTriggered: {
            Lock.locked = false;
            Lock.preview = false;
            root.reset();
        }
    }
    Timer {
        id: calm
        interval: 2600
        onTriggered: if (root.phase === "error") {
                         root.phase = "idle";
                         root.message = "";
                     }
    }

    WlSessionLock {
        locked: Lock.locked
        WlSessionLockSurface {
            color: "black"
            LockSurface {
                anchors.fill: parent
                lock: root
            }
        }
    }

    PanelWindow {
        visible: Lock.preview && !Lock.locked
        screen: Quickshell.screens.find(s => s.name === Hypr.focusedOutput) ?? Quickshell.screens[0]
        anchors {
            top: true
            bottom: true
            left: true
            right: true
        }
        exclusionMode: ExclusionMode.Ignore
        color: "black"
        WlrLayershell.layer: WlrLayer.Overlay
        WlrLayershell.namespace: "bar-lock-preview"
        WlrLayershell.keyboardFocus: visible ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
        LockSurface {
            anchors.fill: parent
            lock: root
            preview: true
        }
    }

    PanelWindow {
        visible: Idle.warning && !Lock.locked
        anchors.top: true
        margins.top: Theme.frame.size + Theme.bar.height + 16
        implicitWidth: toast.width
        implicitHeight: toast.height
        exclusionMode: ExclusionMode.Ignore
        color: "transparent"
        WlrLayershell.layer: WlrLayer.Overlay
        WlrLayershell.namespace: "bar-idle-toast"
        Rectangle {
            id: toast
            width: toastRow.implicitWidth + 40
            height: 56
            radius: 28
            color: Colors.surfaceContainerHigh
            Row {
                id: toastRow
                anchors.centerIn: parent
                spacing: 12
                Icon {
                    anchors.verticalCenter: parent.verticalCenter
                    name: "bedtime"
                    fill: 1
                    color: Colors.primary
                    font.pixelSize: 22
                }
                Txt {
                    anchors.verticalCenter: parent.verticalCenter
                    text: "Going to sleep in " + Idle.left + " s  ·  move the mouse to stay"
                    font.weight: Font.DemiBold
                }
                IconButton {
                    anchors.verticalCenter: parent.verticalCenter
                    icon: "coffee"
                    kind: "tonal"
                    onClicked: Idle.setCaffeine(true)
                }
            }
        }
    }
}
