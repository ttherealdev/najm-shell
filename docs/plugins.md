# najm plugins

A plugin is a folder with a `plugin.json` and a program, in any language. najm and the program talk in JSON,
a line each: the program says what to show, najm draws it like everything else and says what was pressed.
A plugin that hangs or crashes harms nobody but itself.

Install one from **Settings › Plugins** (paste a git link or a folder into the search field), or from a terminal:

```sh
najm plugin install https://github.com/you/najm-weather-plus   # a git link
najm plugin install ~/code/my-plugin                          # a folder
najm plugin install pomodoro                                  # by id, from the catalog
najm plugin list | jq                                         # everything, as JSON
najm plugin check                                             # look for newer versions
najm plugin update [pomodoro]                                 # get them: one, or all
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
  "run": ["python3", "main.py"],
  "tile": { "title": "Pomodoro", "subtitle": "Focus, then a break", "do": "focus" },
  "commands": [{ "name": "Focus", "subtitle": "One round", "icon": "timer", "do": "focus" }],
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
- `run`: the program and its arguments. It starts in the plugin's folder; `./main.sh` is a file in there.
- `tile`, `commands`, `bar`, `page`: what is shown **while the program doesn't run** (see [Showing things](#showing-things)).
- `background`: `true` if it has to run all the time. Think twice, see below.
- `needs`: programs it can't work without. najm shows ✓ / ✗ for each and the command that installs them.
- `settings`: najm draws these in its own style in the plugin's card, so you write no settings UI.
  Types: `toggle`, `slider`, `choice`, `text`.

## When it runs

Usually only when it is wanted. najm shows the tile and the commands from `plugin.json`, and starts the program
when one of them is used or its page is opened. When it has nothing left to do it just ends (exit code 0), and
najm shows what `plugin.json` says again. So a timer costs something only while time is running.

With `"background": true` it starts with the shell. If it falls over (another exit code) najm starts it again,
three times in five minutes at most, and then says so in a notification.

It should end when it hears `bye`, when its input closes, or on SIGTERM; after a second it is ended.

## What it hears

One JSON object on each line of its standard input:

| | |
|---|---|
| `{"type":"hello","api":1,"settings":{…},"colors":{…}}` | the first line: its settings and najm's current colours (`primary`, `surface`, …) |
| `{"type":"do","id":"focus"}` | the user pressed something with `"do": "focus"`. Sliders and toggles add a `value` |
| `{"type":"page","open":true}` | its page is on the screen now, or no longer: only fetch things while it is |
| `{"type":"settings","settings":{…}}` | they were changed |
| `{"type":"colors","colors":{…}}` | the colours changed |
| `{"type":"bye"}` | najm ends or the plugin was switched off |

And in its environment: `NAJM` (the `najm` command, e.g. `"$NAJM" config set notifs.dnd true`),
`NAJM_PLUGIN` (its id), `NAJM_PLUGIN_DIR` (its folder), `NAJM_PLUGIN_DATA` (a folder that's its own for saved
data, removed on uninstall unless kept).

## What it says

One JSON object on each line of its standard output. Print whole lines and flush them.

| | |
|---|---|
| `{"type":"show", …}` | show this, see below |
| `{"type":"notify","title":"…","body":"…"}` | a notification |
| `{"type":"set","key":"focus","value":30}` | change one of its settings |
| `{"type":"open"}` | open its page |

What it writes to standard error is kept in `~/.local/state/najm/plugins/<id>.log`.

### Showing things

`show` takes any of these four. A part that isn't there stays as it was; `null` takes it away.

```json
{ "type": "show",
  "tile": { "title": "Pomodoro", "subtitle": "Focus · 24:59", "icon": "timer", "active": true, "do": "stop" },
  "bar": { "icon": "timer", "label": "24:59", "tint": "primary" },
  "commands": [{ "name": "Stop the timer", "subtitle": "24:59 left", "icon": "stop_circle", "do": "stop" }],
  "page": { "subtitle": "Focus", "rows": [
    { "kind": "text", "text": "24:59", "big": true },
    { "kind": "buttons", "buttons": [{ "title": "Stop", "icon": "stop_circle", "do": "stop", "strong": true }] }
  ] } }
```

- `tile`: in the quick panel. Pressing it sends its `do`; if there is a page, the arrow beside it opens that.
- `bar`: a button on the bar. `tint` is `primary`, `error`, or nothing. Without a `do`, a press opens the page.
- `commands`: in the launcher, after `>`. `"keep": true` leaves the launcher open.
- `page`: a panel under the bar, made of these `rows`:

| `kind` | |
|---|---|
| `head` | `text`: the name of what follows |
| `text` | `text`, and `big` or `quiet` |
| `row` | something to press: `title`, `subtitle`, `icon`, `trailing`, `active`, `do` |
| `buttons` | `buttons`: some next to each other, with `title`, `icon`, `strong`, `do` |
| `toggle` | `title`, `subtitle`, `on`, `do` (sends `"value": true` or `false`) |
| `slider` | `title`, `text`, `value` from 0 to 1, `do` (sends the new `value`) |
| `progress` | `title`, `text`, `value` from 0 to 1 |
| `image` | `path` (in its folder, or a whole path), `height` |

Icons are [Material Symbols](https://fonts.google.com/icons) names everywhere.

### A whole one

```python
#!/usr/bin/env python3
import json, sys

def show(n):
    print(json.dumps({"type": "show", "tile": {"title": "Counter", "subtitle": f"{n} so far", "do": "more"}}), flush=True)

n = 0
for line in sys.stdin:
    said = json.loads(line)
    if said["type"] == "do" and said["id"] == "more":
        n += 1
    show(n)
```

### Trying it

`najm plugin install ~/code/my-plugin`, then use it. From a terminal or a keyboard shortcut:

```sh
najm ipc plugins list                  # which run
najm ipc plugins do pomodoro focus     # as if it was pressed
najm ipc plugins page pomodoro         # open its page
```

## main.qml

The QML shell (`najm run --qml`) doesn't start programs. It loads `"main": "main.qml"` instead, whose root object
gets an `api` and has `commands` and a `tile`; `plugins/pomodoro/main.qml` shows how. A plugin can have both.
The Rust shell only looks at `run`.

## Into the catalog

The catalog is `plugins/catalog.json` in najm's repo. Add your plugin there in a pull request
with `"source"` set to its git link, and it shows up under **Available** for everyone.

See `plugins/pomodoro` for a complete one.
