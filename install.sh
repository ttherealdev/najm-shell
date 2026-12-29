#!/usr/bin/env bash
# najm installer · ./install.sh --help
set -Eeuo pipefail

REPO_URL="https://github.com/ttherealdev/najm-shell"
NIXOS_URL="https://github.com/ttherealdev/nixos-config"
INSTALL_DIR="${NAJM_SHELL:-$HOME/najm}"
BRANCH="main"
STATE="${XDG_STATE_HOME:-$HOME/.local/state}/najm"
LOG="$STATE/install.log"
VERSION="2.0.0"
TESTED_HYPRLAND="0.57"

ASSUME_YES=0
DRY_RUN=0
NO_START=0
NO_PACKAGES=0
MODE="install"
ONLY=""
PLUGINS=""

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

  ${C1}./install.sh${R}                 install (asks what you want)
  ${C1}./install.sh --update${R}        pull the latest najm, rebuild, restart
  ${C1}./install.sh --doctor${R}        check your setup, with a fix for each problem
  ${C1}./install.sh --uninstall${R}     remove najm, put your old Hyprland config back

  ${B}options${R}
    -y, --yes               no questions: the defaults below
    -n, --dry-run           show what would happen, change nothing
        --dir PATH          where najm lives          ${DIM}(default ~/najm, or \$NAJM_SHELL)${R}
        --branch NAME       which branch to install   ${DIM}(default main)${R}
        --only LIST         only these parts          ${DIM}(hypr,terminal,nvim,strata,yazi,mpv,telegram,theme)${R}
        --plugins LIST      plugins to switch on      ${DIM}(emoji,night,tablet,rgb · "none")${R}
        --no-packages       never install packages, only say what is missing
        --no-start          don't start the shell at the end
    -v, --version           print the version

  one-liner:  ${DIM}curl -fsSL $REPO_URL/raw/main/install.sh | bash${R}
EOF
}

need_value() { [[ $# -ge 2 && -n "$2" && "$2" != -* ]] || { echo "$1 needs a value"; exit 1; }; }
while (( $# )); do
    case "$1" in
        -y|--yes) ASSUME_YES=1 ;;
        -n|--dry-run) DRY_RUN=1 ;;
        -u|--uninstall) MODE="uninstall" ;;
        --update) MODE="update" ;;
        --doctor) MODE="doctor" ;;
        --no-start) NO_START=1 ;;
        --no-packages) NO_PACKAGES=1 ;;
        --dir) need_value "$@"; INSTALL_DIR="${2/#\~/$HOME}"; shift ;;
        --branch) need_value "$@"; BRANCH="$2"; shift ;;
        --only) need_value "$@"; ONLY="$2"; shift ;;
        --plugins) need_value "$@"; PLUGINS="$2"; shift ;;
        -v|--version) echo "najm installer $VERSION"; exit 0 ;;
        -h|--help) usage; exit 0 ;;
        *) echo "unknown option: $1"; usage; exit 1 ;;
    esac
    shift
done

if (( EUID == 0 )); then
    echo "Run this as your own user, not root: najm lives in your home folder."
    exit 1
fi

# No terminal to answer in (curl | bash without a tty): take the defaults
if [[ ! -t 0 ]] && ! { : </dev/tty; } 2>/dev/null; then ASSUME_YES=1; fi

mkdir -p "$STATE"
[[ -f "$LOG" ]] && mv -f "$LOG" "$LOG.1"
: > "$LOG"
if command -v flock >/dev/null 2>&1; then
    exec 9>"$STATE/install.lock"
    flock -n 9 || { echo "Another najm install is running."; exit 1; }
fi

cols() { local c; c=$(tput cols 2>/dev/null || echo 80); echo "${c:-80}"; }
center() {
    local text="$1" plain pad
    plain="$(printf '%s' "$text" | sed 's/\x1b\[[0-9;]*m//g')"
    pad=$(( ( $(cols) - ${#plain} ) / 2 )); (( pad < 0 )) && pad=0
    printf '%*s%s\n' "$pad" '' "$text"
}
rule() { local w; w=$(cols); (( w > 72 )) && w=72; printf '%s%s%s\n' "$DIM" "$(printf '─%.0s' $(seq 1 "$w"))" "$R"; }

banner() {
    [[ -t 1 ]] && clear 2>/dev/null || true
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
    center "${DIM}installer v$VERSION · by TheRealDev${R}"
    echo
}

say()  { printf '  %s\n' "$*"; }
info() { printf '  %s•%s %s\n' "$C1" "$R" "$*"; }
good() { printf '  %s✓%s %s\n' "$OK" "$R" "$*"; }
warn() { printf '  %s!%s %s\n' "$WARN" "$R" "$*"; }
fail() { printf '\n  %s✗ %s%s\n' "$ERR$B" "$*" "$R"; printf '  %sthe log: %s%s\n\n' "$DIM" "$LOG" "$R"; exit 1; }
section() { printf '\n  %s%s%s\n\n' "$B" "$*" "$R"; }

trap 'printf "\e[?25h"; fail "something went wrong (line $LINENO)"' ERR
trap 'printf "\e[?25h\n"; exit 130' INT

# Run a step in the background with a spinner; its output goes to the log
step() {
    local title="$1"; shift
    if (( DRY_RUN )); then
        printf '  %s○%s %s %s(would run: %s)%s\n' "$DIM" "$R" "$title" "$DIM" "$*" "$R"
        return 0
    fi
    printf '\n== %s\n$ %s\n' "$title" "$*" >>"$LOG"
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

# ask "question" [y|n]: the default is Yes unless "n"
ask() {
    local def="${2:-y}" reply hint="[Y/n]"
    [[ $def == n ]] && hint="[y/N]"
    if (( ASSUME_YES )); then [[ $def == y ]] && return 0 || return 1; fi
    printf '  %s?%s %s %s%s%s ' "$C2" "$R" "$1" "$DIM" "$hint" "$R"
    read -r reply </dev/tty || reply=""
    [[ -z "$reply" ]] && reply="$def"
    [[ "$reply" =~ ^[Yy] ]]
}

have() { command -v "$1" >/dev/null 2>&1; }
in_hyprland() { [[ -n "${HYPRLAND_INSTANCE_SIGNATURE:-}" ]] && have hyprctl; }
on_nixos() { [[ -f /etc/NIXOS ]]; }
distro() { (. /etc/os-release 2>/dev/null; echo "${ID:-linux}"); }
najm() { "$INSTALL_DIR/cli/target/release/najm" "$@"; }

# ── What najm uses ──────────────────────────────────────────────────────
# bin | Arch package | nixpkgs | what it's for | 2 = can't run without it, 1 = nice to have, 0 = only for one plugin
DEPS=(
    "Hyprland|hyprland|hyprland|the window manager|2"
    "git|git|git|downloading and updating najm|2"
    "curl|curl|curl|weather and GIFs|2"
    "wl-copy|wl-clipboard|wl-clipboard|the clipboard|2"
    "fc-list|fontconfig|fontconfig|finding fonts|2"
    "kitty|kitty|kitty|the terminal|1"
    "fish|fish|fish|the terminal's shell|1"
    "starship|starship|starship|the prompt in the terminal|1"
    "fastfetch|fastfetch|fastfetch|the terminal's greeting|1"
    "nvim|neovim|neovim|the editor najm sets up|1"
    "grim|grim|grim|screenshots|1"
    "swappy|swappy|swappy|editing screenshots|1"
    "gpu-screen-recorder|gpu-screen-recorder|gpu-screen-recorder|screen recording|1"
    "ffmpeg|ffmpeg|ffmpeg|thumbnails of videos, GIF stickers|1"
    "mpv|mpv|mpv|video wallpapers|1"
    "cava|cava|cava|the bars in the music player|1"
    "hyprpicker|hyprpicker|hyprpicker|the colour picker|1"
    "brightnessctl|brightnessctl|brightnessctl|laptop screen brightness|1"
    "ddcutil|ddcutil|ddcutil|monitor brightness (DDC/CI)|1"
    "hyprsunset|hyprsunset|hyprsunset|night light|1"
    "fd|fd|fd|file search in the launcher|1"
    "dconf|dconf|dconf|dark / light and the cursor in GTK apps|1"
    "gio|glib2|glib|opening the files on a phone|1"
    "udisksctl|udisks2|udisks|opening and ejecting USB drives|1"
    "notify-send|libnotify|libnotify|notifications from scripts|1"
    "nmcli|networkmanager|networkmanager|the Wi-Fi page|1"
    "bluetoothctl|bluez-utils|bluez|the Bluetooth page|1"
    "ydotool|ydotool|ydotool|pasting emoji right away|0"
    "sunshine|AUR:sunshine|sunshine|plugin: tablet as a screen|0"
    "openrgb|openrgb|openrgb|plugin: RGB lighting|0"
)
# What the shell is built against: pkg-config name | Arch package. With Nix, crates/shell.nix brings them.
LIBS=(
    "wayland-client|wayland"
    "wayland-egl|wayland"
    "xkbcommon|libxkbcommon"
    "egl|libglvnd"
    "libpulse|libpulse"
    "pam|pam"
)
FONTS=(
    "inter|inter-font|inter|the shell's text"
    "material symbols rounded|ttf-material-symbols-variable|material-symbols|every icon"
    "noto color emoji|noto-fonts-emoji|noto-fonts-color-emoji|colour emoji"
    "nerd font|ttf-jetbrains-mono-nerd|nerd-fonts.jetbrains-mono|terminal icons"
)
RUST_NEEDED="1.89"

MISSING_REQ=()
MISSING_OPT=()
PKG_ARCH=()
PKG_EXTRA=()
PKG_NIX=()

version_lt() { [[ "$(printf '%s\n%s\n' "$1" "$2" | sort -V | head -1)" == "$1" && "$1" != "$2" ]]; }
rust_version() { cargo --version 2>/dev/null | awk '{print $2}' || true; }
on_arch() { (. /etc/os-release 2>/dev/null; [[ " ${ID:-} ${ID_LIKE:-} " == *" arch "* ]]) && have pacman; }
as_root() { if have sudo; then sudo "$@"; elif have doas; then doas "$@"; else return 1; fi; }

add_pkg() { # package, nix package, 0 = only for a plugin
    PKG_NIX+=("$2")
    if [[ $1 == AUR:* || $3 == 0 ]]; then PKG_EXTRA+=("${1#AUR:}"); else PKG_ARCH+=("$1"); fi
}

look_for() {
    MISSING_REQ=(); MISSING_OPT=(); PKG_ARCH=(); PKG_EXTRA=(); PKG_NIX=()
    local rv; rv="$(rust_version)"
    if ! have nix-shell; then
        if [[ -z "$rv" ]]; then
            # rustup without a toolchain has a cargo that can't do anything
            if have rustup; then MISSING_REQ+=("a Rust toolchain (rustup default stable)")
            else MISSING_REQ+=("cargo"); add_pkg rust cargo 2; fi
        elif version_lt "$rv" "$RUST_NEEDED"; then
            MISSING_REQ+=("Rust $RUST_NEEDED or newer (yours is $rv)")
        fi
        have cc || { MISSING_REQ+=("a C compiler"); add_pkg gcc gcc 2; }
        # Nix brings the libraries for the build by itself
        local l lib pkg
        have pkg-config || { MISSING_REQ+=("pkg-config"); add_pkg pkgconf pkg-config 2; }
        for l in "${LIBS[@]}"; do
            IFS='|' read -r lib pkg <<<"$l"
            have pkg-config && pkg-config --exists "$lib" 2>/dev/null && continue
            MISSING_REQ+=("$lib"); add_pkg "$pkg" "$pkg" 2
        done
    fi

    local d bin arch nix why req
    for d in "${DEPS[@]}"; do
        IFS='|' read -r bin arch nix why req <<<"$d"
        have "$bin" && continue
        [[ $bin == Hyprland ]] && have hyprctl && continue
        if [[ $req == 2 ]]; then MISSING_REQ+=("$bin"); else MISSING_OPT+=("$bin|$why"); fi
        add_pkg "$arch" "$nix" "$req"
    done
    local fonts f needle
    fonts="$({ fc-list : family 2>/dev/null || true; } | tr '[:upper:]' '[:lower:]')"
    for f in "${FONTS[@]}"; do
        IFS='|' read -r needle arch nix why <<<"$f"
        [[ $fonts == *"$needle"* ]] && continue
        MISSING_OPT+=("font: $needle|$why"); add_pkg "$arch" "$nix" 1
    done
}

preflight() {
    section "Your system"
    if on_nixos; then info "NixOS ${DIM}(the matching system config: $NIXOS_URL)${R}"
    else info "$(. /etc/os-release 2>/dev/null; echo "${PRETTY_NAME:-Linux}")"; fi

    if have hyprctl; then
        local hv
        hv=$({ hyprctl version -j 2>/dev/null || true; } | sed -n 's/.*"tag": *"v\{0,1\}\([0-9.]*\).*/\1/p' | head -1)
        if [[ -n "$hv" ]] && version_lt "$hv" "$TESTED_HYPRLAND"; then
            warn "Hyprland $hv ${DIM}(najm's config is Lua, made on $TESTED_HYPRLAND: update if it errors)${R}"
        else
            info "Hyprland ${hv:-found}"
        fi
        in_hyprland || warn "not inside a Hyprland session ${DIM}(fine: the shell starts next time you log in)${R}"
    fi
    local rv; rv="$(rust_version)"
    if [[ -n "$rv" ]]; then info "Rust $rv"
    elif have nix-shell; then info "Rust ${DIM}(borrowed from nix-shell for the build)${R}"; fi

    look_for
    if (( ${#MISSING_OPT[@]} == 0 && ${#MISSING_REQ[@]} == 0 )); then
        good "everything najm uses is installed"
        return 0
    fi
    if (( ${#MISSING_REQ[@]} )); then
        echo
        say "${B}Needed${R} ${DIM}(najm can't be built or run without them)${R}"
        printf "    ${WARN}○${R} %s\n" "${MISSING_REQ[@]}"
    fi
    if (( ${#MISSING_OPT[@]} )); then
        echo
        say "${B}Not installed${R} ${DIM}(najm works without them, minus the part each one does)${R}"
        local m
        for m in "${MISSING_OPT[@]}"; do printf '    %s○%s %-32s %s%s%s\n' "$DIM" "$R" "${m%%|*}" "$DIM" "${m#*|}" "$R"; done
    fi
    install_missing
    (( ${#MISSING_REQ[@]} == 0 || DRY_RUN )) || fail "still missing: ${MISSING_REQ[*]}. Install those, then run this again"
}

pacman_install() {
    as_root pacman -S --needed --noconfirm "$@" && return 0
    echo "If a download failed, your package list is old: run  sudo pacman -Syu  and then this again."
    return 1
}

install_missing() {
    echo
    if on_nixos; then
        say "${DIM}add to environment.systemPackages (or take $NIXOS_URL):${R}"
        say "  ${C1}${PKG_NIX[*]}${R}"
        say "${DIM}tablet: services.sunshine.enable · RGB: services.hardware.openrgb.enable · monitor brightness: hardware.i2c.enable${R}"
        return 0
    fi
    if ! on_arch; then
        say "${DIM}install them with your package manager (names may differ):${R}"
        say "  ${C1}${PKG_ARCH[*]} ${PKG_EXTRA[*]}${R}"
        return 0
    fi
    (( ${#PKG_EXTRA[@]} )) && say "${DIM}for plugins, if you want them (sunshine is in the AUR): ${PKG_EXTRA[*]}${R}"
    (( ${#PKG_ARCH[@]} )) || return 0
    local all; mapfile -t all < <(printf '%s\n' "${PKG_ARCH[@]}" | sort -u)
    say "${DIM}with pacman:${R} ${C1}${all[*]}${R}"
    echo
    if (( DRY_RUN )); then step "Installing ${#all[@]} packages" pacman_install "${all[@]}"; return 0; fi
    if (( NO_PACKAGES )) || ! ask "Install these ${#all[@]} packages now?"; then return 0; fi
    # ask for the password here: the step itself has no terminal to ask in
    if have sudo && ! sudo -n true 2>/dev/null; then
        sudo -v </dev/tty 2>/dev/tty || fail "can't install packages without your password. Run it yourself: sudo pacman -S --needed ${all[*]}"
    fi
    step "Installing ${#all[@]} packages" pacman_install "${all[@]}"
    hash -r
    look_for
}

# --- Choices  ---
# key | title | what | on by default
COMPONENTS=(
    "hypr|Hyprland config|keybinds, rules, look · yours is backed up first|1"
    "terminal|Terminal|kitty, fish, starship, fastfetch|1"
    "nvim|Neovim|lazy.nvim, LSP, completion, telescope|1"
    "strata|Strata look|floating cards and glass for the file manager|1"
    "yazi|Yazi look|calm layout, size and date, code previews in your colours|1"
    "mpv|mpv setup|sharp picture, remembers where you stopped, modern keys|1"
    "telegram|Telegram theme|follows your colours and dark / light|0"
    "theme|App colours|kitty, Zed, Neovim, GTK, Zen, Vesktop… follow the wallpaper|1"
)
PLUGIN_LIST=(
    "emoji|Emoji & GIFs|Super + . picker, GIF search, stickers|1|wl-copy"
    "night|Night light|warmer colours in the evening|1|hyprsunset"
    "tablet|Tablet as a screen|a tablet with Moonlight as a second monitor|0|sunshine"
    "rgb|RGB lighting|OpenRGB lights in the wallpaper's colours|0|openrgb"
)
declare -A PICK

defaults() {
    local c key def bin
    for c in "${COMPONENTS[@]}"; do IFS='|' read -r key _ _ def <<<"$c"; PICK[$key]=$def; done
    # plugins: on by default, or as soon as what they need is installed
    for c in "${PLUGIN_LIST[@]}"; do
        IFS='|' read -r key _ _ def bin <<<"$c"
        if [[ $def == 1 ]] || have "$bin"; then PICK[p:$key]=1; else PICK[p:$key]=0; fi
    done
    if [[ -n "$ONLY" ]]; then
        for c in "${COMPONENTS[@]}"; do IFS='|' read -r key _ <<<"$c"; PICK[$key]=0; done
        local k; IFS=',' read -ra want <<<"$ONLY"
        for k in "${want[@]}"; do [[ -n "${PICK[$k]+x}" ]] && PICK[$k]=1 || fail "--only: no part called '$k'"; done
    fi
    if [[ -n "$PLUGINS" ]]; then
        for c in "${PLUGIN_LIST[@]}"; do IFS='|' read -r key _ <<<"$c"; PICK[p:$key]=0; done
        if [[ "$PLUGINS" != none ]]; then
            local k; IFS=',' read -ra want <<<"$PLUGINS"
            for k in "${want[@]}"; do [[ -n "${PICK[p:$k]+x}" ]] && PICK[p:$k]=1 || fail "--plugins: no plugin called '$k'"; done
        fi
    fi
}

choose() {
    defaults
    (( ASSUME_YES || DRY_RUN )) && return 0
    [[ -n "$ONLY" && -n "$PLUGINS" ]] && return 0
    local rows=() c
    for c in "${COMPONENTS[@]}"; do rows+=("$c"); done
    rows+=("-")
    for c in "${PLUGIN_LIST[@]}"; do rows+=("p:$c"); done
    local cur=0 n=${#rows[@]} key lines
    section "Choose what to install"
    say "${DIM}↑↓ move · space switch · enter go${R}"
    echo
    printf '\e[?25l'
    while true; do
        lines=0
        for k in "${!rows[@]}"; do
            local row="${rows[$k]}"
            if [[ $row == "-" ]]; then
                printf '\n  %sPlugins%s %s(Settings › Plugins changes them later)%s\n' "$B" "$R" "$DIM" "$R"; lines=$((lines + 2)); continue
            fi
            local id title desc pk extra=""
            if [[ $row == p:* ]]; then
                IFS='|' read -r id title desc _ bin <<<"${row#p:}"; pk="p:$id"
                have "$bin" || extra=" ${WARN}needs $bin${R}"
            else
                IFS='|' read -r id title desc _ <<<"$row"; pk="$id"
            fi
            local box="${DIM}○${R}" mark=" "
            [[ ${PICK[$pk]} == 1 ]] && box="${OK}●${R}"
            [[ $k == "$cur" ]] && mark="${C1}❯${R}"
            printf '\e[K  %s %s %s%-20s%s %s%s%s%s\n' "$mark" "$box" "$B" "$title" "$R" "$DIM" "$desc" "$R" "$extra"
            lines=$((lines + 1))
        done
        IFS= read -rsn1 key </dev/tty
        if [[ $key == $'\e' ]]; then
            read -rsn2 -t 0.01 key </dev/tty || true
            local dir=0
            [[ $key == "[A" ]] && dir=-1
            [[ $key == "[B" ]] && dir=1
            if (( dir )); then
                cur=$(( (cur + dir + n) % n ))
                [[ ${rows[$cur]} == "-" ]] && cur=$(( (cur + dir + n) % n ))
            fi
        elif [[ $key == " " ]]; then
            local row="${rows[$cur]}" id
            if [[ $row == p:* ]]; then IFS='|' read -r id _ <<<"${row#p:}"; id="p:$id"; else IFS='|' read -r id _ <<<"$row"; fi
            PICK[$id]=$(( 1 - PICK[$id] ))
        elif [[ $key == "" ]]; then
            break
        fi
        printf '\e[%dA' "$lines"
    done
    printf '\e[?25h'
}

# --- Steps ---
fetch_repo() {
    local here
    here="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" 2>/dev/null && pwd || true)"
    if [[ -n "$here" && -f "$here/crates/Cargo.toml" ]]; then
        INSTALL_DIR="$here"
        info "using this copy: ${DIM}$INSTALL_DIR${R}"
        [[ $MODE == update && -d "$INSTALL_DIR/.git" ]] && pull_repo
    elif [[ -d "$INSTALL_DIR/.git" ]]; then
        pull_repo
    elif [[ -e "$INSTALL_DIR" && -n "$(ls -A "$INSTALL_DIR" 2>/dev/null)" ]]; then
        fail "$INSTALL_DIR exists and isn't najm: move it, or pick another place with --dir"
    else
        step "Downloading najm ($BRANCH)" git clone --depth 1 --branch "$BRANCH" "$REPO_URL" "$INSTALL_DIR"
    fi
    export NAJM_SHELL="$INSTALL_DIR"
}

OLD_REV=""
pull_repo() {
    if [[ -n "$(git -C "$INSTALL_DIR" status --porcelain --untracked-files=no 2>/dev/null)" ]]; then
        warn "you changed files in $INSTALL_DIR: not pulling, so nothing of yours gets lost ${DIM}(commit or stash, then --update)${R}"
        return 0
    fi
    OLD_REV="$(git -C "$INSTALL_DIR" rev-parse HEAD 2>/dev/null || true)"
    step "Getting the latest najm" git -C "$INSTALL_DIR" pull --ff-only
}

changelog() {
    [[ -z "$OLD_REV" ]] && return 0
    local new
    new="$(git -C "$INSTALL_DIR" rev-parse HEAD)"
    if [[ "$OLD_REV" == "$new" ]]; then info "already the latest"; return 0; fi
    section "What's new"
    git -C "$INSTALL_DIR" log --format="    ${C1}•${R} %s ${DIM}(%ar)${R}" "$OLD_REV..$new" | head -20
}

build_cli() {
    cd "$INSTALL_DIR/cli"
    if have cargo; then cargo build --release
    else nix-shell -p cargo gcc --run "cargo build --release"
    fi
}

build_shell() {
    cd "$INSTALL_DIR/crates"
    if ! have nix-shell; then cargo build --release
    elif have cargo; then nix-shell shell.nix --run "cargo build --release"
    else nix-shell -p cargo rustc gcc --run "nix-shell shell.nix --run 'cargo build --release'"
    fi
}

link_cli() {
    mkdir -p "$HOME/.local/bin"
    ln -sfn "$INSTALL_DIR/cli/target/release/najm" "$HOME/.local/bin/najm"
}

set_plugins() {
    local c key
    for c in "${PLUGIN_LIST[@]}"; do
        IFS='|' read -r key _ <<<"$c"
        if [[ ${PICK[p:$key]} == 1 ]]; then najm config set "plugins.$key" true; else najm config set "plugins.$key" false; fi
    done
}

start_shell() {
    # also ends the old QML shell, if that is the one that runs
    najm run --rust && najm shell restart
    sleep 1
    najm shell status
}

doctor_summary() {
    (( DRY_RUN )) && return 0
    local out last
    out="$(NAJM_SHELL="$INSTALL_DIR" najm doctor 2>&1 | sed 's/\x1b\[[0-9;]*m//g' || true)"
    printf '\n== doctor\n%s\n' "$out" >>"$LOG"
    last="$(printf '%s\n' "$out" | grep -E '^[0-9]+ problems?' | tail -1)"
    [[ -z "$last" ]] && return 0
    if [[ "$last" == 0\ problems* ]]; then good "health check: $last"
    else warn "health check: $last ${DIM}(najm doctor shows each with its fix)${R}"; fi
}

want() { [[ ${PICK[$1]:-0} == 1 ]]; }

install_all() {
    banner
    preflight
    choose
    section "Installing"
    fetch_repo
    step "Building the najm command" build_cli
    step "Building the shell (a few minutes the first time)" build_shell
    step "Putting najm in ~/.local/bin" link_cli
    if want hypr; then step "Hyprland config (yours is backed up)" najm hypr install; fi
    if want terminal; then step "Terminal: kitty, fish, starship, fastfetch" najm setup terminal; fi
    if want nvim; then step "Neovim" najm setup nvim; fi
    if want strata; then step "Strata look" najm setup strata; fi
    if want yazi; then step "Yazi look" najm setup yazi; fi
    if want mpv; then step "mpv setup" najm setup mpv; fi
    if want telegram; then step "Telegram theme" najm setup telegram; fi
    step "Plugins" set_plugins
    if (( NO_START )); then info "not starting the shell ${DIM}(--no-start)${R}"
    elif in_hyprland; then step "Starting the shell" start_shell
    else info "the shell starts when you log into Hyprland"; fi
    if want theme; then step "Colouring your apps" najm theme apply; fi
    doctor_summary
    finish
}

update_all() {
    banner
    section "Updating"
    [[ -d "$INSTALL_DIR" ]] || fail "no najm in $INSTALL_DIR: install it first"
    MODE=update
    fetch_repo
    step "Rebuilding the najm command" build_cli
    step "Rebuilding the shell" build_shell
    step "Putting najm in ~/.local/bin" link_cli
    if in_hyprland && (( ! NO_START )); then
        step "Reloading Hyprland" hyprctl reload
        step "Restarting the shell" start_shell
    fi
    changelog
    doctor_summary
    echo
    good "${B}najm is up to date.${R}"
    echo
}

finish() {
    echo
    rule
    if (( DRY_RUN )); then printf '\n  That is what would happen. Nothing was changed.\n\n'; return 0; fi
    printf '\n  %s%s✓ najm is in.%s  %sEnjoy the rice 🍚%s\n\n' "$OK" "$B" "$R" "$DIM" "$R"
    printf '  %sTry%s\n' "$B" "$R"
    local k
    for k in "Super + Space|launcher (> commands, : emoji, / files, maths)" "Super + W|wallpapers (the colours follow)" \
             "Super + V|clipboard" "Super + .|emoji & GIFs" "Super + N|notifications" "Super + I|settings (Plugins tab for extras)" \
             "Super + /|every shortcut"; do
        [[ $k == "Super + .|"* ]] && ! want p:emoji && continue
        printf '    %s%-16s%s %s\n' "$C1" "${k%%|*}" "$R" "${k#*|}"
    done
    echo
    if ! echo ":$PATH:" | grep -q ":$HOME/.local/bin:"; then
        warn "${B}~/.local/bin${R} isn't on your PATH: add it to use the ${B}najm${R} command"
    fi
    if want p:tablet && ! have sunshine; then warn "Tablet plugin is on but Sunshine isn't installed yet"; fi
    if want p:rgb && ! have openrgb; then warn "RGB plugin is on but OpenRGB isn't installed yet"; fi
    say "${DIM}update later: ./install.sh --update · check: najm doctor · log: $LOG${R}"
    on_nixos && say "${DIM}the NixOS side lives in $NIXOS_URL${R}"
    echo
}

uninstall_all() {
    banner
    section "Removing najm"
    [[ -x "$INSTALL_DIR/cli/target/release/najm" ]] || fail "no najm in $INSTALL_DIR (use --dir if it's elsewhere)"
    ask "Stop the shell and put your old Hyprland config back?" || { say "nothing changed"; exit 0; }
    step "Stopping the shell" sh -c "'$INSTALL_DIR/cli/target/release/najm' shell kill || true"
    if have systemctl && systemctl --user is-active --quiet sunshine 2>/dev/null; then
        step "Stopping the tablet screen" sh -c "systemctl --user stop sunshine; hyprctl output remove NAJM-TABLET >/dev/null 2>&1 || true"
    fi
    if ask "Take najm's colours out of your apps too (kitty, GTK, Zen…)?"; then
        step "Restoring your apps' own colours" remove_themes
    fi
    step "Restoring your Hyprland config" najm hypr uninstall
    step "Removing the najm command and the emoji font rule" \
        rm -f "$HOME/.local/bin/najm" "$HOME/.config/fontconfig/conf.d/60-najm-emoji.conf"
    if ask "Delete your najm settings (~/.config/najm)?" n; then step "Deleting ~/.config/najm" rm -rf "$HOME/.config/najm"; fi
    if ask "Delete the code in $INSTALL_DIR?" n; then step "Deleting $INSTALL_DIR" rm -rf "$INSTALL_DIR"; fi
    echo
    good "done. Log out and back in to finish."
    echo
}

remove_themes() {
    local app
    for app in $(najm theme status 2>/dev/null | grep -o '"applied":true,"installed":[a-z]*,"key":"[a-z]*"' | sed 's/.*"key":"\([a-z]*\)"/\1/'); do
        najm theme remove "$app" || true
    done
}

case "$MODE" in
    install) install_all ;;
    update) update_all ;;
    uninstall) uninstall_all ;;
    doctor)
        [[ -x "$INSTALL_DIR/cli/target/release/najm" ]] || fail "no najm in $INSTALL_DIR: install it first"
        NAJM_SHELL="$INSTALL_DIR" najm doctor
        ;;
esac
