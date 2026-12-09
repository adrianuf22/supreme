#!/usr/bin/env bash
# Builds the macOS release binary, bundles ~/Applications/Supreme.app, and
# links the `sup` launcher into ~/.local/bin. Re-run to update.
set -euo pipefail

cd "$(dirname "$0")/.."
repo=$PWD

cargo build --release

app="$HOME/Applications/Supreme.app"
macos="$app/Contents/MacOS"
res="$app/Contents/Resources"
mkdir -p "$macos" "$res"
cp target/release/supreme "$macos/supreme"

if command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1; then
    iconset=$(mktemp -d "${TMPDIR:-/tmp}/supreme-icon.XXXXXX").iconset
    mkdir -p "$iconset"
    for s in 16 32 128 256 512; do
        sips -z "$s" "$s" assets/icon.png --out "$iconset/icon_${s}x${s}.png" >/dev/null
        s2=$((s * 2))
        if ((s2 <= 1024)); then
            sips -z "$s2" "$s2" assets/icon.png --out "$iconset/icon_${s}x${s}@2x.png" >/dev/null
        fi
    done
    iconutil -c icns "$iconset" -o "$res/supreme.icns"
    rm -rf "$iconset"
fi

cat >"$app/Contents/Info.plist" <<'PLIST'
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
    <key>CFBundleVersion</key>
    <string>0.1.0</string>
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

config="${XDG_CONFIG_HOME:-$HOME/.config}/supreme"
mkdir -p "$config"
echo "$macos/supreme" > "$config/exe-path"

mkdir -p "$HOME/.local/bin"
ln -sf "$repo/scripts/sup" "$HOME/.local/bin/sup"

echo "installed $app"
echo "launcher  ~/.local/bin/sup -> $repo/scripts/sup"
case ":$PATH:" in
    *":$HOME/.local/bin:"*) ;;
    *) echo "note: add ~/.local/bin to your PATH" ;;
esac
