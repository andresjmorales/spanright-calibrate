#!/usr/bin/env bash
# Writes update information into an AppImage, so AppImageUpdate, Gear Lever,
# AppImageLauncher and similar tools can find and download new versions.
#
# The AppImage runtime reserves an ELF section for it (.upd_info), which Tauri
# leaves empty. Run this after fix-appimage-permissions.sh and before creating
# the .zsync file: that file describes the finished AppImage byte for byte.
#
# Usage: set-appimage-update-info.sh path/to/App.AppImage "gh-releases-zsync|user|repo|latest|App_*.AppImage.zsync"
# Format: https://github.com/AppImage/AppImageSpec/blob/master/draft.md#update-information
# Needs: binutils (readelf). Does not run the AppImage.
set -euo pipefail

img="$1"
info="$2"

read -r offset size < <(readelf -SW "$img" | sed -n 's/.*\] \.upd_info  *[A-Z]*  *[0-9a-f]*  *\([0-9a-f]*\)  *\([0-9a-f]*\) .*/\1 \2/p') || true
if [ -z "${offset:-}" ] || [ -z "${size:-}" ]; then
  echo "No .upd_info section found in $img" >&2
  exit 1
fi
offset=$((16#$offset))
size=$((16#$size))
if [ "${#info}" -ge "$size" ]; then
  echo "Update information is longer than the $size bytes reserved for it" >&2
  exit 1
fi

# Clear the whole section first, so nothing of an older value is left behind.
dd if=/dev/zero of="$img" bs=1 seek="$offset" count="$size" conv=notrunc status=none
printf '%s' "$info" | dd of="$img" bs=1 seek="$offset" conv=notrunc status=none

written="$(tail -c +"$((offset + 1))" "$img" | head -c "$size" | tr -d '\0' || true)"
if [ "$written" != "$info" ]; then
  echo "Could not write the update information to $img" >&2
  exit 1
fi
echo "Set update information of $img to $info"
