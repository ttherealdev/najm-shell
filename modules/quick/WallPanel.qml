import QtQuick
import QtQuick.Layouts
import "../../components"
import "../../services"
import "../../theme"
import "../launcher"

Item {
    id: root
    signal done
    implicitHeight: col.implicitHeight + 32

    function opened() {
        Qt.callLater(() => field.forceActiveFocus());
    }
    Component.onCompleted: opened()

    readonly property var focused: Launcher.wallFocused

    ColumnLayout {
        id: col
        anchors {
            left: parent.left
            right: parent.right
            top: parent.top
            margins: 16
        }
        spacing: 12

        RowLayout {
            Layout.fillWidth: true
            spacing: 10
            Txt {
                text: root.focused?.name ?? "Wallpapers"
                font.pixelSize: 18
                font.weight: Font.Bold
                elide: Text.ElideRight
                Layout.maximumWidth: 360
            }
            Txt {
                text: root.focused ? (root.focused.kind === "video" ? "Animated" : "Still") + "  ·  " + (Launcher.wallIndex + 1) + " / "
                                     + Launcher.wallResults.length : ""
                color: Colors.textOnSurfaceVariant
                font.pixelSize: Theme.font.small
            }
            Rectangle {
                visible: root.focused?.current ?? false
                implicitWidth: inUse.implicitWidth + 16
                implicitHeight: 22
                radius: 11
                color: Colors.primaryContainer
                Txt {
                    id: inUse
                    anchors.centerIn: parent
                    text: "In use"
                    font.pixelSize: 11
                    font.weight: Font.DemiBold
                    color: Colors.textOnPrimaryContainer
                }
            }
            Item {
                Layout.fillWidth: true
            }
            Repeater {
                model: [["← →", "browse"], ["↵", "set it"], ["Esc", "close"]]
                Row {
                    required property var modelData
                    spacing: 5
                    Rectangle {
                        width: k.implicitWidth + 10
                        height: 20
                        radius: 6
                        color: Colors.surfaceContainerHighest
                        Txt {
                            id: k
                            anchors.centerIn: parent
                            text: modelData[0]
                            font.pixelSize: 11
                            font.weight: Font.Bold
                            color: Colors.textOnSurfaceVariant
                        }
                    }
                    Txt {
                        anchors.verticalCenter: parent.verticalCenter
                        text: modelData[1]
                        font.pixelSize: Theme.font.small
                        color: Colors.textOnSurfaceVariant
                    }
                }
            }
        }

        WallStrip {
            Layout.fillWidth: true
            Layout.preferredHeight: itemH + 16
            itemW: 208
            itemH: 120
            clip: true
        }

        Rectangle {
            Layout.fillWidth: true
            implicitHeight: 44
            radius: 22
            color: Colors.surfaceContainerHigh
            border.width: field.activeFocus ? 2 : 0
            border.color: Qt.alpha(Colors.primary, 0.5)
            Icon {
                id: mag
                anchors.left: parent.left
                anchors.leftMargin: 14
                anchors.verticalCenter: parent.verticalCenter
                name: "search"
                font.pixelSize: 20
                color: Colors.textOnSurfaceVariant
            }
            TextInput {
                id: field
                anchors {
                    left: mag.right
                    leftMargin: 10
                    right: parent.right
                    rightMargin: 16
                    verticalCenter: parent.verticalCenter
                }
                color: Colors.textOnSurface
                font.pixelSize: Theme.font.normal
                clip: true
                text: Launcher.wallRest
                onTextEdited: Launcher.query = ">wall " + text
                Txt {
                    visible: !field.text
                    text: "Filter: a name, animated, still"
                    color: Colors.textOnSurfaceVariant
                }
                Keys.onPressed: e => {
                    switch (e.key) {
                    case Qt.Key_Right:
                    case Qt.Key_Down:
                        Launcher.wallMove(1);
                        break;
                    case Qt.Key_Left:
                    case Qt.Key_Up:
                        Launcher.wallMove(-1);
                        break;
                    case Qt.Key_Home:
                        Launcher.wallJump(0);
                        break;
                    case Qt.Key_End:
                        Launcher.wallJump(Launcher.wallResults.length - 1);
                        break;
                    case Qt.Key_PageDown:
                        Launcher.wallMove(5);
                        break;
                    case Qt.Key_PageUp:
                        Launcher.wallMove(-5);
                        break;
                    case Qt.Key_Return:
                    case Qt.Key_Enter:
                        Launcher.wallApply();
                        break;
                    case Qt.Key_Escape:
                        if (field.text)
                            Launcher.query = ">wall ";
                        else
                            root.done();
                        break;
                    default:
                        return;
                    }
                    e.accepted = true;
                }
            }
        }
    }
}
