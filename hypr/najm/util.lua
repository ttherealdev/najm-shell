local function wsaction(action, range, i)
    return function()
        local activews = hl.get_active_workspace()
        if activews then
            local id = activews.id
            local s  = (i - 1) * 10 + (id % 10)
            local t  = math.floor((id - 1) / 10) * 10 + i
            local z  = (range == "group") and s or t
            if action == "move" then
                return hl.dispatch(hl.dsp.window.move({ workspace = z }))
            else
                return hl.dispatch(hl.dsp.focus({ workspace = z }))
            end
        end
    end
end

local function resize_by_screen(x, y)
    local screen = hl.get_active_monitor()
    if screen and type(screen.width) == "number" and type(screen.height) == "number" then
        if not (x == 0 and y == 0) then
            local w = (x and x > 0) and math.floor(screen.width * x / 100) or screen.width
            local h = (y and y > 0) and math.floor(screen.height * y / 100) or screen.height
            return { x = w, y = h, relative = false }
        end
    end
end

local function resize_active_window(x, y)
    return function()
        local win = hl.get_active_window()
        if win and win.size then
            hl.dispatch(hl.dsp.window.resize({ x = win.size.x * (x / 100), y = win.size.y * (y / 100), relative = true }))
        else
            hl.dispatch(hl.dsp.no_op())
        end
    end
end

local function resizer(window, pattern, x_percent, y_percent, actions, exact, field)
    local value = window and window[field or "title"]
    if value and string.find(value, pattern, 1, exact) then
        local disp = (type(actions) == "table") and actions or { actions }
        for _, x in ipairs(disp) do hl.dispatch(x) end

        local sz = resize_by_screen(x_percent, y_percent)
        if sz then
            sz.window = window
            hl.dispatch(hl.dsp.window.resize(sz))
        end
        hl.dispatch(hl.dsp.window.set_prop({ prop = "keep_aspect_ratio", value = "true", window = window }))
    end
end

local function move_actions(win)
    local screen = hl.get_active_monitor()
    if screen and screen.width and screen.height and win and win.size then
        local monitor_height = screen.height / screen.scale
        local monitor_width  = screen.width / screen.scale
        local scale_factor   = (monitor_height / 4) / win.size.y
        local x_resize = math.floor(math.max(200, win.size.x * scale_factor))
        local y_resize = math.floor(math.max(150, win.size.y * scale_factor))
        local offset   = math.min(monitor_width, monitor_height) * 0.03
        return {
            hl.dsp.window.resize({ x = x_resize, y = y_resize, window = win }),
            hl.dsp.window.move({ x = math.floor(screen.x + monitor_width - x_resize - offset),
                                 y = math.floor(screen.y + monitor_height - y_resize - offset), relative = false, window = win }),
        }
    end
end

local function exec_if_installed(cmd)
    local prog = cmd:match("^(%S+)")
    if prog:sub(1, 1) == "/" then
        local f = io.open(prog)
        if f then f:close() hl.exec_cmd(cmd) end
    else
        hl.exec_cmd("command -v " .. prog .. " >/dev/null 2>&1 && " .. cmd)
    end
end

return {
    wsaction = wsaction, resize_by_screen = resize_by_screen, resize_active_window = resize_active_window,
    resizer = resizer, move_actions = move_actions, exec_if_installed = exec_if_installed,
}
