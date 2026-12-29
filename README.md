<div align="center">

# najm

**my rice 🍚, wanna eat?**

A Hyprland shell written in Rust, with its own little toolkit on Wayland and OpenGL.
The panels melt out of the bar like liquid, and the colours come from your wallpaper.

<img src="docs/screenshots/desktop.jpg" alt="najm on an empty workspace" width="100%">

| | |
|---|---|
| <img src="docs/screenshots/transition.jpg" alt="A new wallpaper spreading out as layers of cut paper"> | <img src="docs/screenshots/picker.jpg" alt="The wallpaper gallery"> |
| <img src="docs/screenshots/monitor.jpg" alt="The system monitor: which app used the CPU a minute ago"> | <img src="docs/screenshots/settings.jpg" alt="The settings window"> |

[Install](#install) · [What's in it](#whats-in-it) · [Shortcuts](#shortcuts) · [The CLI](#the-najm-cli) · [NixOS](#nixos)

</div>

---

I got tired of bars that look like a strip of buttons glued to the top of the screen, so I
started building my own. It turned into a whole shell. *Najm* (نجم) means "star" in
Arabic. It's what I use every day, so it's opinionated, but almost everything can be
changed from the settings window without touching a file.

It started out in QML with [Quickshell](https://quickshell.org). Version 2 is the same shell, with
the same look and animations, written again in Rust: about 55 MB of memory instead of 196 MB
with a picture as the wallpaper, and next to no CPU while nothing moves
(the system monitor looks every 5 seconds, about 0.4% of one core; it can be turned off).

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
apps, Zen browser, the Strata and Yazi file managers, mpv, Telegram and the cursor, in light or dark mode.

**Notification centre** (`Super + N`). A sheet on the right with filters per app, grouping,
search, unread/read, inline actions and replies where the app supports them, and do not
disturb. New notifications slide out of the bar and melt back into it.

**Emoji and GIFs** (`Super + .`). Every emoji with skin tones and styles, and GIF search with
your own Klipy or GIPHY key. A GIF can be copied as itself, a link, a video or a sticker.

**Clipboard** (`Super + V`). History with text, links, images, files and code tabs, a
preview, and pins for the things you paste every day.

**Quick settings** (`Super + A`). Power profile, Wi-Fi, Bluetooth, caffeine, game mode,
screen recording, lock, output and input volume, and per-app volume.

**Window menu** (`Super + O`, or click the title in the bar). Float, pin, fullscreen, move
to workspace, hide. Hidden windows don't get lost: `Super + Shift + H` brings them back.

**Weather.** The next 24 hours as a landscape: the sky turns from day to night, rain and snow fall at
their hours, and the hills are the temperature. Move over it to see an hour, or pick a day.

**Calculator** (its key, or `najm calc`). Percent, roots, degrees, units (`5 miles to km`) and a
history. It opens at once and costs nothing while closed.

**Music** (`Super + M`). The song sits beside the clock, with its cover. Press it for the player: a waveform
to drag, lyrics that follow the song, and an equalizer.

**Equalizer.** Ten bands for everything you hear: drag the curve while it plays, or take a preset and keep
your own. It follows you to headphones and leaves the volume keys alone. A plugin: switch it off and nothing
of it runs. (`najm eq`, `najm eq bass`; needs PipeWire with WirePlumber 0.5)

**Overview** (`Super + Y`). Zooms out to every workspace, with its windows live and in their places. Drag a
window to another workspace, type to find one, middle-click to close it.

**Devices.** What you plug in shows beside the apps in the launcher, as a picture: a phone or tablet,
a controller that moves as you press it, USB sticks with open and eject, headphones with their battery.

**System monitor.** Its own window, not a terminal app: CPU, memory, graphics, network and
disks on one screen. The chart is coloured by the app that used it, and moving over it shows what
ran at that moment. Processes are gathered by app, and an app can be paused or ended from its row.
It remembers the last 5 minutes, so you can open it after a lag and still see what did it.

**Settings** (`Super + I`). Sectioned pages: appearance (frame, bar, windows & glass, motion),
wallpaper & colours, launcher & player, notifications, connections (Wi-Fi, Ethernet, Bluetooth with a
page per device), sound, power & capture, keyboard (layouts, region, every shortcut,
editable) and default apps.

**Plugins.** Small programs in any language that add a tile, a bar button, a page or launcher
commands. They run only while they have something to do, and a broken one can't take the shell
down with it. [How to write one](docs/plugins.md).

Also: an app tray, screenshots (region / window / screen, with a
magnifier and editing), screen recording and instant replay, night light, a tablet as a second
screen, RGB lights in the wallpaper's colours, notices when a USB device comes or goes, a lock
screen, and a Hyprland config that ships with ~110 shortcuts.

## Install

**Arch and friends:** nothing to prepare. The installer shows what is missing and installs it with
pacman after asking. **NixOS and others:** it tells you what to add; you need **Hyprland 0.55+**
(the Lua config), **Rust 1.89+** and **git**. The first build takes a few minutes.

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
required part), builds it and starts it. It backs up your Hyprland config
before touching it. A few flags:

| | |
|---|---|
| `./install.sh --yes` | install everything, no questions |
| `./install.sh --no-packages` | never install packages, only say what is missing |
| `./install.sh --dry-run` | show what it would do and change nothing |
| `./install.sh --update` | get the latest najm, rebuild and restart it |
| `./install.sh --doctor` | check your setup, with a fix for each problem |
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
| `mpv` (its library) | video wallpapers |
| `ffmpeg` | thumbnails of videos, GIF stickers |
| `cava` | the bars in the music player |
| `hyprsunset` | night light |
| `brightnessctl`, `ddcutil` | screen brightness |
| `fd` | file search in the launcher |
| `gpu-screen-recorder` | screen recording |
| `hyprpicker` | colour picker |
| `NetworkManager`, `bluez` | Wi-Fi and Bluetooth pages |
| `dconf` | GTK dark/light and cursor theme |
| `gio` (glib), `gvfs` | the files on a phone |

Fonts: **Inter** for text and **Material Symbols Rounded** for icons.

To build it: `wayland`, `libxkbcommon`, `libglvnd` (EGL), `libpulse`, `pam` and `pkg-config`.
With Nix, `crates/shell.nix` brings them.

</details>

<details>
<summary><b>Doing it by hand</b></summary>

<br>

```sh
cd ~/najm/cli && cargo build --release
ln -s ~/najm/cli/target/release/najm ~/.local/bin/najm
cd ~/najm/crates && cargo build --release      # Nix: nix-shell shell.nix --run "cargo build --release"
najm hypr install        # optional: the Hyprland config, yours is backed up
najm setup all           # optional: kitty, fish, starship, fastfetch, nvim, strata, yazi, mpv, telegram
najm run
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
| `Super + Y` | overview |
| the calculator key | calculator |
| `Super + Esc` | power menu |
| `Ctrl + Super + Alt + R` | restart the shell |

## The `najm` CLI

Anything that loops over a lot of data lives in a command of its own: the colour engine, fuzzy
search, thumbnails, the notification and clipboard database (SQLite), system stats. The
shell runs it and reads JSON back. You can use it yourself too:

```sh
najm wallpaper random          # new wallpaper, everything recolours
najm theme apply               # push the current colours to your apps
najm hypr check                # config errors, clashing shortcuts, missing apps
najm hypr bind terminal "SUPER + Return"
najm apps set browser zen-beta.desktop
najm shot region               # screenshot
najm settings glass            # open a settings page directly
najm plugin install pomodoro   # or a git link
najm doctor                    # what is missing, and how to fix it
najm shell restart
```

`najm help` opens a little browser for all of them: type to search, arrows to move.
`najm <command> --help` tells everything about one.

## Where things live

```
~/najm/                     the shell (this repo)
├── crates/
│   ├── shell/              the shell: a folder for each part (bar, launcher, notifs, prefs, …)
│   │   └── src/services/   where data comes from (audio, network, media, …)
│   ├── ui/                 the toolkit: Wayland windows, layout, text, animation, drawing
│   └── core/               settings and plugins, shared with the command
├── cli/                    the najm command
├── shaders/                the wallpaper transitions
├── plugins/                the catalog, and Pomodoro as an example
├── hypr/                   the Hyprland config
├── dotfiles/               kitty, fish, starship, fastfetch, nvim, strata, yazi, mpv
└── shell.qml, modules/, …  the first version, in QML

~/.config/najm/config.json  your settings (the settings window writes this)
~/.config/najm/binds.json   your shortcut changes
~/.config/najm/hypr.lua     your Hyprland overrides, never overwritten
```

If you want to hack on it: nothing loads until you open it, nothing polls while it's hidden, and
nothing is drawn while nothing moves. Keep it that way. `cargo test` in `crates/` runs the tests.

### The first version

The QML shell is still here. With Quickshell 0.3+ installed, `najm run --qml` starts it and
remembers that; `najm run --rust` goes back. Settings, shortcuts and wallpapers are the same for both.

## NixOS

I run this on NixOS, and the system side (packages, fonts, services, Hyprland itself) is in
my other repo:

**→ [ttherealdev/nixos-config](https://github.com/ttherealdev/nixos-config)**

You don't need NixOS for najm. The installer works on any distro with Hyprland and Rust. But if you're on Nix, that's the easiest way to get every dependency at once.

## AI use

I have used AI to help me develop this shell.

## Thanks

- [Quickshell](https://quickshell.org), which the first version ran on and without which there would be no najm
- [smithay-client-toolkit](https://github.com/Smithay/client-toolkit), [cosmic-text](https://github.com/pop-os/cosmic-text) and [resvg](https://github.com/linebender/resvg), which the Rust one stands on
- skwd-wall / skwd-paper, where most of the wallpaper transitions come from
- [caelestia](https://github.com/caelestia-dots/shell), where I first saw panels that feel like they belong to the bar
- [material-colors](https://crates.io/crates/material-colors) for the Material You colour engine

## License

[MIT](LICENSE). Take it, rice it, break it, ship it. A credit back is appreciated, not required.

---

<div align="center">
<sub>made by <a href="https://github.com/ttherealdev">Anas Mohamed (ttherealdev)</a> · if you take something, a star is nice ⭐</sub>
</div>
