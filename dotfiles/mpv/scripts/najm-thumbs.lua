-- najm: pictures on the seek bar. mpv's bar says where one belongs, thumbfast draws it.
-- Without thumbfast this does nothing.
local utils = require("mp.utils")
local size, shown
local frame = mp.create_osd_overlay("ass-events")

mp.register_script_message("thumbfast-info", function(json)
    local info = utils.parse_json(json) or {}
    size = not info.disabled and (info.width or 0) > 0 and info or nil
end)

local function hide()
    if shown then
        mp.commandv("script-message-to", "thumbfast", "clear")
        frame:remove()
        shown = false
    end
end

mp.observe_property("user-data/osc/draw-preview", "native", function(_, at)
    if not (at and size) then return hide() end
    local screen = mp.get_property_native("osd-dimensions") or {}
    local pad = 5
    local x = at.x + (at.w - size.width) / 2
    x = math.floor(math.max(pad * 2, math.min(x, (screen.w or 0) - size.width - pad * 2)))
    local y = math.floor(at.y + at.h - size.height)
    local w, h, r = size.width + pad * 2, size.height + pad * 2, 10
    local k = r * 0.45

    frame.res_x, frame.res_y = screen.w or 0, screen.h or 0
    local fill = mp.get_property("osd-border-color", "#FF000000"):sub(-6)
    fill = fill:sub(5, 6) .. fill:sub(3, 4) .. fill:sub(1, 2)
    frame.data = string.format("{\\an7\\pos(%d,%d)\\bord0\\shad0\\1c&H%s&\\p1}", x - pad, y - pad, fill)
        .. string.format("m %g 0 l %g 0 b %g 0 %g %g %g %g ", r, w - r, w - k, w, k, w, r)
        .. string.format("l %g %g b %g %g %g %g %g %g ", w, h - r, w, h - k, w - k, h, w - r, h)
        .. string.format("l %g %g b %g %g 0 %g 0 %g ", r, h, k, h, h - k, h - r)
        .. string.format("l 0 %g b 0 %g %g 0 %g 0", r, k, k, r)
    frame:update()
    mp.commandv("script-message-to", "thumbfast", "thumb", at["hover-sec"], x, y)
    shown = true
end)
