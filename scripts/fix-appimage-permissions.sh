#!/usr/bin/env bash
# Makes every file in an AppImage readable by all users, and its launchers
# executable by all users, then repacks it with its original runtime.
#
# Why: Tauri's AppImage bundler packs AppRun.wrapped (the launcher that the
# GTK plugin's AppRun starts) with mode 0770, owned by root. Anyone who is not
# root then gets "AppRun.wrapped: Permission denied" and the app never starts.
# The AppImage catalog (appimage.github.io) tests as a regular user, so it
# rejects such an AppImage.
#
# Usage: fix-appimage-permissions.sh path/to/App.AppImage
# Needs: squashfs-tools (unsquashfs, mksquashfs). Does not run the AppImage.
set -euo pipefail

img="$1"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

u() { od -An -t "u$1" -j "$2" -N "$1" "$img" | tr -d ' \n'; }

# The squashfs image starts right after the runtime's ELF section headers.
offset=$(( $(u 8 40) + $(u 2 58) * $(u 2 60) ))
if [ "$(dd if="$img" bs=1 skip="$offset" count=4 2>/dev/null)" != "hsqs" ]; then
  echo "No squashfs image found at offset $offset in $img" >&2
  exit 1
fi

# Keep the original compression and block size.
case "$(u 2 $((offset + 20)))" in
  1) comp=gzip ;;
  4) comp=xz ;;
  5) comp=lz4 ;;
  6) comp=zstd ;;
  *) echo "Unsupported squashfs compression in $img" >&2; exit 1 ;;
esac
block="$(u 4 $((offset + 12)))"

tail -c +"$((offset + 1))" "$img" > "$work/in.squashfs"
unsquashfs -n -no-xattrs -d "$work/root" "$work/in.squashfs" > /dev/null

chmod -R a+rX "$work/root"
for launcher in AppRun AppRun.wrapped; do
  if [ -f "$work/root/$launcher" ]; then chmod 755 "$work/root/$launcher"; fi
done

head -c "$offset" "$img" > "$work/out.AppImage"
mksquashfs "$work/root" "$work/out.squashfs" -comp "$comp" -b "$block" \
  -all-root -no-xattrs -noappend -no-progress > /dev/null
cat "$work/out.squashfs" >> "$work/out.AppImage"

# Check the repacked image the way a regular user would see it.
unsquashfs -n -no-xattrs -d "$work/check" "$work/out.squashfs" > /dev/null
bad="$(cd "$work/check" && find . ! -type l \( ! -perm -o=r \
  -o \( -type d ! -perm -o=x \) -o \( -type f -perm -u=x ! -perm -o=x \) \) -print)"
if [ -n "$bad" ]; then
  echo "These files are still not readable or executable for all users:" >&2
  echo "$bad" >&2
  exit 1
fi

chmod 755 "$work/out.AppImage"
mv "$work/out.AppImage" "$img"
echo "Fixed permissions in $img"
