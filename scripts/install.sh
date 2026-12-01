#!/usr/bin/env bash
# TetherDesk Official One-Click Deployment Script (macOS / Ubuntu & Debian Linux)
# Installs:
#   1. TetherDesk CLI (`tether`) from official GitHub Releases with SHA256 verification
#   2. TetherDesk Desktop App (macOS .app / Ubuntu .deb) [skip with --cli-only or --no-desktop]
#   3. RustDesk (if not already installed, never overwrites existing config/passwords) [skip with --cli-only or --no-rustdesk]
#   4. EasyTier isolated runtime (`~/.tetherdesk/bin/easytier-{core,cli}`, never touches /etc/easytier) [skip with --no-easytier]
set -euo pipefail

REPO="${TETHERDESK_REPO:-1PengYuyan1/TetherDesk}"
INSTALL_DIR="${TETHERDESK_INSTALL_DIR:-$HOME/.local/bin}"
EASYTIER_BIN_DIR="${HOME}/.tetherdesk/bin"

INSTALL_DESKTOP="${TETHERDESK_INSTALL_DESKTOP:-1}"
INSTALL_RUSTDESK="${TETHERDESK_INSTALL_RUSTDESK:-1}"
INSTALL_EASYTIER="${TETHERDESK_INSTALL_EASYTIER:-1}"

if [ "${TETHERDESK_CLI_ONLY:-0}" = "1" ]; then
    INSTALL_DESKTOP=0
    INSTALL_RUSTDESK=0
fi
[ "${TETHERDESK_NO_DESKTOP:-0}" = "1" ] && INSTALL_DESKTOP=0
[ "${TETHERDESK_NO_RUSTDESK:-0}" = "1" ] && INSTALL_RUSTDESK=0
[ "${TETHERDESK_NO_EASYTIER:-0}" = "1" ] && INSTALL_EASYTIER=0

for arg in "$@"; do
    case "$arg" in
        --cli-only)
            INSTALL_DESKTOP=0
            INSTALL_RUSTDESK=0
            ;;
        --no-desktop)
            INSTALL_DESKTOP=0
            ;;
        --no-rustdesk)
            INSTALL_RUSTDESK=0
            ;;
        --no-easytier)
            INSTALL_EASYTIER=0
            ;;
        -h|--help)
            cat <<'EOF'
TetherDesk Official One-Click Deployment Script (macOS / Ubuntu & Debian)

Usage:
  curl -fsSL https://raw.githubusercontent.com/1PengYuyan1/TetherDesk/main/scripts/install.sh | bash
  curl -fsSL https://raw.githubusercontent.com/1PengYuyan1/TetherDesk/main/scripts/install.sh | bash -s -- [OPTIONS]

Options:
  --cli-only     Install TetherDesk CLI + EasyTier runtime only (skip Desktop App and RustDesk, no sudo)
  --no-desktop   Skip installing TetherDesk Desktop App
  --no-rustdesk  Skip installing RustDesk
  --no-easytier  Skip pre-downloading EasyTier runtime into ~/.tetherdesk/bin
  -h, --help     Show this help message
EOF
            exit 0
            ;;
        *)
            echo "Unknown option: $arg (use --help for usage)"
            exit 1
            ;;
    esac
done

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
    Darwin) TARGET_OS="macos" ;;
    Linux)  TARGET_OS="linux" ;;
    *) echo "ERROR: Unsupported OS: $OS"; exit 1 ;;
esac

case "$ARCH" in
    arm64|aarch64)
        TARGET_ARCH="aarch64"
        MAC_APP_ARCH="aarch64"
        ;;
    x86_64|amd64)
        TARGET_ARCH="x86_64"
        MAC_APP_ARCH="x64"
        ;;
    *)
        echo "ERROR: Unsupported architecture: $ARCH"
        exit 1
        ;;
esac

BASE_URL="https://github.com/${REPO}/releases/latest/download"
TMP_DIR="$(mktemp -d -t tether-install.XXXXXX)"
cleanup() {
    if [ -n "${MOUNT_POINT:-}" ] && [ -d "${MOUNT_POINT:-}" ]; then
        hdiutil detach "$MOUNT_POINT" -quiet 2>/dev/null || true
    fi
    rm -rf "$TMP_DIR"
}
trap cleanup EXIT

APT_UPDATED=0
apt_install_deb() {
    local deb_path="$1"
    if [ "$APT_UPDATED" -eq 0 ]; then
        sudo apt-get update -qq
        APT_UPDATED=1
    fi
    sudo apt-get install -y "$deb_path"
}

ensure_path_profile() {
    if [ "${TETHERDESK_NO_MODIFY_PATH:-0}" = "1" ]; then
        return 0
    fi
    if [[ ":$PATH:" == *":${INSTALL_DIR}:"* ]]; then
        return 0
    fi
    local line="export PATH=\"${INSTALL_DIR}:\$PATH\""
    local profile=""
    if [ "$TARGET_OS" = "macos" ] || [ "${SHELL##*/}" = "zsh" ]; then
        profile="${HOME}/.zshrc"
    else
        profile="${HOME}/.bashrc"
    fi
    if [ -n "$profile" ]; then
        touch "$profile"
        if ! grep -Fq "${INSTALL_DIR}" "$profile" 2>/dev/null; then
            printf '\n# Added by TetherDesk installer\n%s\n' "$line" >> "$profile"
            echo "  Added ${INSTALL_DIR} to ${profile}"
        fi
    fi
    export PATH="${INSTALL_DIR}:${PATH}"
}

extract_zip() {
    local zip_path="$1"
    local dest_dir="$2"
    mkdir -p "$dest_dir"
    if command -v unzip >/dev/null 2>&1; then
        unzip -oq "$zip_path" -d "$dest_dir"
    elif command -v python3 >/dev/null 2>&1; then
        python3 -m zipfile -e "$zip_path" "$dest_dir"
    else
        echo "ERROR: Neither 'unzip' nor 'python3' found to extract ${zip_path}"
        return 1
    fi
}

echo "============================================================"
echo "  TetherDesk One-Click Deploy (${TARGET_OS}/${TARGET_ARCH})"
echo "============================================================"

# ------------------------------------------------------------
# 1. TetherDesk CLI (`tether`) with SHA256 verification
# ------------------------------------------------------------
CLI_ASSET="tether-${TARGET_OS}-${TARGET_ARCH}.tar.gz"
echo ""
echo "[1/4] Installing TetherDesk CLI (${CLI_ASSET})..."
curl -fSL "${BASE_URL}/${CLI_ASSET}" -o "${TMP_DIR}/${CLI_ASSET}"
curl -fSL "${BASE_URL}/${CLI_ASSET}.sha256" -o "${TMP_DIR}/${CLI_ASSET}.sha256"

EXPECTED="$(awk '{print $1}' "${TMP_DIR}/${CLI_ASSET}.sha256" | tr '[:upper:]' '[:lower:]')"
if command -v sha256sum >/dev/null 2>&1; then
    ACTUAL="$(sha256sum "${TMP_DIR}/${CLI_ASSET}" | awk '{print $1}' | tr '[:upper:]' '[:lower:]')"
else
    ACTUAL="$(shasum -a 256 "${TMP_DIR}/${CLI_ASSET}" | awk '{print $1}' | tr '[:upper:]' '[:lower:]')"
fi
if [ -z "$EXPECTED" ] || [ "$EXPECTED" != "$ACTUAL" ]; then
    echo "ERROR: SHA256 mismatch! expected=${EXPECTED} actual=${ACTUAL}"
    exit 1
fi
echo "  SHA256 verified (${ACTUAL})"

mkdir -p "$INSTALL_DIR"
tar -xzf "${TMP_DIR}/${CLI_ASSET}" -C "$INSTALL_DIR"
chmod +x "${INSTALL_DIR}/tether"
ensure_path_profile
echo "  ✓ Installed tether CLI -> ${INSTALL_DIR}/tether"

# ------------------------------------------------------------
# 2. TetherDesk Desktop App (macOS .app / Ubuntu .deb)
# ------------------------------------------------------------
if [ "$INSTALL_DESKTOP" = "1" ]; then
    echo ""
    echo "[2/4] Installing TetherDesk Desktop App..."
    if [ "$TARGET_OS" = "macos" ]; then
        APP_ASSET="TetherDesk_${MAC_APP_ARCH}.app.tar.gz"
        curl -fSL "${BASE_URL}/${APP_ASSET}" -o "${TMP_DIR}/${APP_ASSET}"
        mkdir -p "${TMP_DIR}/app"
        tar -xzf "${TMP_DIR}/${APP_ASSET}" -C "${TMP_DIR}/app"

        APP_DEST="/Applications"
        if [ ! -w "$APP_DEST" ]; then
            APP_DEST="${HOME}/Applications"
            mkdir -p "$APP_DEST"
        fi
        rm -rf "${APP_DEST}/TetherDesk.app"
        mv "${TMP_DIR}/app/TetherDesk.app" "${APP_DEST}/TetherDesk.app"
        xattr -dr com.apple.quarantine "${APP_DEST}/TetherDesk.app" 2>/dev/null || true
        echo "  ✓ Installed TetherDesk Desktop -> ${APP_DEST}/TetherDesk.app"
    elif [ "$TARGET_OS" = "linux" ]; then
        if [ "$TARGET_ARCH" = "x86_64" ] && command -v apt-get >/dev/null 2>&1; then
            DEB_URL="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" \
                | grep -oE 'https://[^"]+/TetherDesk_[^"]+_amd64\.deb' | head -n 1 || true)"
            if [ -n "$DEB_URL" ]; then
                curl -fSL "$DEB_URL" -o "${TMP_DIR}/tetherdesk.deb"
                apt_install_deb "${TMP_DIR}/tetherdesk.deb"
                echo "  ✓ Installed TetherDesk Desktop (.deb)"
            else
                echo "  ! Could not locate amd64 .deb asset in latest release; skipping Desktop App."
            fi
        else
            echo "  ! Prebuilt Linux Desktop .deb is currently x86_64/Debian-based only; skipping Desktop App (CLI installed)."
        fi
    fi
else
    echo ""
    echo "[2/4] Skipping TetherDesk Desktop App (--cli-only / --no-desktop)"
fi

# ------------------------------------------------------------
# 3. RustDesk (only if missing; never modifies existing config/passwords)
# ------------------------------------------------------------
if [ "$INSTALL_RUSTDESK" = "1" ]; then
    echo ""
    echo "[3/4] Checking RustDesk..."
    if [ "$TARGET_OS" = "macos" ]; then
        if [ -d "/Applications/RustDesk.app" ] || [ -d "${HOME}/Applications/RustDesk.app" ]; then
            echo "  ✓ RustDesk already installed (kept untouched)."
        elif command -v brew >/dev/null 2>&1; then
            echo "  Installing RustDesk via Homebrew Cask..."
            brew install --cask rustdesk
            echo "  ✓ Installed RustDesk via Homebrew"
        else
            echo "  Downloading official RustDesk DMG from GitHub Releases..."
            RD_URL="$(curl -fsSL "https://api.github.com/repos/rustdesk/rustdesk/releases/latest" \
                | grep -oE "https://[^\"]+/rustdesk-[0-9.]+-${TARGET_ARCH}\.dmg" | head -n 1 || true)"
            if [ -n "$RD_URL" ]; then
                curl -fSL "$RD_URL" -o "${TMP_DIR}/rustdesk.dmg"
                MOUNT_POINT="${TMP_DIR}/rd-mount"
                mkdir -p "$MOUNT_POINT"
                hdiutil attach "${TMP_DIR}/rustdesk.dmg" -mountpoint "$MOUNT_POINT" -nobrowse -quiet
                APP_DEST="/Applications"
                if [ ! -w "$APP_DEST" ]; then
                    APP_DEST="${HOME}/Applications"
                    mkdir -p "$APP_DEST"
                fi
                cp -R "${MOUNT_POINT}/RustDesk.app" "${APP_DEST}/RustDesk.app"
                hdiutil detach "$MOUNT_POINT" -quiet || true
                MOUNT_POINT=""
                echo "  ✓ Installed RustDesk -> ${APP_DEST}/RustDesk.app"
            else
                echo "  ! Could not resolve RustDesk DMG URL. Download manually: https://rustdesk.com/"
            fi
        fi
    elif [ "$TARGET_OS" = "linux" ]; then
        if command -v rustdesk >/dev/null 2>&1; then
            echo "  ✓ RustDesk already installed ($(command -v rustdesk), kept untouched)."
        elif command -v apt-get >/dev/null 2>&1; then
            echo "  Downloading official RustDesk .deb from GitHub Releases..."
            RD_URL="$(curl -fsSL "https://api.github.com/repos/rustdesk/rustdesk/releases/latest" \
                | grep -oE "https://[^\"]+/rustdesk-[0-9.]+-${TARGET_ARCH}\.deb" | head -n 1 || true)"
            if [ -n "$RD_URL" ]; then
                curl -fSL "$RD_URL" -o "${TMP_DIR}/rustdesk.deb"
                apt_install_deb "${TMP_DIR}/rustdesk.deb"
                echo "  ✓ Installed RustDesk (.deb)"
            else
                echo "  ! Could not resolve RustDesk .deb URL. Download manually: https://rustdesk.com/"
            fi
        else
            echo "  ! Non-apt Linux detected. Please install RustDesk from https://github.com/rustdesk/rustdesk/releases/latest"
        fi
    fi
else
    echo ""
    echo "[3/4] Skipping RustDesk (--cli-only / --no-rustdesk)"
fi

# ------------------------------------------------------------
# 4. EasyTier isolated runtime (~/.tetherdesk/bin, never touches /etc/easytier)
# ------------------------------------------------------------
if [ "$INSTALL_EASYTIER" = "1" ]; then
    echo ""
    echo "[4/4] Checking EasyTier runtime..."
    if [ -x "${EASYTIER_BIN_DIR}/easytier-core" ] && [ -x "${EASYTIER_BIN_DIR}/easytier-cli" ]; then
        echo "  ✓ Isolated EasyTier runtime already present in ${EASYTIER_BIN_DIR}"
    elif command -v easytier-core >/dev/null 2>&1 && command -v easytier-cli >/dev/null 2>&1; then
        echo "  ✓ System EasyTier binaries already available ($(command -v easytier-core)); TetherDesk will run in isolated mode."
    else
        echo "  Downloading official EasyTier runtime into ${EASYTIER_BIN_DIR}..."
        ET_URL="$(curl -fsSL "https://api.github.com/repos/EasyTier/EasyTier/releases/latest" \
            | grep -oE "https://[^\"]+/easytier-${TARGET_OS}-${TARGET_ARCH}-[^\"]+\.zip" | head -n 1 || true)"
        if [ -n "$ET_URL" ]; then
            curl -fSL "$ET_URL" -o "${TMP_DIR}/easytier.zip"
            extract_zip "${TMP_DIR}/easytier.zip" "${TMP_DIR}/easytier"
            mkdir -p "$EASYTIER_BIN_DIR"
            ET_CORE="$(find "${TMP_DIR}/easytier" -type f -name 'easytier-core' | head -n 1 || true)"
            ET_CLI="$(find "${TMP_DIR}/easytier" -type f -name 'easytier-cli' | head -n 1 || true)"
            if [ -n "$ET_CORE" ] && [ -n "$ET_CLI" ]; then
                cp "$ET_CORE" "${EASYTIER_BIN_DIR}/easytier-core"
                cp "$ET_CLI" "${EASYTIER_BIN_DIR}/easytier-cli"
                chmod +x "${EASYTIER_BIN_DIR}/easytier-core" "${EASYTIER_BIN_DIR}/easytier-cli"
                echo "  ✓ Installed EasyTier runtime -> ${EASYTIER_BIN_DIR}"
            else
                echo "  ! EasyTier archive layout unexpected; TetherDesk will auto-download on first run."
            fi
        else
            echo "  ! Could not resolve EasyTier release URL; TetherDesk will auto-download on first run."
        fi
    fi
else
    echo ""
    echo "[4/4] Skipping EasyTier pre-download (--no-easytier)"
fi

echo ""
echo "============================================================"
echo "  ✓ TetherDesk deployment complete!"
echo "============================================================"
"${INSTALL_DIR}/tether" --version || true
echo ""
echo "Next steps:"
echo "  1. Open a new terminal (or run: export PATH=\"${INSTALL_DIR}:\$PATH\")"
echo "  2. Launch Desktop App or run: tether init --no-service --no-tun"
echo "  3. On another machine, run:   tether join '<invite-token>' --no-service --no-tun"
echo "  4. Check environment health:  tether doctor"
