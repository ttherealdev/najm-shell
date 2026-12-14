pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Hyprland
import "../theme"

Singleton {
    id: root
    readonly property var cfg: Config.look

    readonly property var presets: ({
                                        crisp: {
                                            label: "Crisp",
                                            icon: "crop_square",
                                            note: "Sharp and clear, no glass",
                                            v: {
                                                rounding: 8,
                                                roundingPower: 2,
                                                border: 1,
                                                gapsIn: 4,
                                                gapsOut: 8,
                                                activeOpacity: 1,
                                                inactiveOpacity: 1,
                                                dimInactive: false,
                                                blur: false,
                                                shadow: true,
                                                shadowRange: 10,
                                                shadowPower: 3
                                            }
                                        },
                                        soft: {
                                            label: "Soft",
                                            icon: "rounded_corner",
                                            note: "Round, calm, a little glass",
                                            v: {
                                                rounding: 16,
                                                roundingPower: 3,
                                                border: 1,
                                                gapsIn: 6,
                                                gapsOut: 12,
                                                activeOpacity: 0.95,
                                                inactiveOpacity: 0.88,
                                                dimInactive: false,
                                                blur: true,
                                                blurSize: 8,
                                                blurPasses: 2,
                                                shadow: true,
                                                shadowRange: 18,
                                                shadowPower: 4
                                            }
                                        },
                                        glass: {
                                            label: "Glass",
                                            icon: "blur_on",
                                            note: "See-through windows, deep blur",
                                            v: {
                                                rounding: 18,
                                                roundingPower: 3,
                                                border: 1,
                                                gapsIn: 6,
                                                gapsOut: 14,
                                                activeOpacity: 0.85,
                                                inactiveOpacity: 0.75,
                                                dimInactive: false,
                                                blur: true,
                                                blurSize: 10,
                                                blurPasses: 3,
                                                blurVibrancy: 0.3,
                                                shadow: true,
                                                shadowRange: 22,
                                                shadowPower: 4
                                            }
                                        },
                                        minimal: {
                                            label: "Minimal",
                                            icon: "grid_on",
                                            note: "No gaps, no corners, all screen",
                                            v: {
                                                rounding: 0,
                                                roundingPower: 2,
                                                border: 1,
                                                gapsIn: 0,
                                                gapsOut: 0,
                                                activeOpacity: 1,
                                                inactiveOpacity: 1,
                                                dimInactive: true,
                                                dimStrength: 0.15,
                                                blur: false,
                                                shadow: false
                                            }
                                        },
                                        fast: {
                                            label: "Performance",
                                            icon: "speed",
                                            note: "Everything that costs frames off",
                                            v: {
                                                rounding: 6,
                                                roundingPower: 2,
                                                border: 1,
                                                gapsIn: 3,
                                                gapsOut: 6,
                                                activeOpacity: 1,
                                                inactiveOpacity: 1,
                                                dimInactive: false,
                                                blur: false,
                                                shadow: false
                                            }
                                        }
                                    })
    function apply(name) {
        const p = presets[name];
        if (!p)
            return;
        reading = true;
        for (const k in p.v)
            cfg[k] = p.v[k];
        reading = false;
        cfg.managed = true;
        applySoon.restart();
    }

    function set(key, value) {
        cfg[key] = value;
        if (!cfg.managed)
            cfg.managed = true;
    }
    function reset() {
        cfg.managed = false;
        Quickshell.execDetached(["hyprctl", "reload"]);
        readSoon.restart();
    }

    function f(v, d) {
        return Number(v).toFixed(d ?? 3);
    }
    readonly property string lua: `hl.config({ decoration = {
        rounding = ${Math.round(cfg.rounding)}, rounding_power = ${f(cfg.roundingPower, 2)},
        active_opacity = ${f(cfg.activeOpacity)}, inactive_opacity = ${f(cfg.inactiveOpacity)},
        dim_inactive = ${cfg.dimInactive}, dim_strength = ${f(cfg.dimStrength)},
        blur = { enabled = ${cfg.blur}, size = ${Math.round(cfg.blurSize)}, passes = ${Math.round(cfg.blurPasses)}, vibrancy = ${f(
    cfg.blurVibrancy)},
                 brightness = ${f(cfg.blurBrightness)}, contrast = ${f(cfg.blurContrast)}, noise = ${f(cfg.blurNoise, 4)}, xray = 
${cfg.blurXray}, popups = ${cfg.blurPopups} },
        shadow = { enabled = ${cfg.shadow}, range = ${Math.round(cfg.shadowRange)}, render_power = ${Math.round(cfg.shadowPower)} } },
        general = { gaps_in = ${Math.round(cfg.gapsIn)}, gaps_out = ${Math.round(cfg.gapsOut)}, border_size = ${Math.round(cfg.border)} } })
        hl.workspace_rule({ workspace = "w[tv1]s[false]", gaps_out = ${single} })
        hl.workspace_rule({ workspace = "f[1]s[false]", gaps_out = ${single} })`

    readonly property int single: cfg.singleGaps < 0 ? Math.round(cfg.gapsOut) : Math.round(cfg.singleGaps)
    onLuaChanged: if (cfg.managed && !reading)
                      applySoon.restart()
    Timer {
        id: applySoon
        interval: 120
        onTriggered: if (root.cfg.managed && !GameMode.enabled)
                         Hypr.configure(root.lua, "")
    }
    // The bar, frame and panels share the quickshell:shell layer
    readonly property string layerLua: `hl.layer_rule({ match = { namespace = "^quickshell:shell$" }, blur = ${cfg.shellBlur}, xray = ${cfg.shellXray
                                       }, ignore_alpha = ${f(Math.max(0, Math.min(0.9, cfg.shellIgnoreAlpha)), 2)} })`
    // Blur only shows through glass: switching it on at 100 % opacity makes the shell a little see-through
    function shellBlur(on) {
        cfg.shellBlur = on;
        if (on && Config.frame.opacity > 0.97)
            Config.frame.opacity = 0.82;
        if (on && !cfg.blur)
            set("blur", true);
    }
    onLayerLuaChanged: Hypr.configure(layerLua, "")
    // Runtime rules don't survive a Hyprland reload, and need sending once at start
    Component.onCompleted: layerSoon.restart()
    Timer {
        id: layerSoon
        interval: 400
        onTriggered: Hypr.configure(root.layerLua, "")
    }

    property bool reading: false
    readonly property var options: [["rounding", "decoration:rounding"], ["roundingPower", "decoration:rounding_power"], ["activeOpacity",
                                                                                                                          "decoration:active_opacity"],
        ["inactiveOpacity", "decoration:inactive_opacity"], ["dimInactive", "decoration:dim_inactive"], ["dimStrength",
                                                                                                         "decoration:dim_strength"], ["blur",
                                                                                                                                      "decoration:blur:enabled"],
        ["blurSize", "decoration:blur:size"], ["blurPasses", "decoration:blur:passes"], ["blurVibrancy", "decoration:blur:vibrancy"],
        ["blurBrightness", "decoration:blur:brightness"], ["blurContrast", "decoration:blur:contrast"], ["blurNoise",
                                                                                                         "decoration:blur:noise"],
        ["blurXray", "decoration:blur:xray"], ["blurPopups", "decoration:blur:popups"], ["shadow", "decoration:shadow:enabled"],
        ["shadowRange", "decoration:shadow:range"], ["shadowPower", "decoration:shadow:render_power"], ["gapsIn", "general:gaps_in"],
        ["gapsOut", "general:gaps_out"], ["border", "general:border_size"]]
    function read() {
        if (!cfg.managed && !reader.running)
            reader.running = true;
    }
    Timer {
        id: readSoon
        interval: 500
        onTriggered: root.read()
    }
    Process {
        id: reader
        command: ["sh", "-c", 'for o in "$@"; do hyprctl getoption "$o" -j | tr -d "\\n"; echo; done', "sh"].concat(root.options.map(o
                                                                                                                                     => o[1]))
        stdout: StdioCollector {
            onStreamFinished: {
                root.reading = true;
                text.trim().split("\n").forEach((l, i) => {
                    try {
                        const j = JSON.parse(l), key = root.options[i][0];
                        let v = j.int ?? j.float ?? (j.css !== undefined ? Number(String(j.css).split(" ")[0]) : j.custom !== undefined ? Number(
                                                                                                                                              String(j.custom).split(
                                                                                                                                                  " ")[0]) :
                                                                                                                                          undefined);
                        if (typeof root.cfg[key] === "boolean")
                            v = !!v;
                        if (v !== undefined && !isNaN(v))
                            root.cfg[key] = v;
                    } catch (e) {}
                });
                root.reading = false;
            }
        }
    }
    property int wanted: 0
    onWantedChanged: if (wanted > 0)
                         read()
    Connections {
        target: Hyprland
        function onRawEvent(e) {
            if (e.name !== "configreloaded")
                return;
            layerSoon.restart();
            if (root.cfg.managed)
                applySoon.restart();
        }
    }

    IpcHandler {
        target: "look"
        function reset(): void {
            root.reset();
        }
        function preset(name: string): void {
            root.apply(name);
        }
    }
}
