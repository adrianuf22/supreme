#!/usr/bin/env bash
# Builds Supreme.app: the release binary, Info.plist, icon, ad-hoc signature.
#
#   scripts/bundle-macos.sh [--universal] [OUT_DIR]
#
# --universal builds for Apple Silicon and Intel and joins them with lipo
# (needs `rustup target add aarch64-apple-darwin x86_64-apple-darwin`).
# OUT_DIR defaults to target/macos. Used by install-macos.sh and CI.
set -euo pipefail

cd "$(dirname "$0")/.."

universal=false
if [[ ${1-} == --universal ]]; then
    universal=true
    shift
fi
out=${1:-target/macos}

if $universal; then
    targets=(aarch64-apple-darwin x86_64-apple-darwin)
    bins=()
    for t in "${targets[@]}"; do
        cargo build --release --locked --target "$t"
        bins+=("target/$t/release/supreme")
    done
    bin=target/universal/supreme
    mkdir -p "$(dirname "$bin")"
    lipo -create -output "$bin" "${bins[@]}"
else
    cargo build --release --locked
    bin=target/release/supreme
fi

# Bundle versions must be numbers: 0.1.0-beta.5 -> 0.1.0.
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
short=${version%%-*}

app="$out/Supreme.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$bin" "$app/Contents/MacOS/supreme"

iconset=$(mktemp -d "${TMPDIR:-/tmp}/supreme-icon.XXXXXX")/supreme.iconset
mkdir -p "$iconset"
for s in 16 32 128 256 512; do
    sips -z "$s" "$s" assets/icon.png --out "$iconset/icon_${s}x${s}.png" >/dev/null
    sips -z $((s * 2)) $((s * 2)) assets/icon.png --out "$iconset/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/supreme.icns"
rm -rf "$(dirname "$iconset")"

cat >"$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>Supreme</string>
    <key>CFBundleDisplayName</key>
    <string>Supreme</string>
    <key>CFBundleIdentifier</key>
    <string>dev.reisraff.supreme</string>
    <key>CFBundleShortVersionString</key>
    <string>$short</string>
    <key>CFBundleVersion</key>
    <string>$short</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleExecutable</key>
    <string>supreme</string>
    <key>CFBundleIconFile</key>
    <string>supreme</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST

# Ad-hoc: no Apple account needed. It seals the bundle, but Gatekeeper still
# asks before opening a downloaded copy (see docs/FEATURES.md).
codesign --force --sign - "$app"

echo "$app ($version)"
