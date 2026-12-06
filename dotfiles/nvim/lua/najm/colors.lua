local M = {}
local file = vim.fn.stdpath("config") .. "/lua/najm/palette.lua"

function M.apply()
    package.loaded["najm.palette"] = nil
    local ok, p = pcall(require, "najm.palette")
    if not ok then return end
    vim.o.background = p.dark and "dark" or "light"
    local base = {}
    for k, v in pairs(p) do if k:match("^base0") then base[k] = v end end
    local okb, b16 = pcall(require, "mini.base16")
    if okb then b16.setup({ palette = base, use_cterm = false }) end
    local hl = vim.api.nvim_set_hl
    hl(0, "CursorLineNr", { fg = p.primary, bold = true })
    hl(0, "FloatBorder", { fg = p.outlineVariant, bg = p.base01 })
    hl(0, "NormalFloat", { bg = p.base01 })
    hl(0, "Visual", { bg = p.primaryContainer })
    hl(0, "IblIndent", { fg = p.outlineVariant })
    hl(0, "IblScope", { fg = p.primary })
    vim.g.colors_name = "najm"
end

function M.setup()
    M.apply()

    local w = (vim.uv or vim.loop).new_fs_event()
    if w then

        w:start(vim.fn.fnamemodify(file, ":h"), {}, vim.schedule_wrap(function(_, name)
            if name ~= "palette.lua" then return end
            M.apply()

            pcall(function() require("lualine").setup(require("lualine").get_config()) end)
        end))
    end
end
return M
