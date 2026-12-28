local v      = require("najm.vars")
local fn     = require("najm.util")
local json   = require("najm.json")
local toggle = require("najm.toggles")

local here = debug.getinfo(1, "S").source:sub(2):match("(.*/)binds/") or ""
local cfg  = (os.getenv("XDG_CONFIG_HOME") or (os.getenv("HOME") .. "/.config")) .. "/najm"

local function read(path)
    local f = io.open(path, "r")
    if not f then return nil end
    local text = f:read("*a")
    f:close()
    local ok, data = pcall(json.decode, text or "")
    if ok then return data end
    hl.exec_cmd("notify-send -u critical 'najm shortcuts' " .. string.format("%q", path .. ": " .. tostring(data):sub(1, 200)))
end

local function sub(cmd) return (cmd:gsub("%${(%w+)}", function(k) return tostring(v[k] or "") end)) end
local function sh(cmd) return hl.dsp.exec_cmd(cmd) end

local function ws_target(i)
    local a = hl.get_active_workspace()
    local id = a and a.id or 1
    return math.floor((id - 1) / 10) * 10 + i
end

local drag = { on = false, win = nil }

local function step(d)
    return function()
        if drag.on then
            drag.win = drag.win or hl.get_active_window()
            if drag.win then
                hl.dispatch(hl.dsp.window.move({ workspace = d, window = "address:" .. drag.win.address }))
                return
            end
        end
        hl.dispatch(hl.dsp.focus({ workspace = d }))
    end
end

local actions = {
    close        = function() return hl.dsp.window.close() end,
    kill         = function() return hl.dsp.window.kill() end,
    float        = function() return hl.dsp.window.float({ action = "toggle" }) end,
    fullscreen   = function() return hl.dsp.window.fullscreen({ mode = "fullscreen" }) end,
    maximize     = function() return hl.dsp.window.fullscreen({ mode = "maximized" }) end,
    pin          = function() return hl.dsp.window.pin() end,
    center       = function() return hl.dsp.window.center() end,
    split        = function() return hl.dsp.layout("togglesplit") end,
    drag         = function() return hl.dsp.window.drag() end,
    ["drag-resize"] = function() return hl.dsp.window.resize() end,
    exit         = function() return hl.dsp.exit() end,
    ["screen-off"] = function() return function() hl.exec_cmd("sleep 0.4; hyprctl dispatch 'hl.dsp.dpms({ action = \"off\" })'") end end,
    normalize    = function()
        return function()
            local a = hl.get_active_window()
            if a and not a.floating then hl.dispatch(hl.dsp.window.float()) end
            hl.dispatch(hl.dsp.window.resize(fn.resize_by_screen(55, 70)))
            hl.dispatch(hl.dsp.window.center())
        end
    end,
    pip = function()
        return function()
            local a = hl.get_active_window()
            if not a then return end
            if not a.floating then hl.dispatch(hl.dsp.window.float()) end
            for _, x in ipairs(fn.move_actions(a) or {}) do hl.dispatch(x) end
            hl.dispatch(hl.dsp.window.pin({ action = "on", window = "address:" .. a.address }))
        end
    end,
    ["group.toggle"] = function() return hl.dsp.group.toggle() end,
    ["group.out"]    = function() return hl.dsp.window.move({ out_of_group = true }) end,
    ["group.lock"]   = function() return hl.dsp.group.lock_active() end,
    ["group.next"]   = function() return hl.dsp.group.next() end,
    ["group.prev"]   = function() return hl.dsp.group.prev() end,
    focus  = function(dir) return hl.dsp.focus({ direction = dir }) end,
    move   = function(dir) return hl.dsp.window.move({ direction = dir }) end,
    cycle  = function(d) return hl.dsp.window.cycle_next(d == "prev" and { next = false } or nil) end,
    resize = function(arg)
        local x, y = arg:match("(-?%d+),(-?%d+)")
        return fn.resize_active_window(tonumber(x), tonumber(y))
    end,
    ["ws.go"]   = function(i) i = tonumber(i); return function() hl.dispatch(hl.dsp.focus({ workspace = ws_target(i) })) end end,
    ["ws.move"] = function(i) i = tonumber(i); return function() hl.dispatch(hl.dsp.window.move({ workspace = ws_target(i) })) end end,
    ["ws.send"] = function(i) i = tonumber(i); return function() hl.dispatch(hl.dsp.window.move({ workspace = ws_target(i), follow = false })) end end,
    ["ws.step"]  = step,
    ["ws.carry"] = function(d) return hl.dsp.window.move({ workspace = d }) end,
    ["ws.empty"] = function() return hl.dsp.focus({ workspace = "empty" }) end,
    ["ws.last"]  = function() return hl.dsp.focus({ workspace = "previous" }) end,
    ["ws.scratch"]   = function() return hl.dsp.window.move({ workspace = "special:special" }) end,
    ["ws.unscratch"] = function() return hl.dsp.window.move({ workspace = "e+0" }) end,
    special = function(name) return toggle(name, v.cli) end,

    hide   = function() return hl.dsp.window.move({ workspace = "special:minimized", follow = false }) end,
    unhide = function() return hl.dsp.workspace.toggle_special("minimized") end,

    touchpad = function()
        local on = true
        return function()
            on = not on
            local ok, devs = pcall(hl.get_devices)
            local found = false
            for _, d in ipairs(ok and type(devs) == "table" and (devs.mice or devs) or {}) do
                local name = type(d) == "table" and d.name or nil
                if name and name:lower():find("touchpad", 1, true) then
                    found = true
                    pcall(hl.device, { name = name, enabled = on })
                end
            end
            hl.exec_cmd("notify-send -a najm -t 1500 'Touchpad' '" .. (found and (on and "On" or "Off") or "No touchpad found") .. "'")
        end
    end,
}

local function action(spec)
    local kind, rest = spec:match("^(%S+)%s*(.*)$")
    if kind == "najm" then return sh(v.cli .. (rest ~= "" and " " .. rest or "")) end
    if kind == "exec" then return sh(sub(rest)) end
    if kind == "float-exec" then return hl.dsp.exec_cmd(sub(rest), { float = true, center = true }) end
    local name, arg = spec:match("^([^:]+):?(.*)$")
    local f = actions[name]
    if not f then
        hl.exec_cmd("notify-send 'najm shortcuts' " .. string.format("%q", "Unknown action: " .. spec))
        return nil
    end
    return f(arg)
end

local flagsets = {
    -- NOTE: The overview keeps all shortcuts to itself. The media keys and its own still have to get through.
    locked = { locked = true, dont_inhibit = true }, always = { dont_inhibit = true }, ["repeat"] = { repeating = true }, mouse = { mouse = true }, release = { release = true },
}
local function flags(list, key)
    local out
    for _, f in ipairs(list or {}) do

        if not (f == "repeat" and key:lower():find("mouse", 1, true)) then
            out = out or {}
            for k, val in pairs(flagsets[f] or {}) do out[k] = val end
        end
    end
    return out
end

local defaults = read(here .. "binds.json") or { binds = {} }
local mine     = read(cfg .. "/binds.json") or {}

for _, b in ipairs(defaults.binds) do
    local keys = mine[b.id] ~= nil and mine[b.id] or b.keys
    if type(keys) == "string" then keys = { keys } end
    for _, key in ipairs(keys or {}) do
        if key:find("{ws}", 1, true) then
            for i = 1, 10 do
                local a = action((b["do"]:gsub("{ws}", tostring(i))))
                if a then hl.bind((key:gsub("{ws}", tostring(i % 10))), a, flags(b.flags, key)) end
            end
        else
            local a = action(b["do"])
            if a then hl.bind(key, a, flags(b.flags, key)) end
        end
    end
end

for _, b in ipairs(defaults.binds) do
    if b["do"] == "drag" then
        local keys = mine[b.id] ~= nil and mine[b.id] or b.keys
        if type(keys) == "string" then keys = { keys } end
        for _, key in ipairs(keys or {}) do
            hl.bind(key, function()
                drag.on, drag.win = true, nil
                hl.timer(function()
                    if drag.on and not drag.win then drag.win = hl.get_active_window() end
                end, { timeout = 40, type = "oneshot" })
            end, { non_consuming = true })
            local button = key:match("mouse:%d+")
            local plain = button or key:match("[^+%s]+$")
            hl.bind(plain, function() drag.on, drag.win = false, nil end, { release = true, ignore_mods = true, non_consuming = true })
        end
    end
end

hl.define_submap("najm_rec", function()
    hl.bind("CTRL + ALT + SHIFT + SUPER + F12", hl.dsp.submap("reset"))
end)
