import QtQuick
import QtQuick.Layouts
import Quickshell
import ".."
import "../../../components"
import "../../../services"
import "../../../theme"

ColumnLayout {
    id: page
    property var host
    spacing: Theme.spacing.xl

    readonly property var cfg: Config.emoji
    Component.onCompleted: Emoji.rescan()
    readonly property string sample: "😀 🔥 👍 ❤️ 🎉 🐱 🍕 🚀"

    // ── Hero: the picker's look in your style ───────────────────────────
    Rectangle {
        Layout.fillWidth: true
        implicitHeight: 150
        radius: Theme.radius.large
        color: Colors.surfaceContainer
        Column {
            anchors.centerIn: parent
            spacing: 10
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: page.sample
                font.family: Emoji.font
                font.pixelSize: 40
                renderType: Text.QtRendering
            }
            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: 8
                Repeater {
                    model: [["Super", "."], ["emoji"], ["Super", "Shift", "."], ["GIFs"]]
                    Row {
                        required property var modelData
                        spacing: 4
                        Repeater {
                            model: parent.modelData
                            Rectangle {
                                required property string modelData
                                readonly property bool word: /^[a-z]/.test(modelData)
                                width: kl.implicitWidth + (word ? 4 : 14)
                                height: 24
                                radius: 7
                                color: word ? "transparent" : Colors.surfaceContainerHighest
                                Txt {
                                    id: kl
                                    anchors.centerIn: parent
                                    text: parent.modelData
                                    font.pixelSize: Theme.font.small
                                    font.weight: parent.word ? Font.Normal : Font.DemiBold
                                    color: parent.word ? Colors.textOnSurfaceVariant : Colors.textOnSurface
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Group {
        title: "Emoji"
        SettingRow {
            icon: "mood"
            title: "Style"
            subtitle: Emoji.fonts.length > 1 ? "The emoji font, in the picker and the rest of najm" :
                                               "More styles: add twitter-color-emoji, whatsapp-emoji-font, openmoji-color, noto-fonts-emoji-blob-bin or serenityos-emoji-font to your fonts"
            extra: Flow {
                width: parent ? parent.width : 400
                spacing: 8
                Repeater {
                    model: Emoji.fonts
                    Rectangle {
                        id: fc
                        required property string modelData
                        readonly property bool on: Emoji.font === modelData
                        width: Math.max(fcol.implicitWidth + 28, 150)
                        height: 74
                        radius: on ? 16 : 24
                        color: on ? Colors.primaryContainer : fm.containsMouse ? Colors.surfaceContainerHighest : Colors.surfaceContainer
                        border.width: on ? 2 : 0
                        border.color: Colors.primary
                        Behavior on radius {
                            Anim {
                                type: "island"
                            }
                        }
                        Column {
                            id: fcol
                            anchors.centerIn: parent
                            spacing: 4
                            Text {
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: "😀 👍 🔥 🐱"
                                font.family: fc.modelData
                                font.pixelSize: 24
                                renderType: Text.QtRendering
                            }
                            Txt {
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: Emoji.styleName(fc.modelData)
                                font.pixelSize: Theme.font.small
                                font.weight: Font.DemiBold
                                color: fc.on ? Colors.textOnPrimaryContainer : Colors.textOnSurface
                            }
                        }
                        MouseArea {
                            id: fm
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: page.cfg.font = fc.modelData
                        }
                    }
                }
            }
        }
        SettingRow {
            visible: Emoji.fontRestart
            icon: "restart_alt"
            title: "Restart najm to use it everywhere"
            subtitle: "The picker already uses it; notifications, the launcher and the rest pick it up after a restart"
            clickable: true
            onClicked: Quickshell.execDetached([Emoji.cli, "shell", "restart"])
            Icon {
                name: "chevron_right"
                font.pixelSize: 22
                color: Colors.textOnSurfaceVariant
            }
        }
        SettingRow {
            icon: "front_hand"
            title: "Skin tone"
            subtitle: "For hands and people. Ctrl+T in the picker switches it"
            Row {
                spacing: 4
                Repeater {
                    model: ["👋", "👋🏻", "👋🏼", "👋🏽", "👋🏾", "👋🏿"]
                    Rectangle {
                        id: sk
                        required property string modelData
                        required property int index
                        readonly property bool on: page.cfg.skin === index
                        width: 40
                        height: 40
                        radius: on ? 12 : 20
                        color: on ? Colors.primaryContainer : skm.containsMouse ? Colors.surfaceContainerHighest : "transparent"
                        Behavior on radius {
                            Anim {
                                type: "island"
                            }
                        }
                        Text {
                            anchors.centerIn: parent
                            text: sk.modelData
                            font.family: Emoji.font
                            font.pixelSize: 22
                            renderType: Text.QtRendering
                        }
                        MouseArea {
                            id: skm
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: page.cfg.skin = sk.index
                        }
                    }
                }
            }
        }
        ToggleRow {
            icon: "content_paste_go"
            title: "Paste right away"
            subtitle: "After picking, type it into the window you were in (Ctrl+V through ydotool). Off: it's only copied"
            checked: page.cfg.paste
            onToggled: page.cfg.paste = !page.cfg.paste
        }
        SettingRow {
            enabled: (page.cfg.recent?.length ?? 0) > 0
            icon: "history"
            title: "Forget recent emoji"
            subtitle: (page.cfg.recent?.length ?? 0) + " remembered"
            clickable: true
            onClicked: page.cfg.recent = []
        }
    }

    Group {
        title: "GIFs"
        note: "Tenor's API closed in 2026; Klipy speaks the same language, GIPHY works too"
        SettingRow {
            icon: "cloud"
            title: "Search with"
            subtitle: page.cfg.gifProvider === "giphy" ? "GIPHY · a free key allows about 100 searches an hour" :
                                                         "Klipy · free, a test key allows 100 searches an hour"
            Segmented {
                value: page.cfg.gifProvider
                options: [
                    {
                        key: "klipy",
                        name: "Klipy"
                    },
                    {
                        key: "giphy",
                        name: "GIPHY"
                    }
                ]
                onPicked: k => {
                    page.cfg.gifProvider = k;
                    Emoji.gifs = [];
                }
            }
        }
        TextRow {
            icon: "key"
            title: page.cfg.gifProvider === "giphy" ? "GIPHY key" : "Klipy key"
            subtitle: Emoji.gifError !== "" ? Emoji.gifError : Emoji.gifReady ? "Saved on this computer only" : "Paste it here and press Enter"
            text: page.cfg.gifProvider === "giphy" ? page.cfg.giphyKey : page.cfg.klipyKey
            placeholder: "your key"
            onEdited: t => {
                if (page.cfg.gifProvider === "giphy")
                    page.cfg.giphyKey = t.trim();
                else
                    page.cfg.klipyKey = t.trim();
                Emoji.gifs = [];
                Emoji.gifSearch(true);
            }
        }
        SettingRow {
            icon: "open_in_new"
            title: "Get a free key"
            subtitle: page.cfg.gifProvider === "giphy" ? "developers.giphy.com › Create an API key" :
                                                         "partner.klipy.com › API keys (sign up at klipy.com/developers)"
            clickable: true
            onClicked: Qt.openUrlExternally(page.cfg.gifProvider === "giphy" ? "https://developers.giphy.com/dashboard/" :
                                                                               "https://partner.klipy.com/api-keys")
        }
        SettingRow {
            icon: "content_copy"
            title: "Enter or a click"
            subtitle: Emoji.actionOf(Emoji.gifDefault).note + ". Right-click a GIF for all the others"
            Segmented {
                value: Emoji.gifDefault
                options: [
                    {
                        key: "gif",
                        name: "GIF"
                    },
                    {
                        key: "link",
                        name: "Link"
                    },
                    {
                        key: "mp4",
                        name: "Video"
                    },
                    {
                        key: "sticker",
                        name: "Sticker"
                    }
                ]
                onPicked: k => page.cfg.gifCopy = k
            }
        }
        SettingRow {
            icon: "sticky_note_2"
            title: "Stickers"
            subtitle: "WhatsApp only takes stickers through its own button: 😊 › Stickers › Create, then pick the file (a pasted file goes as a photo). Telegram: send the .webm to @Stickers. All are kept in Pictures › Stickers"
            clickable: true
            onClicked: Qt.openUrlExternally("file://" + Quickshell.env("HOME") + "/Pictures/Stickers")
            Icon {
                name: "folder_open"
                font.pixelSize: 20
                color: Colors.textOnSurfaceVariant
            }
        }
        SettingRow {
            icon: "shield"
            title: "Content"
            subtitle: "The most a result may be rated"
            Segmented {
                value: page.cfg.rating
                options: [
                    {
                        key: "g",
                        name: "G"
                    },
                    {
                        key: "pg",
                        name: "PG"
                    },
                    {
                        key: "pg-13",
                        name: "PG-13"
                    },
                    {
                        key: "r",
                        name: "R"
                    }
                ]
                onPicked: k => {
                    page.cfg.rating = k;
                    Emoji.gifs = [];
                }
            }
        }
    }
}
