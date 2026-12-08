#!/usr/bin/env bash
# Builds the Windows exe, installs it to %LOCALAPPDATA%\Programs\Supreme and
# links the `sup` launcher into ~/.local/bin. Re-run to update.
set -euo pipefail

cd "$(dirname "$0")/.."
repo=$PWD

scripts/build-windows.sh

appdata=$(cd /mnt/c && cmd.exe /c 'echo %LOCALAPPDATA%' 2>/dev/null | tr -d '\r')
dest="$(wslpath -u "$appdata")/Programs/Supreme"
mkdir -p "$dest"
if ! cp target/x86_64-pc-windows-gnu/release/supreme.exe "$dest/supreme.exe"; then
    echo "install: could not replace $dest/supreme.exe; close Supreme and retry" >&2
    exit 1
fi

config="${XDG_CONFIG_HOME:-$HOME/.config}/supreme"
mkdir -p "$config"
echo "$dest/supreme.exe" > "$config/exe-path"

mkdir -p "$HOME/.local/bin"
# Remove the launcher's old name if it is our link.
if [[ -L $HOME/.local/bin/supreme && $(readlink "$HOME/.local/bin/supreme") == "$repo/scripts/supreme" ]]; then
    rm "$HOME/.local/bin/supreme"
fi
ln -sf "$repo/scripts/sup" "$HOME/.local/bin/sup"

echo "installed $dest/supreme.exe"
echo "launcher  ~/.local/bin/sup -> $repo/scripts/sup"
case ":$PATH:" in
    *":$HOME/.local/bin:"*) ;;
    *) echo "note: add ~/.local/bin to your PATH" ;;
esac
