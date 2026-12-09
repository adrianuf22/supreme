#!/usr/bin/env bash
# Builds Supreme.app, installs it to ~/Applications and links the `sup`
# launcher into ~/.local/bin. Re-run to update; quit Supreme first.
set -euo pipefail

cd "$(dirname "$0")/.."
repo=$PWD

scripts/bundle-macos.sh target/macos

app="$HOME/Applications/Supreme.app"
mkdir -p "$HOME/Applications"
rm -rf "$app"
cp -R target/macos/Supreme.app "$app"

config="${XDG_CONFIG_HOME:-$HOME/.config}/supreme"
mkdir -p "$config"
echo "$app/Contents/MacOS/supreme" > "$config/exe-path"

mkdir -p "$HOME/.local/bin"
ln -sf "$repo/scripts/sup" "$HOME/.local/bin/sup"

echo "installed $app"
echo "launcher  ~/.local/bin/sup -> $repo/scripts/sup"
case ":$PATH:" in
    *":$HOME/.local/bin:"*) ;;
    *) echo "note: add ~/.local/bin to your PATH" ;;
esac
