import QtQuick
import QtQuick.Layouts
import Quickshell
import "../../components"
import "../../services"
import "../../theme"

Loader {
    id: sl
    property var s
    property string pid
    property var host
    readonly property var v: Plugins.value(pid, s.key)
    Layout.fillWidth: true
    sourceComponent: s.type === "toggle" ? toggleC : s.type === "slider" ? sliderC : s.type === "choice" ? choiceC : textC
    Component {
        id: toggleC
        ToggleRow {
            icon: sl.s.icon ?? "toggle_on"
            title: sl.s.title ?? sl.s.key
            subtitle: sl.s.subtitle ?? ""
            checked: !!sl.v
            onToggled: Plugins.setValue(sl.pid, sl.s.key, !sl.v)
        }
    }
    Component {
        id: sliderC
        SliderSetting {
            icon: sl.s.icon ?? "tune"
            title: sl.s.title ?? sl.s.key
            subtitle: sl.s.subtitle ?? ""
            from: sl.s.from ?? 0
            to: sl.s.to ?? 100
            step: sl.s.step ?? 1
            unit: sl.s.unit ?? ""
            resetTo: sl.s.default
            value: sl.v ?? 0
            onMoved: v => Plugins.setValue(sl.pid, sl.s.key, v)
            onDraggingChanged: if (sl.host)
                                   sl.host.dragging = dragging
        }
    }
    Component {
        id: choiceC
        SettingRow {
            icon: sl.s.icon ?? "list"
            title: sl.s.title ?? sl.s.key
            subtitle: sl.s.subtitle ?? ""
            Segmented {
                value: String(sl.v ?? "")
                options: (sl.s.options ?? []).map(o => typeof o === "string" ? {
                                                                                   key: o,
                                                                                   name: o
                                                                               } : {
                                                                                   key: String(o.key),
                                                                                   name: o.name
                                                                               })
                onPicked: k => Plugins.setValue(sl.pid, sl.s.key, k)
            }
        }
    }
    Component {
        id: textC
        TextRow {
            icon: sl.s.icon ?? "edit"
            title: sl.s.title ?? sl.s.key
            subtitle: sl.s.subtitle ?? ""
            text: String(sl.v ?? "")
            placeholder: sl.s.placeholder ?? ""
            onEdited: t => Plugins.setValue(sl.pid, sl.s.key, t)
        }
    }
}
