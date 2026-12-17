#!/bin/bash
set -e

if [ "$EUID" -eq 0 ]; then
    echo "Error: Please run this installer as a regular user, not root."
    exit 1
fi

cd "$(dirname "$0")"

cargo build --release

ICON_SIZES="16x16 24x24 32x32 48x48 64x64 128x128 256x256"

mkdir -p ~/.local/bin
mkdir -p ~/.local/share/applications

install -m 755 target/release/wakker ~/.local/bin/wakker

sed "s|\$USER|$USER|g" assets/wakker.desktop > ~/.local/share/applications/wakker.desktop
chmod 644 ~/.local/share/applications/wakker.desktop

for size in $ICON_SIZES; do
    mkdir -p ~/.local/share/icons/hicolor/"$size"/apps
    install -m 644 assets/icons/"$size"/wakker.png \
        ~/.local/share/icons/hicolor/"$size"/apps/wakker.png
done

# Refresh the caches so the icon and launcher show up without a re-login.
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t ~/.local/share/icons/hicolor >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database ~/.local/share/applications >/dev/null 2>&1 || true
fi

echo "Successfully installed 'wakker' locally"
