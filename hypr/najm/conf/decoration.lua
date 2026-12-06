local vars = require("najm.vars")

hl.config({
    decoration = {
        rounding         = vars.windowRounding,
        rounding_power   = vars.windowRoundingPower,
        active_opacity   = vars.windowOpacity,
        inactive_opacity = vars.windowOpacity,

        blur = {
            enabled           = vars.blurEnabled,
            xray              = vars.blurXray,
            special           = vars.blurSpecialWs,
            ignore_opacity    = true,
            new_optimizations = true,
            popups            = vars.blurPopups,
            input_methods     = vars.blurInputMethods,
            size              = vars.blurSize,
            passes            = vars.blurPasses,
        },

        shadow = {
            enabled      = vars.shadowEnabled,
            range        = vars.shadowRange,
            render_power = vars.shadowRenderPower,
            color        = vars.shadowColour,
        },
    },
})
