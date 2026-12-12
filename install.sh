#!/usr/bin/env bash
set -Eeuo pipefail

REPO_URL="https://github.com/ttherealdev/najm-shell"
NIXOS_URL="https://github.com/ttherealdev/nixos-config"
INSTALL_DIR="${NAJM_SHELL:-$HOME/najm}"
LOG="${XDG_STATE_HOME:-$HOME/.local/state}/najm/install.log"
VERSION="1.0.0"

ASSUME_YES=0
DRY_RUN=0
MODE="install"

if [[ -t 1 && -z "${NO_COLOR:-}" ]]; then
    B=$'\e[1m'; D=$'\e[2m'; I=$'\e[3m'; R=$'\e[0m'
    C1=$'\e[38;5;117m'; C2=$'\e[38;5;183m'; C3=$'\e[38;5;222m'
    OK=$'\e[38;5;114m'; ERR=$'\e[38;5;203m'; WARN=$'\e[38;5;221m'; DIM=$'\e[38;5;244m'
else
    B=; D=; I=; R=; C1=; C2=; C3=; OK=; ERR=; WARN=; DIM=
fi

usage() {
    cat <<EOF
${B}najm installer${R} ${DIM}v$VERSION${R}

  ${C1}./install.sh${R}              interactive install
  ${C1}./install.sh --yes${R}        install everything, no questions
  ${C1}./install.sh --dry-run${R}    show what would happen, change nothing
  ${C1}./install.sh --uninstall${R}  remove najm, put your old Hyprland config back

  one-liner:  ${DIM}curl -fsSL $REPO_URL/raw/main/install.sh | bash${R}
EOF
}

for a in "$@"; do
    case "$a" in
        -y|--yes) ASSUME_YES=1 ;;
        -n|--dry-run) DRY_RUN=1 ;;
        -u|--uninstall) MODE="uninstall" ;;
        -h|--help) usage; exit 0 ;;
        *) echo "unknown option: $a"; usage; exit 1 ;;
    esac
done

mkdir -p "$(dirname "$LOG")"
: > "$LOG"

cols() { tput cols 2>/dev/null || echo 80; }
center() {
    local text="$1" plain w pad
    plain="$(printf '%s' "$text" | sed 's/\x1b\[[0-9;]*m//g')"
    w=${#plain}
    pad=$(( ( $(cols) - w ) / 2 )); (( pad < 0 )) && pad=0
    printf '%*s%s\n' "$pad" '' "$text"
}
rule() { printf '%s%s%s\n' "$DIM" "$(printf '─%.0s' $(seq 1 "$(( $(cols) < 72 ? $(cols) : 72 ))"))" "$R"; }

banner() {
    clear 2>/dev/null || true
    echo
    local lines=(
        "                  _         "
        "   ____  ____ _  (_)___ ___ "
        "  / __ \\/ __ \`/ / / __ \`__ \\"
        " / / / / /_/ / / / / / / / /"
        "/_/ /_/\\__,_/_/ /_/ /_/ /_/ "
        "           /___/            "
    )
    local tints=("$C1" "$C1" "$C2" "$C2" "$C3" "$C3")
    for k in "${!lines[@]}"; do center "${B}${tints[$k]}${lines[$k]}${R}"; done
    echo
    center "${D}a Hyprland shell that melts · ${I}my rice 🍚, wanna eat?${R}"
    center "${DIM}v$VERSION · by TheRealDev${R}"
    echo
}

say()  { printf '  %s\n' "$*"; }
info() { printf '  %s•%s %s\n' "$C1" "$R" "$*"; }
warn() { printf '  %s!%s %s\n' "$WARN" "$R" "$*"; }
fail() { printf '\n  %s✗ %s%s\n' "$ERR$B" "$*" "$R"; printf '  %ssee the log: %s%s\n\n' "$DIM" "$LOG" "$R"; exit 1; }

trap 'printf "\e[?25h"; fail "something went wrong on line $LINENO"' ERR
trap 'printf "\e[?25h\n"; exit 130' INT

step() {
    local title="$1"; shift
    if (( DRY_RUN )); then
        printf '  %s○%s %s %s(dry run: %s)%s\n' "$DIM" "$R" "$title" "$DIM" "$*" "$R"
        return 0
    fi
    printf '\e[?25l'
    ( "$@" ) >>"$LOG" 2>&1 &
    local pid=$! frames='⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏' i=0 t0=$SECONDS
    while kill -0 "$pid" 2>/dev/null; do
        printf '\r  %s%s%s %s %s%ds%s ' "$C1" "${frames:i++%${#frames}:1}" "$R" "$title" "$DIM" $(( SECONDS - t0 )) "$R"
        sleep 0.08
    done
    if wait "$pid"; then
        printf '\r\e[K  %s✓%s %s %s%ds%s\n' "$OK" "$R" "$title" "$DIM" $(( SECONDS - t0 )) "$R"
        printf '\e[?25h'
    else
        printf '\r\e[K  %s✗%s %s\n' "$ERR" "$R" "$title"
        printf '\e[?25h'
        tail -n 12 "$LOG" | sed "s/^/    ${DIM}/;s/$/${R}/"
        fail "$title failed"
    fi
}

ask() {
    (( ASSUME_YES )) && return 0
    local reply
    printf '  %s?%s %s %s[Y/n]%s ' "$C2" "$R" "$1" "$DIM" "$R"
    read -r reply </dev/tty || reply=y
    [[ -z "$reply" || "$reply" =~ ^[Yy] ]]
}

COMPONENTS=(
    "shell|The shell|bar, launcher, panels, notifications, wallpaper|1|locked"
    "hypr|Hyprland config|keybinds, rules, look · your config is backed up first|1|"
    "terminal|Terminal setup|kitty, fish, starship, fastfetch|1|"
    "nvim|Neovim setup|lazy.nvim, LSP, completion, telescope|1|"
    "strata|Strata style|floating cards and glass for the file manager|1|"
    "telegram|Telegram theme|Telegram Desktop follows your colours and dark / light mode|0|"
    "theme|App colours|kitty, Zed, Neovim, GTK, Zen, Strata follow the wallpaper|1|"
)
declare -A PICK

choose() {
    for c in "${COMPONENTS[@]}"; do IFS='|' read -r key _ _ def _ <<<"$c"; PICK[$key]=$def; done
    (( ASSUME_YES || DRY_RUN )) && return 0
    [[ -t 0 ]] || exec </dev/tty
    local cur=0 n=${#COMPONENTS[@]} key
    printf '\e[?25l'
    while true; do
        printf '  %sChoose what to install%s  %s↑↓ move · space toggle · enter go%s\n\n' "$B" "$R" "$DIM" "$R"
        for k in "${!COMPONENTS[@]}"; do
            IFS='|' read -r id title desc _ locked <<<"${COMPONENTS[$k]}"
            local box="${DIM}○${R}" mark=" "
            [[ ${PICK[$id]} == 1 ]] && box="${OK}●${R}"
            [[ $k == "$cur" ]] && mark="${C1}❯${R}"
            local lock=""; [[ -n "$locked" ]] && lock=" ${DIM}(required)${R}"
            printf '  %s %s %s%-16s%s %s%s%s%s\n' "$mark" "$box" "$B" "$title" "$R" "$DIM" "$desc" "$R" "$lock"
        done
        IFS= read -rsn1 key </dev/tty
        if [[ $key == $'\e' ]]; then
            read -rsn2 -t 0.01 key </dev/tty || true
            [[ $key == "[A" ]] && cur=$(( (cur - 1 + n) % n ))
            [[ $key == "[B" ]] && cur=$(( (cur + 1) % n ))
        elif [[ $key == " " ]]; then
            IFS='|' read -r id _ _ _ locked <<<"${COMPONENTS[$cur]}"
            [[ -z "$locked" ]] && PICK[$id]=$(( 1 - PICK[$id] ))
        elif [[ $key == "" ]]; then
            break
        fi
        printf '\e[%dA' $(( n + 2 ))
    done
    printf '\e[?25h\n'
}

have() { command -v "$1" >/dev/null 2>&1; }

preflight() {
    printf '  %sChecking your system%s\n\n' "$B" "$R"
    local missing=()
    if [[ -f /etc/NIXOS ]]; then info "NixOS ${DIM}(the companion config: $NIXOS_URL)${R}"; else info "$(. /etc/os-release 2>/dev/null; echo "${PRETTY_NAME:-Linux}")"; fi
    if have Hyprland || have hyprctl; then info "Hyprland $(hyprctl version -j 2>/dev/null | sed -n 's/.*"tag": *"\([^"]*\)".*/\1/p' | head -1)"; else missing+=(hyprland); fi
    if have quickshell || have qs; then info "Quickshell $(quickshell --version 2>/dev/null | head -1 | awk '{print $2}')"; else missing+=(quickshell); fi
    if have cargo; then info "Rust $(cargo --version | awk '{print $2}')"; elif have nix-shell; then info "Rust ${DIM}(through nix-shell)${R}"; else missing+=(cargo); fi
    have git || missing+=(git)
    for t in grim wl-copy notify-send; do have "$t" || warn "$t not found ${DIM}(screenshots, clipboard and notifications need it)${R}"; done
    if (( ${#missing[@]} )); then
        echo
        warn "missing: ${B}${missing[*]}${R}"
        if [[ -f /etc/NIXOS ]]; then
            say "${DIM}add them to environment.systemPackages (or take mine: $NIXOS_URL)${R}"
        else
            say "${DIM}install them with your package manager, then run this again${R}"
        fi
        (( DRY_RUN )) || fail "can't continue without them"
    fi
    echo
}

fetch_repo() {
    local here
    here="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" 2>/dev/null && pwd || true)"
    if [[ -n "$here" && -f "$here/shell.qml" ]]; then
        INSTALL_DIR="$here"
        info "using this copy: ${DIM}$INSTALL_DIR${R}"
    elif [[ -d "$INSTALL_DIR/.git" ]]; then
        step "Updating $INSTALL_DIR" git -C "$INSTALL_DIR" pull --ff-only
    else
        step "Downloading najm" git clone --depth 1 "$REPO_URL" "$INSTALL_DIR"
    fi
    export NAJM_SHELL="$INSTALL_DIR"
}

build_cli() {
    cd "$INSTALL_DIR/cli"
    if have cargo; then cargo build --release
    else nix-shell -p cargo gcc --run "cargo build --release"
    fi
}

link_cli() {
    mkdir -p "$HOME/.local/bin"
    ln -sfn "$INSTALL_DIR/cli/target/release/najm" "$HOME/.local/bin/najm"
}

najm() { "$INSTALL_DIR/cli/target/release/najm" "$@"; }

start_shell() {
    najm shell restart >/dev/null 2>&1 || (setsid quickshell -c "$INSTALL_DIR" >/dev/null 2>&1 &)
    sleep 3
}

install_all() {
    banner
    preflight
    choose
    printf '  %sInstalling%s\n\n' "$B" "$R"
    fetch_repo
    step "Building the najm CLI (Rust)" build_cli
    step "Putting najm in ~/.local/bin" link_cli
    [[ ${PICK[hypr]} == 1 ]] && step "Hyprland config (yours is backed up)" najm hypr install
    [[ ${PICK[terminal]} == 1 ]] && step "Terminal: kitty, fish, starship, fastfetch" najm setup terminal
    [[ ${PICK[nvim]} == 1 ]] && step "Neovim" najm setup nvim
    [[ ${PICK[strata]} == 1 ]] && step "Strata style" najm setup strata
    [[ ${PICK[telegram]} == 1 ]] && step "Telegram theme" najm setup telegram
    step "Starting the shell" start_shell
    [[ ${PICK[theme]} == 1 ]] && step "Colouring your apps" najm theme apply
    finish
}

finish() {
    echo
    rule
    printf '\n  %s%s✓ najm is in.%s  %sEnjoy the rice 🍚%s\n\n' "$OK" "$B" "$R" "$DIM" "$R"
    printf '  %sTry%s\n' "$B" "$R"
    printf '    %-22s %s\n' "${C1}Super + Space${R}" "launcher (type > for commands)"
    printf '    %-22s %s\n' "${C1}Super + W${R}" "wallpapers (the colours follow)"
    printf '    %-22s %s\n' "${C1}Super + N${R}" "notifications"
    printf '    %-22s %s\n' "${C1}Super + V${R}" "clipboard"
    printf '    %-22s %s\n' "${C1}Super + I${R}" "settings"
    printf '    %-22s %s\n' "${C1}Super + /${R}" "every shortcut"
    echo
    if ! echo ":$PATH:" | grep -q ":$HOME/.local/bin:"; then
        warn "${B}~/.local/bin${R} isn't on your PATH: add it to use the ${B}najm${R} command"
    fi
    printf '  %slog: %s%s\n' "$DIM" "$LOG" "$R"
    printf '  %sNixOS? the system side lives in %s%s\n\n' "$DIM" "$NIXOS_URL" "$R"
}

uninstall_all() {
    banner
    printf '  %sRemoving najm%s\n\n' "$B" "$R"
    ask "Stop the shell and put your old Hyprland config back?" || { say "nothing changed"; exit 0; }
    [[ -x "$INSTALL_DIR/cli/target/release/najm" ]] || fail "no najm at $INSTALL_DIR"
    step "Stopping the shell" sh -c "'$INSTALL_DIR/cli/target/release/najm' shell kill || true"
    step "Restoring your Hyprland config" najm hypr uninstall
    step "Removing ~/.local/bin/najm" rm -f "$HOME/.local/bin/najm"
    echo
    say "${OK}✓${R} done. Your settings stay in ${B}~/.config/najm${R}, the code in ${B}$INSTALL_DIR${R}."
    say "${DIM}delete them too if you want it all gone.${R}"
    echo
}

case "$MODE" in
    install) install_all ;;
    uninstall) uninstall_all ;;
esac
