import QtQuick

SettingRow {
    id: row
    property bool checked: false
    signal toggled
    clickable: enabled
    onClicked: row.toggled()
    Switch {
        checked: row.checked
        enabled: row.enabled
        onToggled: row.toggled()
    }
}
