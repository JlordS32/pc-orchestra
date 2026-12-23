#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
data=${XDG_DATA_HOME:-$HOME/.local/share}
programs=$HOME/.local/bin
menu=$data/applications/pc-orchestra.desktop
icon=$data/icons/hicolor/512x512/apps/pc-orchestra.png

if [ "${1:-}" = remove ]; then
  rm -f "$programs/pc-orchestra" "$menu" "$icon"
  echo "PC Orchestra is removed."
  exit
fi

mkdir -p "$programs" "$(dirname "$menu")" "$(dirname "$icon")"
rm -f "$programs/pc-orchestra"
cp "$here/pc-orchestra" "$programs/pc-orchestra"
cp "$here/icon.png" "$icon"
sed "s|^Exec=.*|Exec=\"$programs/pc-orchestra\"|" "$here/pc-orchestra.desktop" > "$menu"
echo "PC Orchestra is in your menu. To remove it, run ./install.sh remove"
