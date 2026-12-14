pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

// Optional parts of najm. Off means gone: no settings page, no tile, no launcher entry, nothing running.
// Settings › Plugins switches them.
Singleton {
    id: root

    readonly property var list: [
        {
            key: "emoji",
            name: "Emoji & GIFs",
            icon: "mood",
            what: "Super + . for every emoji with skin tones, GIF search, and GIFs as WhatsApp or Telegram stickers. Also :emoji in the launcher",
            page: "emoji",
            needs: ["wl-copy"],
            extra: ["ffmpeg"],
            extraWhy: "ffmpeg makes stickers and videos"
        },
        {
            key: "night",
            name: "Night light",
            icon: "nightlight",
            what: "Warmer colours in the evening, by sunset or by the clock, with a quick-panel switch",
            page: "night",
            needs: ["hyprsunset"]
        },
        {
            key: "tablet",
            name: "Tablet as a screen",
            icon: "tablet_android",
            what: "Any tablet or phone with Moonlight becomes a second monitor, over Wi-Fi or a USB cable",
            page: "tablet",
            needs: ["sunshine"],
            install: "NixOS: services.sunshine.enable = true · elsewhere: install Sunshine. Moonlight on the tablet"
        },
        {
            key: "rgb",
            name: "RGB lighting",
            icon: "lightbulb",
            what: "Your OpenRGB lights take the wallpaper's colours: gradients, mirror, stripes, per zone",
            page: "rgb",
            needs: ["openrgb"],
            install: "NixOS: services.hardware.openrgb.enable = true · elsewhere: OpenRGB with its SDK server on"
        }
    ]

    function on(key) {
        const v = Config.plugins[key];
        return v === undefined ? true : !!v;
    }
    function set(key, value) {
        Config.plugins[key] = value;
    }
    function info(key) {
        return list.find(p => p.key === key) ?? null;
    }

    // Which of the programs they use are installed
    property var found: ({})
    function scan() {
        if (!scanner.running)
            scanner.running = true;
    }
    Process {
        id: scanner
        running: true
        command: ["sh", "-c", 'for b in "$@"; do command -v "$b" >/dev/null 2>&1 && echo "$b"; done', "sh", "wl-copy", "ffmpeg", "hyprsunset",
            "sunshine", "openrgb"]
        stdout: StdioCollector {
            onStreamFinished: {
                const f = {};
                for (const b of text.split("\n"))
                    if (b.trim())
                        f[b.trim()] = true;
                root.found = f;
            }
        }
    }
    function missing(p) {
        return (p.needs ?? []).filter(b => !found[b]);
    }
}
