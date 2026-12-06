<div align="center">

# najm

**my rice 🍚, wanna eat?**

A Hyprland shell written in Quickshell, with a small Rust CLI doing the heavy lifting.
The panels melt out of the bar like liquid, and the colours come from your wallpaper.

<img src="docs/screenshots/desktop.png" alt="najm on an empty workspace" width="100%">

[Install](#install) · [What's in it](#whats-in-it) · [Shortcuts](#shortcuts) · [The CLI](#the-najm-cli) · [NixOS](#nixos)

</div>

---

I got tired of bars that look like a strip of buttons glued to the top of the screen, so I
started building my own. It turned into a whole shell. *Najm* (نجم) means "star" in
Arabic. It's what I use every day, so it's opinionated, but almost everything can be
changed from the settings window without touching a file.

## What's in it

**The bar.** Three islands (workspaces + window title, clock, status). They can sit on the
edges, inset, pushed left, centre or right, swapped, joined into one, with or without
shadow. Anything that opens from the bar (quick settings, notifications, the window menu)
grows out of it as one liquid surface instead of popping up as a separate box. That's a
custom shader, not a stack of rounded rectangles.

**Launcher** (`Super + Space`). Fuzzy search for apps, plus commands when you start with
`>`: `>wall` opens the wallpaper gallery, and there's a calculator, power actions and more.
Terminal apps like yazi or nvim open in your terminal, as they should.

**Wallpapers and colours** (`Super + W`). A sliding gallery for images and videos. Pick one
and the whole shell recolours itself using Material You. So do kitty, Zed, Neovim, GTK
apps, Zen browser, the Strata file manager and the cursor, in light or dark mode.

**Notification centre** (`Super + N`). A sheet on the right with filters per app, grouping,
search, unread/read, inline actions and replies where the app supports them, and do not
disturb. New notifications slide out of the bar and melt back into it.

**Clipboard** (`Super + V`). History with text, links, images, files and code tabs, a
preview, and pins for the things you paste every day.

**Quick settings** (`Super + A`). Power profile, Wi-Fi, Bluetooth, caffeine, game mode,
screen recording, lock, output and input volume, and per-app volume.

**Window menu** (`Super + O`, or click the title in the bar). Float, pin, fullscreen, move
to workspace, hide. Hidden windows don't get lost: `Super + Shift + H` brings them back.

**System monitor.** Its own window, not a terminal app: CPU per core, memory, GPU, disks,
network, and the processes that are busiest right now.

**Settings** (`Super + I`). Sectioned pages: appearance (frame, bar, windows & glass, motion),
wallpaper & colours, launcher & player, notifications, connections (Wi-Fi, Bluetooth with a
page per device), sound, power & capture, keyboard (layouts, region, every shortcut,
editable) and default apps.

Also: music player with lyrics, an app tray, screenshots (region / window / screen, with
editing), screen recording, a lock screen, and a Hyprland config that ships with ~110
shortcuts.

## Install

You need **Hyprland 0.55+** (the Lua config), **Quickshell 0.3+**, **Rust** and **git**.

```sh
git clone https://github.com/ttherealdev/najm-shell ~/najm
cd ~/najm
./install.sh
```

Or in one line if you trust me:

```sh
curl -fsSL https://github.com/ttherealdev/najm-shell/raw/main/install.sh | bash
```

The installer checks your system, lets you pick what to install (the shell is the only
required part), builds the CLI and starts the shell. It backs up your Hyprland config
before touching it. A few flags:

| | |
|---|---|
| `./install.sh --yes` | install everything, no questions |
| `./install.sh --dry-run` | show what it would do and change nothing |
| `./install.sh --uninstall` | stop the shell and put your old Hyprland config back |

The log ends up in `~/.local/state/najm/install.log` if something goes wrong.

<details>
<summary><b>Things the shell calls (most of them you already have)</b></summary>

<br>

| | used for |
|---|---|
| `grim`, `swappy` | screenshots and editing them |
| `wl-clipboard` | clipboard history |
| `libnotify` (`notify-send`) | notifications from scripts |
| `ffmpeg` | video wallpapers and their thumbnails |
| `gpu-screen-recorder` | screen recording |
| `hyprpicker` | colour picker |
| `NetworkManager`, `bluez` | Wi-Fi and Bluetooth pages |
| `dconf` | GTK dark/light and cursor theme |

Fonts: **Inter** for text and **Material Symbols Rounded** for icons.

</details>

<details>
<summary><b>Doing it by hand</b></summary>

<br>

```sh
cd ~/najm/cli && cargo build --release
ln -s ~/najm/cli/target/release/najm ~/.local/bin/najm
najm hypr install        # optional: the Hyprland config, yours is backed up
najm setup all           # optional: kitty, fish, starship, fastfetch, nvim, strata
quickshell -c ~/najm
```

</details>

## Shortcuts

The ones you'll want on day one. `Super + /` shows all of them, and Settings → Keyboard →
Shortcuts lets you rebind anything.

| keys | does |
|---|---|
| `Super + Space` | launcher |
| `Super + Return` | terminal |
| `Super + Q` | close the window |
| `Super + W` | wallpapers |
| `Super + N` | notifications |
| `Super + V` | clipboard |
| `Super + A` | quick settings |
| `Super + I` | settings |
| `Super + O` | window menu |
| `Super + T` | float / tile |
| `Super + H` / `Super + Shift + H` | hide a window / bring hidden ones back |
| `Super + E` | files |
| `Super + B` | browser |
| `Ctrl + Shift + Esc` | system monitor |
| `Super + Esc` | power menu |
| `Ctrl + Super + Alt + R` | restart the shell |

## The `najm` CLI

Anything that loops over a lot of data lives in Rust, not QML: the colour engine, fuzzy
search, thumbnails, the notification and clipboard database (SQLite), system stats. The
shell runs the CLI and reads JSON back. You can use it yourself too:

```sh
najm wallpaper random          # new wallpaper, everything recolours
najm theme apply               # push the current colours to your apps
najm hypr check                # config errors, clashing shortcuts, missing apps
najm hypr bind terminal "SUPER + Return"
najm apps set browser zen-beta.desktop
najm shot region               # screenshot
najm settings glass            # open a settings page directly
najm shell restart
```

`najm --help` and `najm <command> --help` list everything.

## Where things live

```
~/najm/                     the shell (this repo)
├── shell.qml               entry point
├── Bar.qml, ShellSurface.qml
├── modules/                bar, launcher, panels, settings, notifications, …
├── services/               one singleton per data source (audio, network, media, …)
├── theme/                  colours, sizes, motion
├── shaders/                the liquid surface
├── cli/                    the najm binary (Rust)
├── hypr/                   the Hyprland config
└── dotfiles/               kitty, fish, starship, fastfetch, nvim, strata

~/.config/najm/config.json  your settings (the settings window writes this)
~/.config/najm/binds.json   your shortcut changes
~/.config/najm/hypr.lua     your Hyprland overrides, never overwritten
```

If you want to hack on it, read [RULES.md](RULES.md) first. It's short, and it's why the
shell stays light: nothing loads until you open it, and nothing polls while it's hidden.

## NixOS

I run this on NixOS, and the system side (packages, fonts, services, Hyprland itself) is in
my other repo:

**→ [ttherealdev/nixos-config](https://github.com/ttherealdev/nixos-config)**

You don't need NixOS for najm. The installer works on any distro with Hyprland and
Quickshell. But if you're on Nix, that's the easiest way to get every dependency at once.

## AI use

I have used AI to help me develop this shell.

## Thanks

- [Quickshell](https://quickshell.org) for making a shell in QML possible at all
- [caelestia](https://github.com/caelestia-dots/shell), where I first saw panels that feel like they belong to the bar
- [serpantinum](https://github.com/ilyamiro/serpantinum) by ilyamiro: the wallpaper gallery is based on its code
- [material-colors](https://crates.io/crates/material-colors) for the Material You colour engine

## License

[AGPL-3.0](LICENSE). The wallpaper gallery comes from serpantinum, which is AGPL-3.0, so najm is too.
If you ship a modified najm, share your changes under the same licence.

---

<div align="center">
<sub>made by <a href="https://github.com/ttherealdev">TheRealDev</a> · if you take something, a star is nice ⭐</sub>
</div>
