#!/usr/bin/env sh
set -eu

REPO="Meexss/maxel"
INSTALL_DIR="${MAXEL_INSTALL_DIR:-$HOME/.local/bin}"
mkdir -p "$INSTALL_DIR"

OS="$(uname -s)"
ARCH="$(uname -m)"
case "$OS-$ARCH" in
  Linux-x86_64)  ASSET="maxel-linux-x86_64" ;;
  Darwin-arm64)  ASSET="maxel-macos-arm64" ;;
  Darwin-x86_64) ASSET="maxel-macos-x86_64" ;;
  *)
    echo "No prebuilt binary for $OS-$ARCH. Install via Cargo:"
    echo "  cargo install --git https://github.com/$REPO"
    exit 1
    ;;
esac

URL="https://github.com/$REPO/releases/latest/download/$ASSET"
echo "Downloading Maxel ($ASSET)..."
curl -fsSL "$URL" -o "$INSTALL_DIR/maxel"
chmod +x "$INSTALL_DIR/maxel"

echo "Installed to $INSTALL_DIR/maxel"
echo "Make sure $INSTALL_DIR is on your PATH, then run:"
echo "  maxel init my-site && maxel dev my-site/app.maxel"
