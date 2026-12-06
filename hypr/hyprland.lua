local home = os.getenv("HOME")
local cfg  = (os.getenv("XDG_CONFIG_HOME") or (home .. "/.config")) .. "/najm"
package.path = package.path .. ";" .. cfg .. "/?.lua"

local function maybe_create(file, content)
    local f = io.open(file)
    if f then f:close() return end
    os.execute("mkdir -p '" .. cfg .. "'")
    f = io.open(file, "w")
    if f then f:write(content or "") f:close() end
end

maybe_create(cfg .. "/hypr.lua", [[
-- Overrides for ~/.config/hypr/najm/vars.lua. Only list what you change, for example:
-- return {
--     terminal   = "kitty",
--     browser    = "firefox",
--     windowGapsIn = 3,
--     monitors   = { { output = "DP-1", mode = "2560x1440@144", position = "0x0", scale = 1 } },
-- }
return {}
]])
maybe_create(cfg .. "/hypr-user.lua", "-- Runs after everything else. Add your own binds, window rules, hl.config { ... }.\n")

require("najm.conf.monitors")
require("najm.conf.env")
require("najm.conf.general")
require("najm.conf.input")
require("najm.conf.misc")
require("najm.conf.animations")
require("najm.conf.decoration")
require("najm.conf.group")
require("najm.conf.autostart")
require("najm.conf.rules")
require("najm.conf.app_rules")
require("najm.conf.gestures")
require("najm.conf.look")
require("najm.binds.all")

require("hypr-user")

do
    local state = os.getenv("XDG_STATE_HOME") or (home .. "/.local/state")
    local f = io.open(state .. "/najm/game-mode", "r")
    if f then f:close() require("najm.conf.game") end
end
