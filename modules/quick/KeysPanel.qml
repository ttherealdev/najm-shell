import QtQuick
import QtQuick.Layouts
import "../../components"
import "../../services"
import "../../theme"

Item {
    id: root
    signal openSettings(string page)
    signal done
    property bool compact: false
    readonly property string status: head.subtitle
    implicitWidth: 320
    implicitHeight: col.implicitHeight + 32
    Component.onCompleted: Keyboard.wanted++
    Component.onDestruction: Keyboard.wanted--

    ColumnLayout {
        id: col
        anchors {
            left: parent.left
            right: parent.right
            top: parent.top
            margins: 16
        }
        spacing: 6

        MiniHead {
            id: head
            compact: root.compact
            icon: "keyboard"
            title: "Keyboard layout"
            subtitle: Keyboard.nameOf(Keyboard.layouts[Keyboard.activeIndex] ?? {
                                          layout: ""
                                      })
            onMore: root.openSettings("keyboard")
        }

        Item {
            visible: !root.compact
            implicitHeight: 4
        }

        Repeater {
            model: Keyboard.layouts
            delegate: PickRow {
                required property var modelData
                required property int index
                icon: index === Keyboard.activeIndex ? "radio_button_checked" : "radio_button_unchecked"
                title: Keyboard.nameOf(modelData)
                active: index === Keyboard.activeIndex
                trailing: modelData.layout.toUpperCase()
                onClicked: Keyboard.use(index)
            }
        }
    }
}
