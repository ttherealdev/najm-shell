pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io

Singleton {
    id: root

    readonly property string dir: Quickshell.env("HOME") + "/.config/najm"
    property bool ready: false
    readonly property string path: dir + "/config.json"

    readonly property alias frame: data.frame
    readonly property alias bar: data.bar
    readonly property alias player: data.player
    readonly property alias motion: data.motion
    readonly property alias launcher: data.launcher
    readonly property alias wallpaper: data.wallpaper
    readonly property alias colors: data.colors
    readonly property alias rgb: data.rgb
    readonly property alias idle: data.idle
    readonly property alias lock: data.lock
    readonly property alias shot: data.shot
    readonly property alias record: data.record
    readonly property alias sound: data.sound
    readonly property alias notifs: data.notifs
    readonly property alias clip: data.clip
    readonly property alias devices: data.devices
    readonly property alias keyboard: data.keyboard
    readonly property alias look: data.look
    readonly property alias apps: data.apps
    readonly property alias region: data.region
    readonly property alias weather: data.weather
    readonly property alias display: data.display
    readonly property alias night: data.night
    readonly property alias osd: data.osd
    readonly property alias emoji: data.emoji
    readonly property alias tablet: data.tablet
    readonly property alias plugins: data.plugins

    readonly property var defaults: ({
                                         frame: {
                                             enabled: true,
                                             size: 10,
                                             radius: 25,
                                             opacity: 1.0
                                         },
                                         bar: {
                                             popouts: "hover",
                                             popoutDelay: 180,
                                             showLogo: true,
                                             showTitle: true,
                                             titleWidth: 190,
                                             workspaces: 5,
                                             wsJelly: true,
                                             wsScroll: true,
                                             showLabels: true,
                                             indicators: true,
                                             rightGap: 2,
                                             layout: "spread",
                                             inset: 120,
                                             islandGap: 10,
                                             mirror: false,
                                             shadow: true,
                                             tray: true,
                                             trayMax: 5,
                                             trayPassive: false,
                                             style: "islands",
                                             height: 42,
                                             radius: 18,
                                             flare: 20,
                                             gap: 6
                                         },
                                         player: {
                                             hoverOpen: true,
                                             hoverDelay: 140,
                                             drift: true
                                         },
                                         launcher: {
                                             hoverOpen: true,
                                             hoverDelay: 120,
                                             categories: true,
                                             popIn: true,
                                             wallStyle: "gallery",
                                             wallPreview: true
                                         },
                                         motion: {
                                             speed: 1.0,
                                             deform: 1.0
                                         },
                                         wallpaper: {
                                             path: "",
                                             animated: true,
                                             pauseOnBattery: true,
                                             fit: "fill",
                                             rotate: 0,
                                             shuffle: true,
                                             transition: "random",
                                             transitionMs: 1600,
                                             pickerLayout: "slices"
                                         },
                                         idle: {
                                             caffeine: false,
                                             lockAfter: 10,
                                             screenOffAfter: 15,
                                             sleepAfter: 0,
                                             lockBeforeSleep: true,
                                             warn: true
                                         },
                                         lock: {
                                             blur: true,
                                             dim: 0.42,
                                             shapes: true,
                                             seconds: false,
                                             clock24: false,
                                             showDate: true,
                                             showMedia: true,
                                             showPower: true,
                                             showBattery: true,
                                             greeting: ""
                                         },
                                         shot: {
                                             mode: "region",
                                             copy: true,
                                             save: true,
                                             edit: false,
                                             cursor: false,
                                             freeze: true,
                                             delay: 0,
                                             format: "png",
                                             quality: 92,
                                             dir: "",
                                             loupe: true,
                                             ratio: "free"
                                         },
                                         record: {
                                             fps: 60,
                                             quality: "very_high",
                                             codec: "h264",
                                             container: "mp4",
                                             desktop: true,
                                             mic: false,
                                             cursor: true,
                                             copy: false,
                                             countdown: 3,
                                             dir: "",
                                             replay: false,
                                             replaySecs: 30
                                         },
                                         sound: {
                                             maxVolume: 100,
                                             step: 5,
                                             scrollStep: 5
                                         },
                                         notifs: {
                                             dnd: false,
                                             dndUntil: 0,
                                             popupAt: "clock",
                                             timeout: 6,
                                             criticalStays: true,
                                             history: true,
                                             maxPopups: 3,
                                             muted: [],
                                             privacy: false,
                                             showImages: true
                                         },
                                         devices: {
                                             usb: true,
                                             usbRemoved: true,
                                             usbInputs: true
                                         },
                                         clip: {
                                             enabled: true,
                                             max: 300
                                         },
                                         apps: {
                                             terminal: "kitty.desktop",
                                             terminalCmd: "kitty",
                                             browser: "",
                                             browserCmd: "",
                                             files: "",
                                             filesCmd: "",
                                             editor: "",
                                             editorCmd: ""
                                         },
                                         look: {
                                             managed: false,
                                             rounding: 13,
                                             roundingPower: 2,
                                             border: 1,
                                             gapsIn: 5,
                                             gapsOut: 10,
                                             singleGaps: 20,
                                             activeOpacity: 0.8,
                                             inactiveOpacity: 0.8,
                                             dimInactive: false,
                                             dimStrength: 0.2,
                                             blur: true,
                                             blurSize: 8,
                                             blurPasses: 2,
                                             blurVibrancy: 0.17,
                                             blurBrightness: 1.0,
                                             blurContrast: 0.89,
                                             blurNoise: 0.01,
                                             blurXray: false,
                                             blurPopups: true,
                                             shadow: true,
                                             shadowRange: 15,
                                             shadowPower: 4,
                                             shellBlur: true,
                                             cursor: "auto",
                                             cursorSize: 24
                                         },
                                         keyboard: {
                                             layouts: [
                                                 {
                                                     layout: "us",
                                                     variant: ""
                                                 },
                                                 {
                                                     layout: "ara",
                                                     variant: ""
                                                 }
                                             ],
                                             switchKey: "grp:caps_toggle",
                                             extraOptions: "",
                                             repeatDelay: 250,
                                             repeatRate: 35,
                                             numlock: false,
                                             showLayout: true
                                         },
                                         weather: {
                                             enabled: false,
                                             city: "",
                                             units: "metric",
                                             inBar: true
                                         },
                                         region: {
                                             clock24: false,
                                             seconds: false,
                                             showDate: true,
                                             dateFormat: "ddd d MMM"
                                         },
                                         colors: {
                                             apps: true,
                                             fromWallpaper: true,
                                             mode: "auto",
                                             variant: "tonal-spot",
                                             contrast: 0,
                                             pick: 0,
                                             source: "",
                                             strategy: "auto",
                                             preset: "",
                                             accent: "",
                                             hue: 0,
                                             chroma: 1,
                                             tint: 1,
                                             depth: 0,
                                             perWall: true,
                                             nightFrom: "19:00",
                                             nightTo: "07:00"
                                         }
                                     })

    function reset() {
        for (const group in defaults)
            for (const key in defaults[group])
                data[group][key] = defaults[group][key];
    }

    // The file is only ever written once it has been read. If it can't be read, the CLI repairs it from the last
    // good version (najm-core's store); writing our own defaults over it would lose everything.
    readonly property string cli: Quickshell.shellDir + "/cli/target/release/najm"
    property bool healthy: false
    property int repairs: 0
    function readable(text) {
        try {
            const v = JSON.parse(text);
            return v !== null && typeof v === "object";
        } catch (e) {
            return false;
        }
    }
    function loaded(ok) {
        healthy = ok;
        if (ok) {
            repairs = 0;
            ready = true;
        } else if (repairs < 3)
            repairSoon.restart();
    }
    // Someone may be halfway through writing it: look again before calling it damaged
    Timer {
        id: repairSoon
        interval: root.ready ? 1000 : 60
        onTriggered: {
            root.repairs++;
            if (root.ready && root.repairs === 1)
                file.reload();
            else if (root.ready)
                file.writeAdapter();
            else
                repair.running = true;
        }
    }
    Process {
        id: repair
        command: [root.cli, "config", "check"]
        onExited: file.reload()
    }
    function save() {
        saveSoon.stop();
        if (healthy)
            file.writeAdapter();
    }
    Timer {
        id: keepSoon
        interval: 3000
        onTriggered: keep.running = true
    }
    Process {
        id: keep
        command: [root.cli, "config", "snapshot"]
    }

    FileView {
        id: file
        path: root.path
        watchChanges: true
        onFileChanged: reload()
        onAdapterUpdated: saveSoon.restart()
        onLoadFailed: root.loaded(false)
        onLoaded: root.loaded(root.readable(text()))
        onSaved: {
            root.healthy = true;
            keepSoon.restart();
        }

        JsonAdapter {
            id: data
            property JsonObject frame: JsonObject {
                property bool enabled: true
                property int size: 10
                property int radius: 25
                property real opacity: 1.0
            }
            property JsonObject bar: JsonObject {
                property string style: "islands"
                property int gap: 6
                property int height: 42
                property int radius: 18
                property int flare: 20
                property string popouts: "hover"
                property int popoutDelay: 180
                property bool showLogo: true
                property bool showTitle: true
                property int titleWidth: 190
                property int workspaces: 5
                property bool wsJelly: true
                property bool wsScroll: true
                property bool showLabels: true
                property bool indicators: true
                property int rightGap: 2
                property string layout: "spread"
                property int inset: 120
                property int islandGap: 10
                property bool mirror: false
                property bool shadow: true
                property string panels: "morph"
                property bool tray: true
                property int trayMax: 5
                property bool trayPassive: false
            }
            property JsonObject player: JsonObject {
                property bool hoverOpen: true
                property int hoverDelay: 140
                property bool drift: true
            }
            property JsonObject launcher: JsonObject {
                property bool hoverOpen: true
                property int hoverDelay: 120
                property bool categories: true
                property bool popIn: true
                property string wallStyle: "gallery"
                property bool wallPreview: true
                property bool calc: true
                property bool emoji: true
                property bool files: true
            }
            property JsonObject wallpaper: JsonObject {
                property string path: ""
                property var folders: ["~/Pictures/Wallpapers"]
                property bool animated: true
                property bool pauseOnBattery: true
                property string fit: "fill"
                property int rotate: 0
                property bool shuffle: true
                property string transition: "random"
                property int transitionMs: 1600
                property string pickerLayout: "slices"
            }
            property JsonObject colors: JsonObject {
                property bool apps: true
                property bool fromWallpaper: true
                property string mode: "auto"
                property string variant: "tonal-spot"
                property real contrast: 0
                property int pick: 0
                property string source: ""
                property string strategy: "auto"
                property string preset: ""
                property string accent: ""
                property real hue: 0
                property real chroma: 1
                property real tint: 1
                property real depth: 0
                property bool perWall: true
                property string nightFrom: "19:00"
                property string nightTo: "07:00"
                property var appsOff: []
                property var saved: []
            }
            property JsonObject rgb: JsonObject {
                property bool enabled: false
                property string style: "gradient"
                property string source: "wallpaper"
                property var custom: ["#ff5f6d", "#ffc371", "#47e5bc"]
                property real brightness: 1
                property real vivid: 0.75
                property real hue: 0
                property bool reverse: false
                property bool sortHue: true
                property var targets: []
                property string address: ""
            }
            property JsonObject idle: JsonObject {
                property bool caffeine: false
                property int lockAfter: 10
                property int screenOffAfter: 15
                property int sleepAfter: 0
                property bool lockBeforeSleep: true
                property bool warn: true
            }
            property JsonObject lock: JsonObject {
                property bool blur: true
                property real dim: 0.42
                property bool shapes: true
                property bool seconds: false
                property bool clock24: false
                property bool showDate: true
                property bool showMedia: true
                property bool showPower: true
                property bool showBattery: true
                property string greeting: ""
            }
            property JsonObject shot: JsonObject {
                property string mode: "region"
                property bool copy: true
                property bool save: true
                property bool edit: false
                property bool cursor: false
                property bool freeze: true
                property int delay: 0
                property string format: "png"
                property int quality: 92
                property string dir: ""
                property bool loupe: true
                property string ratio: "free"
            }
            property JsonObject record: JsonObject {
                property int fps: 60
                property string quality: "very_high"
                property string codec: "h264"
                property string container: "mp4"
                property bool desktop: true
                property bool mic: false
                property bool cursor: true
                property bool copy: false
                property int countdown: 3
                property string dir: ""
                property bool replay: false
                property int replaySecs: 30
            }
            property JsonObject notifs: JsonObject {
                property bool dnd: false
                property real dndUntil: 0
                property string popupAt: "clock"
                property int timeout: 6
                property bool criticalStays: true
                property bool history: true
                property int maxPopups: 3
                property var muted: []
                property bool privacy: false
                property bool showImages: true
            }
            property JsonObject apps: JsonObject {
                property string terminal: "kitty.desktop"
                property string terminalCmd: "kitty"
                property string browser: ""
                property string browserCmd: ""
                property string files: ""
                property string filesCmd: ""
                property string editor: ""
                property string editorCmd: ""
            }
            property JsonObject look: JsonObject {
                property bool managed: false
                property int rounding: 13
                property real roundingPower: 2
                property int border: 1
                property int gapsIn: 5
                property int gapsOut: 10
                property int singleGaps: 20
                property real activeOpacity: 0.8
                property real inactiveOpacity: 0.8
                property bool dimInactive: false
                property real dimStrength: 0.2
                property bool blur: true
                property int blurSize: 8
                property int blurPasses: 2
                property real blurVibrancy: 0.17
                property real blurBrightness: 1.0
                property real blurContrast: 0.89
                property real blurNoise: 0.01
                property bool blurXray: false
                property bool blurPopups: true
                property bool shadow: true
                property int shadowRange: 15
                property int shadowPower: 4
                property bool shellBlur: true
                property bool shellXray: false
                property real shellIgnoreAlpha: 0.2
                property string cursor: "auto"
                property int cursorSize: 24
            }
            property JsonObject keyboard: JsonObject {
                property var layouts: [
                    {
                        layout: "us",
                        variant: ""
                    },
                    {
                        layout: "ara",
                        variant: ""
                    }
                ]
                property string switchKey: "grp:caps_toggle"
                property string extraOptions: ""
                property int repeatDelay: 250
                property int repeatRate: 35
                property bool numlock: false
                property bool showLayout: true
            }
            property JsonObject region: JsonObject {
                property bool clock24: false
                property bool seconds: false
                property bool showDate: true
                property string dateFormat: "ddd d MMM"
            }
            property JsonObject weather: JsonObject {
                property bool enabled: false
                property string city: ""
                property string units: "metric"
                property bool inBar: true
            }
            property JsonObject devices: JsonObject {
                property bool usb: true
                property bool usbRemoved: true
                property bool usbInputs: true
            }
            property JsonObject clip: JsonObject {
                property bool enabled: true
                property int max: 300
            }
            property JsonObject sound: JsonObject {
                property int maxVolume: 100
                property int step: 5
                property int scrollStep: 5
            }
            property JsonObject motion: JsonObject {
                property real speed: 1.0
                property real deform: 1.0
            }
            property JsonObject display: JsonObject {
                property var brightness: ({})
                property string brightnessMode: "auto"
                property int step: 5
            }
            property JsonObject night: JsonObject {
                property bool enabled: false
                property string schedule: "sun"
                property string from: "20:00"
                property string to: "07:00"
                property int temperature: 4000
                property int fade: 30
            }
            property JsonObject osd: JsonObject {
                property bool enabled: true
                property bool volume: true
                property bool brightness: true
                property bool keyboard: false
                property string position: "bottom"
                property int timeout: 1400
            }
            property JsonObject plugins: JsonObject {
                property bool emoji: true
                property bool night: true
                property bool tablet: false
                property bool rgb: false
            }
            property JsonObject tablet: JsonObject {
                property int width: 1920
                property int height: 1200
                property int refresh: 60
                property real scale: 1.25
                property string side: "right"
            }
            property JsonObject emoji: JsonObject {
                property string font: ""
                property int skin: 0
                property var recent: []
                property string gifProvider: "klipy"
                property string klipyKey: ""
                property string giphyKey: ""
                property string gifCopy: "gif"
                property string rating: "pg-13"
                property bool paste: false
            }
        }
    }
    IpcHandler {
        target: "config"
        function get(key: string): string {
            const [section, name] = key.split(".");
            const v = name ? data[section]?.[name] : data[section];
            return v === undefined ? "" : JSON.stringify(v);
        }
        function set(key: string, value: string): string {
            const [section, name] = key.split(".");
            if (!name || !data[section] || data[section][name] === undefined)
                return "unknown setting: " + key;
            let v;
            try {
                v = JSON.parse(value);
            } catch (e) {
                v = value;
            }
            data[section][name] = v;
            // whoever asked may read the file next
            root.save();
            return "ok";
        }
    }
    Timer {
        id: saveSoon
        interval: 250
        onTriggered: root.save()
    }
}
