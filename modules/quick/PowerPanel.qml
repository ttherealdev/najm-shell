import QtQuick
import QtQuick.Layouts
import M3Shapes
import Quickshell
import "../../components"
import "../../services"
import "../../theme"

Item {
    id: root
    signal openSettings(string page)
    signal done

    implicitHeight: col.implicitHeight + 28

    property string armed: ""
    Timer {
        id: disarm
        interval: 3000
        onTriggered: root.armed = ""
    }

    readonly property var actions: [
        {
            id: "lock",
            icon: "lock",
            label: "Lock",
            hint: "Your session stays as it is",
            shape: MaterialShape.Cookie4Sided
        },
        {
            id: "sleep",
            icon: "bedtime",
            label: "Sleep",
            hint: Config.idle.lockBeforeSleep ? "Locks first" : "Suspend",
            shape: MaterialShape.Cookie6Sided
        },
        {
            id: "logout",
            icon: "logout",
            label: "Log out",
            hint: "Closes every app",
            shape: MaterialShape.Clover4Leaf,
            confirm: true
        },
        {
            id: "reboot",
            icon: "restart_alt",
            label: "Restart",
            hint: "",
            shape: MaterialShape.Cookie9Sided,
            confirm: true
        },
        {
            id: "off",
            icon: "power_settings_new",
            label: "Shut down",
            hint: "",
            shape: MaterialShape.SoftBurst,
            confirm: true
        }
    ]
    function run(a) {
        if (a.confirm && armed !== a.id) {
            armed = a.id;
            disarm.restart();
            return;
        }
        armed = "";
        root.done();
        if (a.id === "lock")
            Lock.lock();
        else if (a.id === "sleep")
            Lock.sleep();
        else if (a.id === "logout")
            Hypr.dispatch("hl.dsp.exit()", "exit");
        else if (a.id === "reboot")
            Quickshell.execDetached(["systemctl", "reboot"]);
        else if (a.id === "off")
            Quickshell.execDetached(["systemctl", "poweroff"]);
    }

    ColumnLayout {
        id: col
        anchors {
            left: parent.left
            right: parent.right
            top: parent.top
            margins: 14
        }
        spacing: 4

        Repeater {
            model: root.actions
            Rectangle {
                id: row
                required property var modelData
                readonly property bool armed: root.armed === modelData.id
                readonly property bool danger: modelData.id === "off" || modelData.id === "reboot"
                Layout.fillWidth: true
                height: 52
                radius: armed || mouse.containsMouse ? 26 : 16
                color: armed ? Colors.errorContainer : mouse.containsMouse ? Colors.surfaceContainerHighest : "transparent"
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

                MaterialShape {
                    id: face
                    anchors {
                        left: parent.left
                        leftMargin: 8
                        verticalCenter: parent.verticalCenter
                    }
                    width: 38
                    height: 38
                    implicitSize: 38
                    shape: row.armed || mouse.containsMouse ? row.modelData.shape : MaterialShape.Circle
                    color: row.armed ? Colors.error : mouse.containsMouse ? (row.danger ? Colors.errorContainer : Colors.primaryContainer) :
                                                                            Colors.surfaceContainerHighest
                    rotation: mouse.containsMouse ? 20 : 0
                    animationDuration: Theme.anim.island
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
                    Icon {
                        anchors.centerIn: parent
                        rotation: -face.rotation
                        name: row.modelData.icon
                        font.pixelSize: 20
                        fill: mouse.containsMouse || row.armed ? 1 : 0
                        color: row.armed ? Colors.surface : mouse.containsMouse ? (row.danger ? Colors.textOnErrorContainer :
                                                                                                Colors.textOnPrimaryContainer) :
                                                                                  Colors.textOnSurface
                        Behavior on color {
                            ColorAnimation {
                                duration: Theme.anim.fast
                            }
                        }
                    }
                }
                Column {
                    anchors {
                        left: face.right
                        leftMargin: 12
                        verticalCenter: parent.verticalCenter
                    }
                    Txt {
                        text: row.armed ? "Click again to " + row.modelData.label.toLowerCase() : row.modelData.label
                        font.weight: Font.DemiBold
                        color: row.armed ? Colors.textOnErrorContainer : Colors.textOnSurface
                    }
                    Txt {
                        visible: text !== "" && !row.armed
                        text: row.modelData.hint
                        font.pixelSize: Theme.font.small
                        color: Colors.textOnSurfaceVariant
                    }
                }
                MouseArea {
                    id: mouse
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.run(row.modelData)
                }
            }
        }
    }
}
