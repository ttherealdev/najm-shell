local vars = require("najm.vars")
local json = require("najm.json")
local home = os.getenv("HOME")
local cfg  = (os.getenv("XDG_CONFIG_HOME") or (home .. "/.config")) .. "/najm"

local saved = {}
do
    local f = io.open(cfg .. "/monitors.json", "r")
    if f then
        local ok, data = pcall(json.decode, f:read("*a") or "")
        f:close()
        if ok and type(data) == "table" then saved = data end
    end
end

local seen = {}
local function add(m)
    local s = saved[m.output] or {}
    seen[m.output] = true
    hl.monitor({
        output    = m.output,
        mode      = s.mode or m.mode or "preferred",
        position  = s.position or m.position or "auto",
        scale     = s.scale or m.scale or 1,
        transform = s.transform or m.transform or 0,
        vrr       = s.vrr or m.vrr,
    })
end

for _, m in ipairs(vars.monitors) do add(m) end
for output, _ in pairs(saved) do
    if not seen[output] then add({ output = output }) end
end
