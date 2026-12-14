#!/usr/bin/env bash
set -euo pipefail

GITHUB_REPO="fernandoschuab/OpenDeck"
FLATHUB_APP_ID="me.amankhanna.opendeck"
UDEV_RULES_URL="https://raw.githubusercontent.com/fernandoschuab/OpenDeck/refs/heads/release/src-tauri/bundle/40-streamdeck.rules"

if [ -t 1 ]; then
    RED="\033[0;31m"
    GREEN="\033[0;32m"
    YELLOW="\033[0;33m"
    BLUE="\033[0;34m"
    BOLD="\033[1m"
    RESET="\033[0m"
else
    RED=""
    GREEN=""
    YELLOW=""
    BLUE=""
    BOLD=""
    RESET=""
fi

msg_info() { echo -e "${BLUE}[*]${RESET} $*"; }
msg_ok() { echo -e "${GREEN}[✓] $*${RESET}"; }
msg_warn() { echo -e "${YELLOW}[!] $*${RESET}"; }
msg_error() { echo -e "${RED}[✗] $*${RESET}" >&2; }

has_cmd() { command -v "$1" >/dev/null 2>&1; }

confirm() {
    printf "%b$1 [y/N]: %b" "$YELLOW$BOLD" "$RESET"
    local ans
    if [ -r /dev/tty ]; then
        read -r ans </dev/tty
    else
        read -r ans
    fi
    case "$ans" in
    [yY] | [yY][eE][sS]) return 0 ;;
    *) return 1 ;;
    esac
}

tty_stdin() {
    if [ -r /dev/tty ]; then
        "$@" </dev/tty
    else
        "$@"
    fi
}

usage() {
    cat <<'EOF'
Usage: bash install_opendeck.sh [--local | --remote]

  --local   Build the current checkout and install for your user.
  --remote  Install a published package from your distribution, GitHub or Flathub.

By default, running this script from its checkout installs locally.
Running it from standard input installs a published package.
EOF
}

install_local() {
    local checkout="$1"
    local prefix="$HOME/.local"
    local applications="${XDG_DATA_HOME:-$prefix/share}/applications"
    local build_dir="$checkout/src-tauri/target"
    local binary="$prefix/bin/opendeck"
    local resources="$prefix/lib/opendeck"
    local icon="$resources/opendeck.png"
    local launcher="$applications/opendeck.desktop"
    local temp_binary temp_launcher exec_path icon_path

    if [ "$(uname -s)" != "Linux" ]; then
        msg_error "Local installation is supported on Linux"
        return 1
    fi
    if ! has_cmd deno || ! has_cmd cargo; then
        msg_error "Local installation requires Deno and Cargo"
        return 1
    fi

    msg_info "Building OpenDeck from $checkout"
    (
        cd "$checkout"
        if [ ! -x node_modules/.bin/tauri ] || [ ! -x node_modules/.bin/vite ]; then
            deno install --frozen
        fi
        deno task tauri build --no-bundle
    )
    if [ ! -x "$build_dir/release/opendeck" ] || [ ! -d "$build_dir/plugins" ]; then
        msg_error "Build output not found in $build_dir"
        return 1
    fi

    install -d "$prefix/bin" "$resources/plugins" "$applications"
    cp -a "$build_dir/plugins/." "$resources/plugins/"
    install -m 644 "$checkout/src-tauri/icons/icon.png" "$icon"

    # Replace the executable atomically, including when the previous build is running.
    temp_binary="$(mktemp "$prefix/bin/.opendeck.XXXXXX")"
    if ! install -m 755 "$build_dir/release/opendeck" "$temp_binary" || ! mv -fT "$temp_binary" "$binary"; then
        rm -f "$temp_binary"
        return 1
    fi

    # Quote Exec so that a space in the home directory does not split the path.
    exec_path="$(printf '%s' "$binary" | sed 's/\\/\\\\/g; s/["`$]/\\&/g; s/%/%%/g; s/\\/\\\\/g')"
    icon_path="$(printf '%s' "$icon" | sed 's/\\/\\\\/g')"
    temp_launcher="$(mktemp "$applications/.opendeck.XXXXXX.desktop")"
    cat > "$temp_launcher" <<EOF
[Desktop Entry]
Type=Application
Name=OpenDeck
Comment=Use stream controllers
Exec="$exec_path"
Icon=$icon_path
Terminal=false
Categories=Utility;
EOF
    if ! chmod 644 "$temp_launcher" || ! mv -fT "$temp_launcher" "$launcher"; then
        rm -f "$temp_launcher"
        return 1
    fi
    msg_ok "Installed local build at $binary"
    msg_info "Launch OpenDeck from the applications menu or run $binary"
}

detect_family() {
    if has_cmd rpm-ostree || grep -qi "universal blue" /etc/os-release 2>/dev/null; then
        echo "ublue"
    elif has_cmd pacman; then
        echo "arch"
    elif has_cmd zypper || has_cmd dnf || has_cmd rpm; then
        echo "rpm"
    elif has_cmd apt-get || has_cmd dpkg; then
        echo "debian"
    else
        echo "unknown"
    fi
}

fetch_latest_asset() {
    local ext="$1"
    local api_url="https://api.github.com/repos/${GITHUB_REPO}/releases/latest"
    local arch arch_deb arch_rpm arch_pattern download_url

    arch="$(uname -m)"
    case "$arch" in
    x86_64)
        arch_deb="amd64"
        arch_rpm="x86_64"
        ;;
    aarch64)
        arch_deb="arm64"
        arch_rpm="aarch64"
        ;;
    *)
        msg_error "Unsupported architecture $arch"
        exit 1
        ;;
    esac

    if [ "$ext" = "deb" ]; then
        arch_pattern="${arch_deb}"
    else
        arch_pattern="${arch_rpm}"
    fi

    if has_cmd curl; then
        download_url=$(curl -s --retry 3 --retry-delay 3 "$api_url" |
            grep -Eo "https://[^ \"]+${arch_pattern}\.${ext}([^\"]*)" |
            head -n1 || true)
    elif has_cmd wget; then
        download_url=$(wget -qO- --tries=3 "$api_url" |
            grep -Eo "https://[^ \"]+${arch_pattern}\.${ext}([^\"]*)" |
            head -n1 || true)
    fi

    if [ -n "$download_url" ]; then
        echo "$download_url"
    else
        msg_error "Failed to find a .${ext} release asset for arch $arch"
        return 1
    fi
}

download_with_retry() {
    local url="$1"
    local dest="$2"

    if has_cmd curl; then
        curl -L --retry 3 --retry-delay 3 -o "$dest" "$url"
    else
        wget --tries=3 -O "$dest" "$url"
    fi
}

reload_udev_rules() {
    msg_info "Reloading udev rules"
    if ! sudo udevadm control --reload-rules || ! sudo udevadm trigger; then
        msg_error "Failed to reload udev rules; you may be able to restart your computer instead"
        return 0
    fi
    msg_ok "Reloaded udev rules"
}

install_flatpak() {
    msg_info "Installing ${FLATHUB_APP_ID} from Flathub"
    if confirm "Install OpenDeck system-wide? (No = user install)"; then
        if ! flatpak remote-list | grep -q flathub; then
            msg_error "Flathub remote not found; please add Flathub before running this script"
            exit 1
        fi
        tty_stdin flatpak install flathub "${FLATHUB_APP_ID}"
    else
        if ! flatpak remote-list --user | grep -q flathub; then
            msg_error "Flathub remote not found; please add Flathub before running this script or try installing system-wide"
            exit 1
        fi
        tty_stdin flatpak install --user flathub "${FLATHUB_APP_ID}"
    fi
    msg_ok "Installed ${FLATHUB_APP_ID} from Flathub"

    msg_info "Installing udev rules"
    tmp_rules="$(mktemp --suffix=.rules)"
    download_with_retry "$UDEV_RULES_URL" "$tmp_rules"
    sudo mv "$tmp_rules" /etc/udev/rules.d/40-streamdeck.rules
    sudo chmod 644 /etc/udev/rules.d/40-streamdeck.rules
    msg_ok "Installed udev rules"

    reload_udev_rules
}

install_deb() {
    local dl tmpf
    dl=$(fetch_latest_asset "deb")
    msg_info "Downloading ${dl##*/}"
    tmpf="$(mktemp --suffix=.deb)"
    download_with_retry "$dl" "$tmpf"
    msg_ok "Downloaded ${dl##*/}"

    msg_info "Installing .deb package"
    tty_stdin sudo apt-get install --fix-broken "$tmpf"
    rm -f "$tmpf"
    msg_ok "Installed .deb package"

    reload_udev_rules
}

install_rpm() {
    local dl tmpf
    dl=$(fetch_latest_asset "rpm")
    msg_info "Downloading ${dl##*/}"
    tmpf="$(mktemp --suffix=.rpm)"
    download_with_retry "$dl" "$tmpf"
    msg_ok "Downloaded ${dl##*/}"

    msg_info "Installing .rpm package"
    if has_cmd zypper; then
        tty_stdin sudo zypper install --allow-unsigned-rpm "$tmpf"
    elif has_cmd dnf; then
        tty_stdin sudo dnf install --nogpgcheck "$tmpf"
    else
        tty_stdin sudo rpm -i --nosignature "$tmpf"
    fi
    rm -f "$tmpf"
    msg_ok "Installed .rpm package"

    reload_udev_rules
}

install_arch() {
    msg_info "Installing from Arch repositories"
    tty_stdin sudo pacman -Sy opendeck
    msg_ok "Installed from Arch repositories"

    reload_udev_rules
}

install_wine_if_needed() {
    if has_cmd wine; then
        msg_info "Wine already installed"
        return
    fi

    if confirm "Wine is required for some plugins. If you're not sure if you need to install Wine, you can run this script again later. Install Wine now?"; then
        msg_info "Installing Wine"
        case "$PKG_FAMILY" in
        debian)
            tty_stdin sudo apt-get update
            tty_stdin sudo apt-get install wine
            ;;
        rpm | ublue)
            if has_cmd rpm-ostree; then
                tty_stdin sudo rpm-ostree install wine wine-mono
            elif has_cmd zypper; then
                tty_stdin sudo zypper install wine wine-mono
            elif has_cmd dnf; then
                tty_stdin sudo dnf install wine wine-mono
            else
                msg_error "No supported package manager found to install Wine; please install it manually"
            fi
            ;;
        arch)
            tty_stdin sudo pacman -Sy wine wine-mono
            ;;
        *)
            msg_error "No supported package manager found to install Wine; please install it manually"
            ;;
        esac
        msg_ok "Installed Wine"
    else
        msg_warn "Not installing Wine"
    fi
}

install_node_if_needed() {
    if has_cmd node; then
        msg_info "Node.js already installed"
        return
    fi

    if confirm "Node.js is required for some plugins. If you're not sure if you need to install Node.js, you can run this script again later. Install Node.js now?"; then
        msg_info "Installing Node.js"
        case "$PKG_FAMILY" in
        debian)
            tty_stdin sudo apt-get update
            tty_stdin sudo apt-get install nodejs npm
            ;;
        rpm | ublue)
            if has_cmd rpm-ostree; then
                tty_stdin sudo rpm-ostree install nodejs npm
            elif has_cmd zypper; then
                tty_stdin sudo zypper install nodejs npm
            elif has_cmd dnf; then
                tty_stdin sudo dnf install nodejs npm
            else
                msg_error "No supported package manager found to install Node.js; please install it manually"
            fi
            ;;
        arch)
            tty_stdin sudo pacman -Sy nodejs npm
            ;;
        *)
            msg_error "No supported package manager found to install Node.js; please install it manually"
            ;;
        esac
        msg_ok "Installed Node.js"
    else
        msg_warn "Not installing Node.js"
    fi
}

if [ "$#" -gt 1 ]; then
    usage >&2
    exit 2
fi

mode="${1:-auto}"
case "$mode" in
    -h | --help)
        usage
        exit 0
        ;;
    auto | --local | --remote) ;;
    *)
        msg_error "Unknown option: $mode"
        usage >&2
        exit 2
        ;;
esac

checkout=""
if [ "$mode" != "--remote" ]; then
    if [ -n "${BASH_SOURCE[0]:-}" ]; then
        checkout="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
    elif [ "$mode" = "--local" ]; then
        checkout="$PWD"
    fi
    if [ -n "$checkout" ] && [ -f "$checkout/src-tauri/tauri.conf.json" ] && [ -f "$checkout/package.json" ]; then
        install_local "$checkout"
        exit 0
    fi
    if [ "$mode" = "--local" ]; then
        msg_error "OpenDeck checkout not found. Run install_opendeck.sh from the checkout."
        exit 1
    fi
fi

trap 'echo -e "${YELLOW}Need help? Join the Discord: ${BLUE}https://discord.gg/26Nf8rHvaj${RESET}"' EXIT

if [ -n "${OPENDECK_PKG_FAMILY:-}" ]; then
    PKG_FAMILY="$OPENDECK_PKG_FAMILY"
    case "$PKG_FAMILY" in
    debian | rpm | arch | ublue)
        msg_info "Using package family '${PKG_FAMILY}' from the OPENDECK_PKG_FAMILY environment variable"
        ;;
    *)
        msg_error "Invalid OPENDECK_PKG_FAMILY value '${PKG_FAMILY}'"
        msg_error "Supported values: debian, rpm, arch, ublue"
        exit 1
        ;;
    esac
else
    PKG_FAMILY="$(detect_family)"
    msg_info "Detected '${PKG_FAMILY}' package family (set the OPENDECK_PKG_FAMILY environment variable to debian, rpm, arch, or ublue to override)"
fi

case "$PKG_FAMILY" in
debian)
    install_deb
    ;;
rpm)
    install_rpm
    ;;
arch)
    install_arch
    ;;
ublue)
    install_flatpak
    ;;
unknown)
    if has_cmd flatpak; then
        msg_warn "No native package method found"
        msg_info "You can continue by installing with Flatpak; if you experience issues, manually install OpenDeck natively"
        if confirm "Install with Flatpak?"; then
            install_flatpak
        else
            msg_error "Installation aborted"
            exit 1
        fi
    else
        msg_error "No usable installation method found; please install OpenDeck manually"
        exit 1
    fi
    ;;
esac

install_wine_if_needed
install_node_if_needed

msg_ok "Installation complete!"
echo -e "${YELLOW}If you enjoy OpenDeck, please consider starring the project on GitHub: ${BLUE}https://github.com/${GITHUB_REPO}${RESET}"

if confirm "Launch OpenDeck now?"; then
    if [[ "$PKG_FAMILY" == "ublue" ]] || { [[ "$PKG_FAMILY" == "unknown" ]] && has_cmd flatpak; }; then
        flatpak run "${FLATHUB_APP_ID}" &
        msg_ok "Launched OpenDeck using Flatpak"
    else
        if [ -x /bin/opendeck ]; then
            /bin/opendeck &
            msg_ok "Launched OpenDeck from /bin"
        elif has_cmd opendeck; then
            opendeck &
            msg_ok "Launched OpenDeck from PATH"
        else
            msg_warn "OpenDeck executable not found"
        fi
    fi
fi
