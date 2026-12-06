local json = require("najm.json")
local state = os.getenv("XDG_STATE_HOME") or (os.getenv("HOME") .. "/.local/state")

local palette = {
    background = "#131317", surface = "#131317", surface_container = "#201f23", surface_container_high = "#2a292e",
    outline = "#918f9a", on_surface = "#e5e1e7", on_surface_variant = "#c8c5d1",
    primary = "#c2c1ff", on_primary = "#2a2a60", primary_container = "#7171ac", on_primary_container = "#ffffff",
    secondary = "#c6c4e0", tertiary = "#e9b9d9", error = "#ffb4ab",
}

local function snake(name)
    return (name:gsub("^textOn", "on"):gsub("(%u)", "_%1"):lower())
end

local f = io.open(state .. "/najm/scheme.json", "r")
if f then
    local ok, scheme = pcall(json.decode, f:read("*a") or "")
    f:close()
    if ok and type(scheme) == "table" and type(scheme.colors) == "table" then
        for k, v in pairs(scheme.colors) do
            if type(v) == "string" and v:match("^#%x%x%x%x%x%x") then palette[snake(k)] = v:sub(1, 7) end
        end
    end
end

local function hex(name) return (tostring(palette[name] or palette.primary):gsub("^#", "")) end

return {
    palette = palette,
    hex     = hex,
    rgb     = function(name) return "rgb(" .. hex(name) .. ")" end,
    rgba    = function(name, alpha) return "rgba(" .. hex(name) .. (alpha or "ff") .. ")" end,
}
