import QtQuick
import QtQuick.Layouts
import M3Shapes
import ".."
import "../../../components"
import "../../../services"
import "../../../theme"

ColumnLayout {
    id: page
    property var host
    spacing: Theme.spacing.xl

    Component.onCompleted: Plugins.scan()

    readonly property int onCount: Plugins.list.filter(p => Plugins.on(p.key)).length
    property real spin: 0
    NumberAnimation on spin {
        from: 0
        to: 360
        duration: 30000
        loops: Animation.Infinite
        running: page.visible
    }

    Rectangle {
        Layout.fillWidth: true
        implicitHeight: 120
        radius: Theme.radius.large
        color: Colors.surfaceContainer
        RowLayout {
            anchors.fill: parent
            anchors.margins: 24
            spacing: 20
            MaterialShape {
                implicitSize: 72
                width: 72
                height: 72
                shape: MaterialShape.Puffy
                rotation: page.spin
                color: Colors.primaryContainer
                Icon {
                    anchors.centerIn: parent
                    rotation: -parent.rotation
                    name: "extension"
                    fill: 1
                    font.pixelSize: 34
                    color: Colors.textOnPrimaryContainer
                }
            }
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 4
                Txt {
                    text: page.onCount + " of " + Plugins.list.length + " plugins on"
                    font.pixelSize: 22
                    font.weight: Font.Bold
                }
                Txt {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    text: "Extras not everyone needs. Off means gone: no settings page, no quick-panel tile, no launcher entry, nothing running in the background."
                    color: Colors.textOnSurfaceVariant
                }
            }
        }
    }

    GridLayout {
        Layout.fillWidth: true
        columns: width > 760 ? 2 : 1
        columnSpacing: 10
        rowSpacing: 10
        Repeater {
            model: Plugins.list
            Rectangle {
                id: card
                required property var modelData
                readonly property bool on: Plugins.on(modelData.key)
                readonly property var missing: Plugins.missing(modelData)
                readonly property var missingExtra: (modelData.extra ?? []).filter(b => !Plugins.found[b])
                Layout.fillWidth: true
                Layout.alignment: Qt.AlignTop
                implicitHeight: col.implicitHeight + 36
                radius: Theme.radius.large
                color: card.on ? Colors.surfaceContainerHigh : Colors.surfaceContainer
                border.width: card.on ? 2 : 0
                border.color: Qt.alpha(Colors.primary, 0.5)
                Behavior on color {
                    ColorAnimation {
                        duration: Theme.anim.fast
                    }
                }

                ColumnLayout {
                    id: col
                    anchors {
                        left: parent.left
                        right: parent.right
                        top: parent.top
                        margins: 18
                    }
                    spacing: 12
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 14
                        MaterialShape {
                            implicitSize: 52
                            width: 52
                            height: 52
                            shape: card.on ? MaterialShape.Cookie9Sided : MaterialShape.Circle
                            rotation: card.on ? page.spin : 0
                            color: card.on ? Colors.primary : Colors.surfaceContainerHighest
                            animationDuration: Theme.anim.island
                            Icon {
                                anchors.centerIn: parent
                                rotation: -parent.rotation
                                name: card.modelData.icon
                                fill: card.on ? 1 : 0
                                font.pixelSize: 26
                                color: card.on ? Colors.textOnPrimary : Colors.textOnSurfaceVariant
                            }
                        }
                        ColumnLayout {
                            spacing: 2
                            Txt {
                                text: card.modelData.name
                                font.pixelSize: Theme.font.large
                                font.weight: Font.Bold
                            }
                            Txt {
                                text: card.missing.length ? "Needs " + card.missing.join(", ") : card.on ? "On" : "Off"
                                font.pixelSize: Theme.font.small
                                font.weight: Font.DemiBold
                                color: card.missing.length ? Colors.error : card.on ? Colors.primary : Colors.textOnSurfaceVariant
                            }
                        }
                        Item {
                            Layout.fillWidth: true
                        }
                        Switch {
                            Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                            checked: card.on
                            onToggled: Plugins.set(card.modelData.key, !card.on)
                        }
                    }
                    Txt {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        text: card.modelData.what
                        color: Colors.textOnSurfaceVariant
                    }
                    Txt {
                        Layout.fillWidth: true
                        visible: card.missing.length > 0 && !!card.modelData.install
                        wrapMode: Text.WordWrap
                        text: card.modelData.install ?? ""
                        font.pixelSize: Theme.font.small
                        color: Colors.textOnSurfaceVariant
                    }
                    Txt {
                        Layout.fillWidth: true
                        visible: card.missing.length === 0 && card.missingExtra.length > 0
                        wrapMode: Text.WordWrap
                        text: "Without " + card.missingExtra.join(", ") + ": " + (card.modelData.extraWhy ?? "some parts won't work")
                        font.pixelSize: Theme.font.small
                        color: Colors.textOnSurfaceVariant
                    }
                    Rectangle {
                        visible: card.on
                        implicitWidth: openRow.implicitWidth + 28
                        implicitHeight: 36
                        radius: 18
                        color: openMouse.containsMouse ? Colors.primaryContainer : Colors.surfaceContainerHighest
                        Row {
                            id: openRow
                            anchors.centerIn: parent
                            spacing: 6
                            Icon {
                                name: "tune"
                                font.pixelSize: 18
                                color: Colors.textOnSurface
                            }
                            Txt {
                                text: "Settings"
                                font.weight: Font.DemiBold
                            }
                        }
                        MouseArea {
                            id: openMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: page.host ? page.host.jump(card.modelData.page, "") : Bus.openSettings(card.modelData.page)
                        }
                    }
                }
            }
        }
    }
}
