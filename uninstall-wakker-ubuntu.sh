#!/bin/bash
set -e

if [ "$EUID" -eq 0 ]; then
    echo "Error: Please run this installer as a regular user, not root."
    exit 1
fi

ICON_SIZES="16x16 24x24 32x32 48x48 64x64 128x128 256x256"

remove_file() {
    if [ -f "$1" ]; then
        rm "$1"
        echo "Removed: $1"
    else
        echo "Not found: $1"
    fi
}

remove_file ~/.local/bin/wakker
remove_file ~/.local/share/applications/wakker.desktop

for size in $ICON_SIZES; do
    remove_file ~/.local/share/icons/hicolor/"$size"/apps/wakker.png
done

# Legacy location from earlier installs.
remove_file ~/.local/share/icons/hicolor/128x128/apps/wakker.ico

if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t ~/.local/share/icons/hicolor >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database ~/.local/share/applications >/dev/null 2>&1 || true
fi

echo "Uninstalled 'wakker' locally."
