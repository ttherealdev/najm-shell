# najm plugins

A plugin is a folder with a `plugin.json` and, usually, a `main.qml`.
Install one from **Settings › Plugins** (paste a git link or a folder), or from a terminal:

```sh
najm plugin install https://github.com/you/najm-weather-plus   # a git link
najm plugin install ~/code/my-plugin                          # a folder
najm plugin install pomodoro                                  # by id, from the catalog
najm plugin list | jq                                         # everything, as JSON
najm plugin disable pomodoro                                  # off, still installed
najm plugin uninstall pomodoro [--keep-data]                  # gone
najm plugin deps pomodoro                                     # what to install for it, on this system
```

Installed plugins live in `~/.local/share/najm/plugins/<id>`. Their switches are in
`~/.config/najm/plugins.json`, their settings in `~/.config/najm/plugin-settings.json`.

## plugin.json

```json
{
  "id": "pomodoro",
  "name": "Pomodoro",
  "version": "1.0",
  "author": "You",
  "icon": "timer",
  "category": "Everyday",
  "what": "One or two sentences: what it does for the person.",
  "adds": ["Quick panel tile", ">focus in the launcher"],
  "main": "main.qml",
  "needs": ["notify-send"],
  "optional": [{ "bin": "ffmpeg", "why": "what works better with it" }],
  "packages": { "arch": ["libnotify"], "fedora": ["libnotify"], "debian": ["libnotify-bin"], "nix": ["libnotify"] },
  "network": "Say so if it talks to the internet",
  "homepage": "https://github.com/you/najm-pomodoro",
  "settings": [
    { "key": "focus", "type": "slider", "title": "Focus", "from": 5, "to": 90, "step": 5, "unit": " min", "default": 25 },
    { "key": "auto", "type": "toggle", "title": "Keep going", "default": true },
    { "key": "mode", "type": "choice", "title": "Mode", "options": ["calm", "strict"], "default": "calm" },
    { "key": "label", "type": "text", "title": "Label", "placeholder": "Focus", "default": "" }
  ]
}
```

- `id`: a–z, 0–9 and `-`. It's the folder name.
- `icon`: a [Material Symbols](https://fonts.google.com/icons) name.
- `needs`: programs it can't work without. najm shows ✓ / ✗ for each and the command that installs them.
- `settings`: najm draws these in its own style in the plugin's card, so you write no settings UI.
  Types: `toggle`, `slider`, `choice`, `text`.

## main.qml

najm creates the root object, sets `api`, and reads two optional properties: `commands` and `tile`.

```qml
import QtQuick

QtObject {
    property var api

    // Launcher entries (type ">" in the launcher)
    readonly property var commands: [
        { name: "Say hi", subtitle: "A notification", icon: "waving_hand", run: () => api.notify("Hi", "from my plugin") }
    ]

    // A quick panel tile
    readonly property var tile: ({ title: "Hello", subtitle: "Tap me", icon: "waving_hand", active: false,
                                   toggle: () => api.notify("Tapped") })
}
```

The root can be a `QtObject`, an `Item`, or a Quickshell `Scope`, and can make its own windows
(`PanelWindow`, `FloatingWindow`). Bindings on `api` values update by themselves.

### api

| | |
|---|---|
| `api.id`, `api.dir` | the plugin's id and folder |
| `api.dataDir` | a folder that's yours for saved data (removed on uninstall unless kept) |
| `api.value(key)` | a setting from `plugin.json` (the saved value, or its `default`) |
| `api.set(key, value)` | change a setting |
| `api.notify(title, body, icon)` | a notification |
| `api.run([cmd, args…])` | start a program, detached |
| `api.colors` | the current Material colours (`api.colors.primary`, `surface`, …) |
| `api.theme` | sizes, radii, fonts, animation speeds |
| `api.config` | najm's settings (read; change with care) |
| `api.bus` | open najm's panels (`api.bus.openSettings("plugins")`, …) |
| `api.openSettings()` | open this page |

## Into the catalog

The catalog is `plugins/catalog.json` in najm's repo. Add your plugin there in a pull request
with `"source"` set to its git link, and it shows up under **Available** for everyone.

See `plugins/pomodoro` for a complete one.
