# najm · Hyprland config

The Hyprland half of najm (Lua config, Hyprland 0.55+). `najm hypr install` links
`~/.config/hypr/{hyprland.lua,najm}` to this folder, so updating the repo updates it.

| command | what it does |
|---|---|
| `najm hypr install [--copy]` | back up `~/.config/hypr`, link (or copy) this config, reload, check |
| `najm hypr uninstall` | put the last backup back (`~/.local/share/najm/hypr-backups`) |
| `najm hypr check` | config errors, clashing shortcuts, missing apps |
| `najm hypr reload` | reload Hyprland and show errors |
| `najm hypr status` | the same as JSON |
| `najm hypr binds [--json]` | every shortcut, yours applied |
| `najm hypr bind ID KEYS…` | change one (`--reset` for the default, no keys = off) |
| `najm hypr edit` | your overrides in `$EDITOR` |
| `najm hypr backup` · `path` | back up now · where this is |

## Your files (never overwritten)

- `~/.config/najm/hypr.lua` returns a table that overrides `najm/vars.lua` (apps, gaps, blur, monitors…)
- `~/.config/najm/hypr-user.lua` runs last: anything extra
- `~/.config/najm/binds.json` your shortcuts: `{ "terminal": ["SUPER + Return"], "browser": [] }`

## Layout

- `hyprland.lua` load order
- `najm/vars.lua` options · `najm/colors.lua` colours from the shell's scheme
- `najm/conf/*.lua` one file per Hyprland section
- `najm/binds.json` every shortcut (Settings → Shortcuts edits it) · `najm/binds/engine.lua` makes them
