//@ pragma UseQApplication
import Quickshell
import QtQuick
import "theme"
import "modules"

ShellRoot {
    FloatingWindow {
        id: win
        implicitWidth: 1920
        implicitHeight: 1080
        color: Colors.surfaceContainerLow
        readonly property string shot: Quickshell.env("NAJM_PREVIEW_SHOT") ?? ""

        Item {
            id: scene
            anchors.fill: parent

            Rectangle {
                anchors.fill: parent
                color: "#2a1d19"
            }
            Rectangle {
                x: 1250
                y: 420
                width: 760
                height: 760
                radius: 380
                color: Colors.primary
                opacity: 0.12
            }
            Rectangle {
                x: -200
                y: 500
                width: 800
                height: 800
                radius: 400
                color: Colors.tertiary
                opacity: 0.10
            }

            Bar {
                id: bar
                anchors {
                    left: parent.left
                    right: parent.right
                    top: parent.top
                }
                workspace: 2
                occupied: [1, 2, 4]
                appName: "Ghostty"
                windowTitle: "~/.config/quickshell"
                unread: 3
                volume: 64
                battery: 87
                btConnected: true
            }

            MediaDrawer {
                id: drawer
                anchors {
                    left: parent.left
                    verticalCenter: parent.verticalCenter
                }
                width: implicitWidth
                height: implicitHeight
                Component.onCompleted: openPinned()
            }
        }

        Timer {
            running: win.shot !== ""
            interval: 600
            onTriggered: {
                grab.start();
            }
        }
        Timer {
            id: grab
            interval: 3500
            onTriggered: scene.grabToImage(r => {
                r.saveToFile(win.shot);
                Qt.quit();
            })
        }
    }
}
