import QtQuick
import "../../components"
import "../../theme"

Row {
    id: root
    property var options: []
    property string value: ""
    property bool stretch: false
    signal picked(string key)
    spacing: 3

    Repeater {
        model: root.options
        Rectangle {
            id: seg
            required property var modelData
            required property int index
            readonly property bool on: root.value === modelData.key
            readonly property bool first: index === 0
            readonly property bool last: index === root.options.length - 1
            width: root.stretch && root.width > 0 ? (root.width - root.spacing * (root.options.length - 1)) / root.options.length :
                                                    segRow.implicitWidth + 28
            height: 38
            topLeftRadius: first || on ? 19 : 6
            bottomLeftRadius: topLeftRadius
            topRightRadius: last || on ? 19 : 6
            bottomRightRadius: topRightRadius
            color: on ? Colors.primary : mouse.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainer
            Behavior on topLeftRadius {
                Anim {
                    type: "island"
                }
            }
            Behavior on topRightRadius {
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
                id: segRow
                anchors.centerIn: parent
                spacing: 6
                Icon {
                    visible: !!seg.modelData.icon
                    anchors.verticalCenter: parent.verticalCenter
                    name: seg.modelData.icon ?? ""
                    fill: seg.on ? 1 : 0
                    font.pixelSize: 18
                    color: seg.on ? Colors.textOnPrimary : Colors.textOnSurface
                }
                Txt {
                    anchors.verticalCenter: parent.verticalCenter
                    text: seg.modelData.name
                    font.weight: seg.on ? Font.Bold : Font.Medium
                    color: seg.on ? Colors.textOnPrimary : Colors.textOnSurface
                }
            }
            MouseArea {
                id: mouse
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: root.picked(seg.modelData.key)
            }
        }
    }
}
