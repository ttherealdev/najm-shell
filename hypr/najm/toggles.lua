local json = require("najm.json")
local home = os.getenv("HOME")
local cfg  = (os.getenv("XDG_CONFIG_HOME") or (home .. "/.config")) .. "/najm"

local function default_config()
    return {
        communication = {
            discord  = { enable = true, match = { { class = "discord" } }, command = { "discord" }, move = true },
            whatsapp = { enable = true, match = { { class = "whatsapp" } }, move = true },
        },
        music = {
            spotify = { enable = true, match = { { class = "Spotify" }, { initial_title = "Spotify" }, { initial_title = "Spotify Free" } }, command = { "spicetify", "watch", "-s" }, move = true },
            feishin = { enable = true, match = { { class = "feishin" } }, move = true },
        },
        sysmon = {
            btop = { enable = true, match = { { class = "btop", title = "btop", workspace = { name = "special:sysmon" } } }, command = { "foot", "-a", "btop", "-T", "btop", "btop" } },
        },
        todo = {
            todoist = { enable = true, match = { { class = "todoist" } }, command = { "todoist" }, move = true },
        },
    }
end

local function merge(base, user)
    for category, apps in pairs(user) do
        base[category] = base[category] or {}
        for app_name, options in pairs(apps) do
            base[category][app_name] = base[category][app_name] or {}
            for key, value in pairs(options) do base[category][app_name][key] = value end
        end
    end
end

local function get_field(obj, key)
    local value = obj[key]
    if value == nil and type(key) == "string" then value = obj[(key:gsub("(%u)", "_%1")):lower()] end
    return value
end

local function deep_match(actual, expected)
    if type(expected) == "table" then
        if type(actual) ~= "table" and type(actual) ~= "userdata" then return false end
        for key, sub_expected in pairs(expected) do
            if not deep_match(get_field(actual, key), sub_expected) then return false end
        end
        return true
    end
    return actual and string.find(tostring(actual), tostring(expected), 1, true)
end

local function get_clients(clients, app, target_special)
    local found = {}
    if app and app.match then
        for _, window in ipairs(clients) do
            for _, rule in ipairs(app.match) do
                local all = true
                for key, expected in pairs(rule) do
                    if not deep_match(get_field(window, key), expected) then all = false break end
                end
                if all then
                    local ws = window.workspace and window.workspace.name
                    table.insert(found, { window = window, is_in_place = (ws == "special:" .. target_special) })
                    break
                end
            end
        end
    end
    return #found > 0, found
end

local function shell_join(argv)
    local quoted = {}
    for i, arg in ipairs(argv) do quoted[i] = "'" .. tostring(arg):gsub("'", [['"'"']]) .. "'" end
    return table.concat(quoted, " ")
end

local function load_config(cli)
    local config = default_config()
    local f = io.open(cfg .. "/hypr-toggles.json", "r")
    if not f then return config end
    local content = f:read("*a")
    f:close()
    local ok, parsed = pcall(json.decode, content)
    if ok and type(parsed) == "table" then
        merge(config, parsed)
    else
        local reason = ok and "expected a JSON object" or tostring(parsed):gsub("^.-:%d+: ", "")
        hl.exec_cmd("notify-send -a najm " .. shell_join({ "hypr-toggles.json is not valid", reason }))
    end
    return config
end

local function place_apps(apps, special_workspace)
    local target  = "special:" .. special_workspace
    local clients = hl.get_windows() or {}
    for _, app in pairs(apps) do
        if app.enable then
            local running, matches = get_clients(clients, app, special_workspace)
            if not running then
                if app.command then hl.dispatch(hl.dsp.exec_cmd(shell_join(app.command), { workspace = target })) end
            elseif app.move then
                for _, m in ipairs(matches) do
                    if not m.is_in_place then hl.dispatch(hl.dsp.window.move({ window = m.window, workspace = target, follow = false })) end
                end
            end
        end
    end
end

return function(special_workspace, cli)
    return function()
        local active = hl.get_active_special_workspace()
        if special_workspace == "specialws" then
            local target = active and active.name:gsub("^special:", "") or "special"
            return hl.dispatch(hl.dsp.workspace.toggle_special(target))
        end
        local on_correct = active and active.name == "special:" .. special_workspace
        if not on_correct then hl.dispatch(hl.dsp.focus({ workspace = "special:" .. special_workspace })) end
        local apps = load_config(cli)[special_workspace]
        if apps then place_apps(apps, special_workspace) end
        if on_correct then hl.dispatch(hl.dsp.workspace.toggle_special(special_workspace)) end
    end
end
