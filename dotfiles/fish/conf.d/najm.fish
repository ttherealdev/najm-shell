test -d ~/.local/bin; and fish_add_path -g ~/.local/bin
status is-interactive; or exit

set -g fish_greeting ""

function najm_welcome
    set -l logo ~/.config/fastfetch/logo.txt
    set -l cols $COLUMNS
    test -n "$cols"; or set cols (tput cols)
    echo
    if test -f $logo
        set -l lines (cat $logo)
        set -l w 0
        for l in $lines
            set -l n (string length -- $l)
            test $n -gt $w; and set w $n
        end
        set -l pad (string repeat -n (math "max(0, floor(($cols - $w) / 2))") " ")
        set -l tints blue blue cyan cyan magenta magenta
        for i in (seq (count $lines))
            set -l t (math "min($i, "(count $tints)")")
            set_color --bold $tints[$t]
            echo "$pad$lines[$i]"
        end
        set_color normal
    end
    if not set -q najm_fetch_info; or not command -q fastfetch
        echo
        return
    end
    echo
    set -l out (fastfetch --pipe false 2>/dev/null)
    set -l w 0
    for l in $out
        set -l n (string length --visible -- $l)
        test $n -gt $w; and set w $n
    end
    set -l pad (string repeat -n (math "max(0, floor(($cols - $w) / 2))") " ")
    for l in $out
        echo "$pad$l"
    end
    echo
end
if not set -q NAJM_FETCHED
    set -gx NAJM_FETCHED 1
    najm_welcome
end

set -g fish_color_command blue
set -g fish_color_param normal
set -g fish_color_error red
set -g fish_color_quote green
set -g fish_color_autosuggestion brblack
set -g fish_color_comment brblack
set -g fish_color_operator cyan
set -g fish_color_valid_path --underline
set -g fish_pager_color_prefix blue --bold
set -g fish_pager_color_progress brblack

command -q starship; and starship init fish | source
command -q zoxide; and zoxide init fish --cmd cd | source
command -q fzf; and fzf --fish | source
if command -q eza
    alias ls 'eza --icons --group-directories-first'
    alias ll 'eza -l --icons --git --group-directories-first'
    alias la 'eza -la --icons --git --group-directories-first'
    alias tree 'eza --tree --icons'
end
command -q bat; and alias cat 'bat --paging=never --style=plain'
command -q nvim; and set -gx EDITOR nvim

abbr -a g git
abbr -a gs 'git status'
abbr -a gc 'git commit'
abbr -a gp 'git push'
abbr -a nrs 'sudo nixos-rebuild switch --flake /etc/nixos'
abbr -a v nvim
