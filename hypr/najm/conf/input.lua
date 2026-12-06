local vars = require("najm.vars")
local json = require("najm.json")

local kb = {}
do
    local f = io.open((os.getenv("XDG_CONFIG_HOME") or (os.getenv("HOME") .. "/.config")) .. "/najm/config.json", "r")
    if f then
        local ok, c = pcall(json.decode, f:read("*a") or "")
        f:close()
        if ok and type(c) == "table" and type(c.keyboard) == "table" then kb = c.keyboard end
    end
end
local layouts, variants = {}, {}
for _, l in ipairs(type(kb.layouts) == "table" and kb.layouts or {}) do
    layouts[#layouts + 1] = l.layout or "us"
    variants[#variants + 1] = l.variant or ""
end
local options = {}
for _, o in ipairs({ kb.switchKey, kb.extraOptions }) do if type(o) == "string" and o ~= "" then options[#options + 1] = o end end

hl.config({
    input = {
        kb_layout          = #layouts > 0 and table.concat(layouts, ",") or vars.kbLayout,
        kb_variant         = #layouts > 0 and table.concat(variants, ",") or "",
        kb_options         = kb.switchKey ~= nil and table.concat(options, ",") or vars.kbOptions,
        numlock_by_default = kb.numlock == true,
        repeat_delay       = tonumber(kb.repeatDelay) or vars.repeatDelay,
        repeat_rate        = tonumber(kb.repeatRate) or vars.repeatRate,
        focus_on_close     = 1,

        touchpad = {
            natural_scroll       = true,
            disable_while_typing = vars.touchpadDisableTyping,
            scroll_factor        = vars.touchpadScrollFactor,
        },
    },

    binds  = { scroll_event_delay = 0 },
    cursor = { hotspot_padding = 1 },
})
