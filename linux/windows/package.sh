#!/usr/bin/env bash
# Packs the Windows app as a zip. Run in an MSYS2 MINGW64 shell from the repo root, after
# `cargo build --release --locked` in linux/ (the GTK 4 packages are in the workflow).
#   linux/windows/package.sh 0.2.7 dist
# Writes dist/OpenBoard-0.2.7-windows-x86_64.zip: the exe, the DLLs it loads, GTK's data, and
# install.ps1, which copies it to %LOCALAPPDATA%\Programs\OpenBoard.
set -euo pipefail
version=$1
out=$2
here=$(cd "$(dirname "$0")" && pwd)
linux=$(dirname "$here")
root=$(dirname "$linux")
stage="$out/OpenBoard"
prefix=/mingw64

rm -rf "$stage"
mkdir -p "$stage"
cp "$linux/target/release/openboard.exe" "$stage/"
cp "$here/install.ps1" "$root/LICENSE" "$linux/fonts/Inter-LICENSE.txt" "$stage/"
cp "$root/site/shared/icons/columns-dark.png" "$stage/openboard.png"

# Every DLL the exe needs, and the DLLs those need, beside the exe (the exe's folder is searched first).
todo=("$stage/openboard.exe")
while ((${#todo[@]})); do
  file=${todo[0]}
  todo=("${todo[@]:1}")
  while read -r dll; do
    [[ -n "$dll" && ! -e "$stage/$(basename "$dll")" ]] || continue
    cp "$dll" "$stage/"
    todo+=("$stage/$(basename "$dll")")
  done < <(ldd "$file" 2>/dev/null | awk -v p="$prefix/" 'index($3, p) == 1 { print $3 }')
done

# GTK's data: pixbuf loaders (PNG icons), fontconfig's config, GSettings schemas, the Adwaita icons.
mkdir -p "$stage/lib/gdk-pixbuf-2.0/2.10.0" "$stage/etc" "$stage/share/glib-2.0" "$stage/share/icons"
cp -r "$prefix/lib/gdk-pixbuf-2.0/2.10.0/loaders" "$stage/lib/gdk-pixbuf-2.0/2.10.0/"
cp -r "$prefix/etc/fonts" "$stage/etc/"
cp -r "$prefix/share/glib-2.0/schemas" "$stage/share/glib-2.0/"
cp -r "$prefix/share/icons/Adwaita" "$stage/share/icons/"

# The loader cache names the loaders by absolute path. Write it with a placeholder that install.ps1
# replaces with the install folder.
stage_win=$(cygpath -m "$(cd "$stage" && pwd)")
"$prefix/bin/gdk-pixbuf-query-loaders.exe" "$stage"/lib/gdk-pixbuf-2.0/2.10.0/loaders/*.dll \
  | sed "s#$stage_win#@APPDIR@#g" > "$stage/lib/gdk-pixbuf-2.0/2.10.0/loaders.cache"
grep -q '@APPDIR@' "$stage/lib/gdk-pixbuf-2.0/2.10.0/loaders.cache" || { echo "loaders.cache has no loaders"; exit 1; }

(cd "$out" && rm -f "OpenBoard-$version-windows-x86_64.zip" && zip -qr "OpenBoard-$version-windows-x86_64.zip" OpenBoard)
echo "packed $out/OpenBoard-$version-windows-x86_64.zip ($(du -h "$out/OpenBoard-$version-windows-x86_64.zip" | cut -f1))"
