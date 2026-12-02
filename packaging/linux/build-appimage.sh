#!/bin/sh
set -eu

SCRIPT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
ROOT="$(CDPATH= cd -- "$SCRIPT_DIR/../.." && pwd)"
APPDIR="$ROOT/target/appimage/Paddle76.AppDir"
OUTPUT="$ROOT/dist/Paddle-76-x86_64.AppImage"
APPIMAGETOOL="${APPIMAGETOOL:-appimagetool}"

if ! command -v "$APPIMAGETOOL" >/dev/null 2>&1; then
    printf 'appimagetool was not found; set APPIMAGETOOL to its executable path.\n' >&2
    exit 1
fi

cargo build --manifest-path "$ROOT/Cargo.toml" --release
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/lib" "$APPDIR/usr/share/doc/paddle76" "$ROOT/dist"
cp "$ROOT/target/release/paddle76" "$APPDIR/usr/bin/paddle76"
cp "$SCRIPT_DIR/AppRun" "$APPDIR/AppRun"
cp "$SCRIPT_DIR/paddle76.desktop" "$APPDIR/io.github.felthamn136.Paddle76.desktop"
cp "$ROOT/assets/paddle76-icon.png" "$APPDIR/paddle76.png"
cp "$ROOT/assets/paddle76-icon.png" "$APPDIR/.DirIcon"
cp "$ROOT/assets/Righteous-OFL.txt" "$APPDIR/usr/share/doc/paddle76/Righteous-OFL.txt"
cp "$ROOT/LICENSE" "$APPDIR/usr/share/doc/paddle76/LICENSE"
cp "$ROOT/THIRD_PARTY_LICENSES.html" "$APPDIR/usr/share/doc/paddle76/THIRD_PARTY_LICENSES.html"

for library in libudev.so.1 libasound.so.2 libgcc_s.so.1; do
    library_path="$(ldconfig -p | awk -v library="$library" '$1 == library && /x86-64/ { print $NF; exit }')"
    if [ -z "$library_path" ]; then
        printf 'Required runtime library was not found: %s\n' "$library" >&2
        exit 1
    fi
    cp -L "$library_path" "$APPDIR/usr/lib/$library"
done

chmod a+rx "$APPDIR/AppRun" "$APPDIR/usr/bin/paddle76"
chmod a+r \
    "$APPDIR/io.github.felthamn136.Paddle76.desktop" \
    "$APPDIR/paddle76.png" \
    "$APPDIR/.DirIcon" \
    "$APPDIR/usr/lib/"*

ARCH=x86_64 "$APPIMAGETOOL" --no-appstream "$APPDIR" "$OUTPUT"
printf 'Created %s\n' "$OUTPUT"
