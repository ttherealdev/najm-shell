local json = require("najm.json")
local f = io.open((os.getenv("XDG_CONFIG_HOME") or (os.getenv("HOME") .. "/.config")) .. "/najm/config.json", "r")
local look = {}
if f then
    local ok, c = pcall(json.decode, f:read("*a") or "")
    f:close()
    if ok and type(c) == "table" and type(c.look) == "table" then look = c.look end
end

if look.shellBlur ~= false then
    hl.layer_rule({ match = { namespace = "quickshell:shell" }, blur = true, ignore_alpha = 0.2 })
end

if look.managed == true then
    local n = function(k, d) return tonumber(look[k]) or d end
    hl.config({
        decoration = {
            rounding = math.floor(n("rounding", 13)), rounding_power = n("roundingPower", 2),
            active_opacity = n("activeOpacity", 1), inactive_opacity = n("inactiveOpacity", 1),
            dim_inactive = look.dimInactive == true, dim_strength = n("dimStrength", 0.2),
            blur = {
                enabled = look.blur ~= false, size = math.floor(n("blurSize", 8)), passes = math.floor(n("blurPasses", 2)),
                vibrancy = n("blurVibrancy", 0.17), brightness = n("blurBrightness", 1), contrast = n("blurContrast", 0.89),
                noise = n("blurNoise", 0.01), xray = look.blurXray == true, popups = look.blurPopups ~= false,
            },
            shadow = { enabled = look.shadow ~= false, range = math.floor(n("shadowRange", 15)), render_power = math.floor(n("shadowPower", 4)) },
        },
        general = { gaps_in = math.floor(n("gapsIn", 5)), gaps_out = math.floor(n("gapsOut", 10)), border_size = math.floor(n("border", 1)) },
    })

    local single = n("singleGaps", 20)
    if single < 0 then single = n("gapsOut", 10) end
    hl.workspace_rule({ workspace = "w[tv1]s[false]", gaps_out = math.floor(single) })
    hl.workspace_rule({ workspace = "f[1]s[false]", gaps_out = math.floor(single) })
end
