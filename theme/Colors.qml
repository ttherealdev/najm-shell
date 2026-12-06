pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io

Singleton {
    id: root

    readonly property string file: Quickshell.env("HOME") + "/.local/state/najm/scheme.json"
    property var scheme: ({})
    readonly property var map: scheme.colors ?? ({})
    readonly property bool isDark: scheme.dark ?? true
    readonly property string tag: scheme.tag ?? ""
    readonly property string source: scheme.source ?? "#6750a4"
    readonly property var candidates: scheme.candidates ?? []
    readonly property bool grey: scheme.grey ?? false
    property int fade: 0

    function pick(name, fallback) {
        return map[name] ?? fallback;
    }

    FileView {
        path: root.file
        blockLoading: true
        watchChanges: true
        onFileChanged: reload()
        onLoaded: {
            try {
                root.scheme = JSON.parse(text());
            } catch (e) {}
        }
    }
    Component.onCompleted: Qt.callLater(() => root.fade = 450)

    property color primary: pick("primary", "#cdc0ec")
    property color textOnPrimary: pick("textOnPrimary", "#443a5f")
    property color primaryContainer: pick("primaryContainer", "#574d72")
    property color textOnPrimaryContainer: pick("textOnPrimaryContainer", "#e9deff")
    property color secondary: pick("secondary", "#cbc2db")
    property color secondaryContainer: pick("secondaryContainer", "#3e384c")
    property color textOnSecondaryContainer: pick("textOnSecondaryContainer", "#c4bbd4")
    property color tertiary: pick("tertiary", "#ffcfef")
    property color tertiaryContainer: pick("tertiaryContainer", "#f4bfe3")
    property color textOnTertiaryContainer: pick("textOnTertiaryContainer", "#5f3956")
    property color error: pick("error", "#f97386")
    property color errorContainer: pick("errorContainer", "#871c34")
    property color textOnErrorContainer: pick("textOnErrorContainer", "#ff97a3")
    property color surface: pick("surface", "#0f0d12")
    property color surfaceContainerLow: pick("surfaceContainerLow", "#141218")
    property color surfaceContainer: pick("surfaceContainer", "#1b181f")
    property color surfaceContainerHigh: pick("surfaceContainerHigh", "#211e26")
    property color surfaceContainerHighest: pick("surfaceContainerHighest", "#27242d")
    property color textOnSurface: pick("textOnSurface", "#eae3ef")
    property color textOnSurfaceVariant: pick("textOnSurfaceVariant", "#aea9b4")
    property color outline: pick("outline", "#78737e")
    property color outlineVariant: pick("outlineVariant", "#4a4650")

    readonly property color barPanel: Qt.alpha(surface, Math.max(0.2, Math.min(1, Config.frame.opacity)))
    readonly property color barPanelOpen: barPanel

    Behavior on primary {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on textOnPrimary {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on primaryContainer {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on textOnPrimaryContainer {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on secondary {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on secondaryContainer {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on textOnSecondaryContainer {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on tertiary {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on tertiaryContainer {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on textOnTertiaryContainer {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on error {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on errorContainer {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on surface {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on surfaceContainerLow {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on surfaceContainer {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on surfaceContainerHigh {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on surfaceContainerHighest {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on textOnSurface {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on textOnSurfaceVariant {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on outline {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
    Behavior on outlineVariant {
        ColorAnimation {
            duration: root.fade
            easing.type: Easing.OutCubic
        }
    }
}
