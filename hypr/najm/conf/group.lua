local vars = require("najm.vars")
local c    = require("najm.colors")

hl.config({
    group = {
        col = {
            border_active          = vars.activeBorder,
            border_inactive        = vars.inactiveBorder,
            border_locked_active   = vars.activeBorder,
            border_locked_inactive = vars.inactiveBorder,
        },
        groupbar = {
            font_family               = "JetBrains Mono NF",
            font_size                 = 15,
            gradients                 = true,
            gradient_round_only_edges = false,
            gradient_rounding         = 5,
            height                    = 25,
            indicator_height          = 0,
            gaps_in                   = 3,
            gaps_out                  = 3,
            text_color                = c.rgb("on_primary"),
            col = {
                active          = c.rgba("primary", "d4"),
                inactive        = c.rgba("outline", "d4"),
                locked_active   = c.rgba("primary", "d4"),
                locked_inactive = c.rgba("secondary", "d4"),
            },
        },
    },
})
