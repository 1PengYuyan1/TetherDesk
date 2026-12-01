#!/usr/bin/env bash
# TetherDesk Official Installer (macOS / Linux)
# Downloads directly from official GitHub Releases, verifies SHA256, installs to ~/.local/bin/tether (no sudo).
set -euo pipefail

REPO="${TETHERDESK_REPO:-1PengYuyan1/TetherDesk}"
INSTALL_DIR="${TETHERDESK_INSTALL_DIR:-$HOME/.local/bin}"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
    Darwin) TARGET_OS="macos" ;;
    Linux)  TARGET_OS="linux" ;;
    *) echo "Unsupported OS: $OS"; exit 1 ;;
esac

case "$ARCH" in
    arm64|aarch64) TARGET_ARCH="aarch64" ;;
    x86_64|amd64)  TARGET_ARCH="x86_64" ;;
    *) echo "Unsupported architecture: $ARCH"; exit 1 ;;
esac

ASSET="tether-${TARGET_OS}-${TARGET_ARCH}.tar.gz"
BASE_URL="https://github.com/${REPO}/releases/latest/download"

TMP_DIR="$(mktemp -d -t tether-install.XXXXXX)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "==> Downloading ${ASSET} from official GitHub Releases..."
curl -fSL "${BASE_URL}/${ASSET}" -o "${TMP_DIR}/${ASSET}"
curl -fSL "${BASE_URL}/${ASSET}.sha256" -o "${TMP_DIR}/${ASSET}.sha256"

echo "==> Verifying SHA256 checksum..."
if command -v sha256sum >/dev/null 2>&1; then
    (cd "$TMP_DIR" && sha256sum -c "${ASSET}.sha256")
else
    EXPECTED="$(awk '{print $1}' "${TMP_DIR}/${ASSET}.sha256")"
    ACTUAL="$(shasum -a 256 "${TMP_DIR}/${ASSET}" | awk '{print $1}')"
    if [ "$EXPECTED" != "$ACTUAL" ]; then
        echo "ERROR: SHA256 mismatch! expected=${EXPECTED} actual=${ACTUAL}"
        exit 1
    fi
fi

mkdir -p "$INSTALL_DIR"
tar -xzf "${TMP_DIR}/${ASSET}" -C "$INSTALL_DIR"
chmod +x "${INSTALL_DIR}/tether"

echo "✓ Installed tether to ${INSTALL_DIR}/tether"
if ! command -v tether >/dev/null 2>&1; then
    echo "Tip: Add ${INSTALL_DIR} to your PATH:"
    echo "  export PATH=\"${INSTALL_DIR}:\$PATH\""
fi
