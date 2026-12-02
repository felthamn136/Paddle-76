#!/bin/sh
set -eu

SCRIPT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
ROOT="$(CDPATH= cd -- "$SCRIPT_DIR/../.." && pwd)"
SNAPDIR="$ROOT/target/snap/Paddle76"
OUTPUT="$ROOT/dist"

if ! command -v snap >/dev/null 2>&1; then
    printf 'The snap command is required to build the package.\n' >&2
    exit 1
fi

cargo build --manifest-path "$ROOT/Cargo.toml" --release
mkdir -p \
    "$SNAPDIR/bin" \
    "$SNAPDIR/lib/x86_64-linux-gnu" \
    "$SNAPDIR/meta/gui" \
    "$SNAPDIR/share/doc/paddle76" \
    "$OUTPUT"
cp "$ROOT/target/release/paddle76" "$SNAPDIR/bin/paddle76"
cp "$SCRIPT_DIR/snap.yaml" "$SNAPDIR/meta/snap.yaml"
cp "$SCRIPT_DIR/paddle-76.desktop" "$SNAPDIR/meta/gui/paddle-76.desktop"
cp "$ROOT/assets/paddle76-icon.png" "$SNAPDIR/meta/gui/paddle76.png"
cp "$ROOT/assets/Righteous-OFL.txt" "$SNAPDIR/share/doc/paddle76/Righteous-OFL.txt"
cp "$ROOT/LICENSE" "$SNAPDIR/share/doc/paddle76/LICENSE"
cp "$ROOT/THIRD_PARTY_LICENSES.html" "$SNAPDIR/share/doc/paddle76/THIRD_PARTY_LICENSES.html"

for library in libudev.so.1 libasound.so.2 libgcc_s.so.1; do
    library_path="$(ldconfig -p | awk -v library="$library" '$1 == library && /x86-64/ { print $NF; exit }')"
    if [ -z "$library_path" ]; then
        printf 'Required runtime library was not found: %s\n' "$library" >&2
        exit 1
    fi
    cp -L "$library_path" "$SNAPDIR/lib/x86_64-linux-gnu/$library"
done

chmod a+rx "$SNAPDIR/bin/paddle76"
chmod a+r "$SNAPDIR/meta/snap.yaml" "$SNAPDIR/meta/gui/"*
snap pack --check-skeleton "$SNAPDIR"
snap pack --filename=paddle-76_0.1.0_amd64.snap "$SNAPDIR" "$OUTPUT"
printf 'Created %s/paddle-76_0.1.0_amd64.snap\n' "$OUTPUT"
