import QtQuick
import QtQuick.Layouts
import "../../components"
import "../../theme"

Item {
    id: root
    property string icon
    property string title
    property string subtitle
    property bool active: false
    property bool opens: false
    signal toggled
    signal openRequested

    implicitHeight: Theme.tile.size
    height: implicitHeight

    property real outerRadius: active ? height / 2 : Theme.tile.radius
    readonly property real innerRadius: Theme.tile.innerRadius
    readonly property color fill: active ? Colors.primaryContainer : Colors.surfaceContainerHighest
    readonly property color ink: active ? Colors.textOnPrimaryContainer : Colors.textOnSurface
    Behavior on outerRadius {
        Anim {
            type: "island"
        }
    }

    component Half: Rectangle {
        id: half
        signal tapped
        color: root.fill
        Behavior on color {
            ColorAnimation {
                duration: Theme.anim.fast
            }
        }
        Rectangle {
            anchors.fill: parent
            topLeftRadius: parent.topLeftRadius
            topRightRadius: parent.topRightRadius
            bottomLeftRadius: parent.bottomLeftRadius
            bottomRightRadius: parent.bottomRightRadius
            color: root.ink
            opacity: hmouse.pressed ? 0.12 : hmouse.containsMouse ? 0.08 : 0
            Behavior on opacity {
                Anim {
                    type: "fast"
                }
            }
        }
        MouseArea {
            id: hmouse
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: half.tapped()
        }
    }

    RowLayout {
        anchors.fill: parent
        spacing: Theme.tile.gap

        Half {
            Layout.fillHeight: true
            Layout.preferredWidth: root.height
            topLeftRadius: root.outerRadius
            bottomLeftRadius: root.outerRadius
            topRightRadius: root.innerRadius
            bottomRightRadius: root.innerRadius
            onTapped: root.toggled()
            Icon {
                anchors.centerIn: parent
                name: root.icon
                fill: root.active ? 1 : 0
                font.pixelSize: Theme.tile.iconSize
                color: root.ink
            }
        }
        Half {
            Layout.fillWidth: true
            Layout.fillHeight: true
            topLeftRadius: root.innerRadius
            bottomLeftRadius: root.innerRadius
            topRightRadius: root.outerRadius
            bottomRightRadius: root.outerRadius
            onTapped: root.opens ? root.openRequested() : root.toggled()
            Column {
                anchors.centerIn: parent
                width: parent.width - 16
                Txt {
                    width: parent.width
                    text: root.title
                    horizontalAlignment: Text.AlignHCenter
                    elide: Text.ElideRight
                    font.weight: Font.Medium
                    color: root.ink
                }
                Txt {
                    width: parent.width
                    visible: text !== ""
                    text: root.subtitle
                    horizontalAlignment: Text.AlignHCenter
                    elide: Text.ElideRight
                    font.pixelSize: Theme.font.small
                    color: root.ink
                    opacity: 0.8
                }
            }
        }
    }
}
