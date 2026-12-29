local home = os.getenv("HOME")
local cfg  = (os.getenv("XDG_CONFIG_HOME") or (home .. "/.config")) .. "/najm"
local c    = require("najm.colors")

local function find_cli()
    local p = home .. "/.local/bin/najm"
    local f = io.open(p)
    if f then f:close() return p end
    return "najm"
end

local function on_path(program)
    for dir in (os.getenv("PATH") or "/usr/bin"):gmatch("[^:]+") do
        local f = io.open(dir .. "/" .. program)
        if f then f:close() return true end
    end
    return false
end

-- NOTE: NixOS apps may name their exact build, which stays the old version after an update.
local function lasting(cmd)
    local program, rest = cmd:match("^/nix/store/[^/%s]+/bin/(%S+)(.*)$")
    return program and on_path(program) and program .. rest or cmd
end

-- NOTE: The first one that is installed. What you pick in Settings › Default apps wins over these.
local function first(...)
    local all = { ... }
    for _, cmd in ipairs(all) do
        if on_path(cmd:match("^%S+")) then return cmd end
    end
    return all[1]
end

local vars = {
    cli              = find_cli(),
    terminal         = "kitty",
    browser          = first("zen-beta", "zen-browser", "firefox", "brave", "chromium", "google-chrome-stable"),
    editor           = first("zeditor", "zed", "code", "kitty -e nvim"),
    fileExplorer     = first("strata", "nautilus", "dolphin", "thunar", "nemo", "kitty -e yazi"),
    tuiFileExplorer  = "kitty -e yazi",
    audioSettings    = first("pwvucontrol", "pavucontrol", find_cli() .. " settings sound"),
    lockCmd          = find_cli() .. " lock",
    sleepCmd         = "systemctl suspend",

    -- NOTE: Empty: every screen gets its best mode. Settings › Screens keeps what you choose.
    monitors = {},

    kbLayout            = "us,ara",
    kbOptions           = "grp:caps_toggle",
    repeatDelay         = 250,
    repeatRate          = 35,
    touchpadDisableTyping = true,
    touchpadScrollFactor  = 0.3,
    gestureFingers      = 3,
    workspaceSwipeFingers = 4,
    gestureFingersMore  = 4,

    blurEnabled     = true,
    blurSpecialWs   = false,
    blurPopups      = true,
    blurInputMethods = true,
    blurSize        = 8,
    blurPasses      = 2,
    blurXray        = false,

    shadowEnabled     = true,
    shadowRange       = 15,
    shadowRenderPower = 4,
    shadowColour      = c.rgba("primary", "10"),

    workspaceGaps       = 20,
    windowGapsIn        = 5,
    windowGapsOut       = 10,
    singleWindowGapsOut = 20,

    windowOpacity       = 0.8,
    windowRounding      = 13,
    windowRoundingPower = 2,
    windowBorderSize    = 1,
    activeBorder        = c.rgba("primary", "e6"),
    inactiveBorder      = c.rgba("outline", "33"),

    cursorTheme  = "Bibata-Modern-Classic",
    cursorSize   = 24,
    qtPlatformTheme = "xdgdesktopportal",

    autostart = {
        "gnome-keyring-daemon --start --components=secrets",
        "/usr/lib/polkit-gnome/polkit-gnome-authentication-agent-1",
        "mpris-proxy",
        "trash-empty 30",
    },
}

do
    local json = require("najm.json")
    local read = function(p)
        local f = io.open(p, "r")
        if not f then return nil end
        local ok, v = pcall(json.decode, f:read("*a") or "")
        f:close()
        return ok and v or nil
    end
    local state = os.getenv("XDG_STATE_HOME") or (home .. "/.local/state")
    local scheme = read(state .. "/najm/scheme.json") or {}
    local cfgj = read((os.getenv("XDG_CONFIG_HOME") or (home .. "/.config")) .. "/najm/config.json") or {}
    local look = type(cfgj.look) == "table" and cfgj.look or {}
    local pick = look.cursor or "auto"
    vars.cursorTheme = (pick == "auto" or pick == "") and (scheme.dark == false and "Bibata-Modern-Classic" or "Bibata-Modern-Ice") or pick
    vars.cursorSize = tonumber(look.cursorSize) or vars.cursorSize
end

do
    local json = require("najm.json")
    local f = io.open((os.getenv("XDG_CONFIG_HOME") or (home .. "/.config")) .. "/najm/config.json", "r")
    if f then
        local ok, c = pcall(json.decode, f:read("*a") or "")
        f:close()
        local apps = ok and type(c) == "table" and c.apps or nil
        if type(apps) == "table" then
            for role, var in pairs({ terminal = "terminal", browser = "browser", files = "fileExplorer", editor = "editor" }) do
                local cmd = apps[role .. "Cmd"]
                if type(cmd) == "string" and cmd ~= "" then vars[var] = lasting(cmd) end
            end
        end
    end
end

local ok, user = pcall(require, "hypr")
if ok and type(user) == "table" then
    for k, v in pairs(user) do vars[k] = v end
elseif not ok and not tostring(user):find("module 'hypr' not found", 1, true) then
    hl.exec_cmd("notify-send -u critical 'Najm Hyprland config' " .. string.format("%q", tostring(user):sub(1, 300)))
end

return vars
