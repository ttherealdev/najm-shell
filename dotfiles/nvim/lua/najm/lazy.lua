local path = vim.fn.stdpath("data") .. "/lazy/lazy.nvim"
if not (vim.uv or vim.loop).fs_stat(path) then
    vim.fn.system({ "git", "clone", "--filter=blob:none", "--branch=stable", "https://github.com/folke/lazy.nvim.git", path })
end
vim.opt.rtp:prepend(path)

require("lazy").setup({
    { "echasnovski/mini.base16", lazy = false, priority = 1000 },
    { "nvim-lualine/lualine.nvim", opts = { options = { theme = "auto", section_separators = { left = "", right = "" }, component_separators = "" } } },
    { "folke/which-key.nvim", event = "VeryLazy", opts = { preset = "modern" } },
    { "lewis6991/gitsigns.nvim", event = "BufReadPre", opts = {} },
    { "windwp/nvim-autopairs", event = "InsertEnter", opts = {} },
    { "lukas-reineke/indent-blankline.nvim", main = "ibl", event = "BufReadPost", opts = { indent = { char = "│" }, scope = { enabled = true } } },
    { "stevearc/oil.nvim", cmd = "Oil", opts = { view_options = { show_hidden = true } } },
    { "nvim-tree/nvim-web-devicons", lazy = true },
    {
        "nvim-telescope/telescope.nvim", cmd = "Telescope", dependencies = { "nvim-lua/plenary.nvim" },
        keys = {
            { "<leader><space>", "<cmd>Telescope find_files<cr>", desc = "Find files" },
            { "<leader>/", "<cmd>Telescope live_grep<cr>", desc = "Search in files" },
            { "<leader>fb", "<cmd>Telescope buffers<cr>", desc = "Buffers" },
            { "<leader>fr", "<cmd>Telescope oldfiles<cr>", desc = "Recent files" },
            { "<leader>fh", "<cmd>Telescope help_tags<cr>", desc = "Help" },
        },
    },
    {
        "nvim-treesitter/nvim-treesitter", branch = "master", build = ":TSUpdate", event = "BufReadPost",
        main = "nvim-treesitter.configs",
        opts = { ensure_installed = { "lua", "nix", "rust", "python", "javascript", "typescript", "tsx", "json", "bash", "markdown", "qmljs", "toml", "yaml" },
                 highlight = { enable = true }, indent = { enable = true } },
    },

    {
        "saghen/blink.cmp", version = "1.*", event = "InsertEnter",
        opts = { keymap = { preset = "default", ["<CR>"] = { "accept", "fallback" }, ["<Tab>"] = { "select_next", "fallback" }, ["<S-Tab>"] = { "select_prev", "fallback" } },
                 completion = { documentation = { auto_show = true }, menu = { border = "rounded" } },
                 signature = { enabled = true } },
    },

    {
        "neovim/nvim-lspconfig", event = "BufReadPre",
        config = function()
            local servers = { "nil_ls", "lua_ls", "rust_analyzer", "pyright", "ts_ls", "bashls", "qmlls" }
            for _, s in ipairs(servers) do vim.lsp.enable(s) end
            vim.diagnostic.config({ virtual_text = { prefix = "●" }, float = { border = "rounded" }, severity_sort = true })
            vim.api.nvim_create_autocmd("LspAttach", { callback = function(e)
                local m = function(k, f, d) vim.keymap.set("n", k, f, { buffer = e.buf, desc = d }) end
                m("gd", vim.lsp.buf.definition, "Go to definition")
                m("gr", vim.lsp.buf.references, "References")
                m("K", vim.lsp.buf.hover, "Hover")
                m("<leader>ca", vim.lsp.buf.code_action, "Code action")
                m("<leader>cr", vim.lsp.buf.rename, "Rename")
                m("<leader>cf", function() vim.lsp.buf.format({ async = true }) end, "Format")
            end })
        end,
    },
}, { ui = { border = "rounded" }, change_detection = { notify = false } })
