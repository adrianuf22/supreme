#!/usr/bin/env bash
# Regenerates the icon files derived from assets/icon.png (the 1024 px app icon):
#   assets/icon-256.png         window and taskbar icon, embedded in the binary
#   assets/windows/supreme.ico  16-256 px, for the Windows exe
#   assets/windows/supreme.res  compiled resource that build.rs links into supreme.exe
# Needs Pillow and zig (pip packages, installed into .local-venv on first run).
set -euo pipefail

cd "$(dirname "$0")/.."
if [[ ! -d .local-venv ]]; then
    python3 -m venv .local-venv
fi
# shellcheck disable=SC1091
source .local-venv/bin/activate
python -c 'import PIL, ziglang' 2>/dev/null || pip install -q pillow ziglang

python - <<'PY'
from PIL import Image
icon = Image.open("assets/icon.png").convert("RGBA")
icon.resize((256, 256), Image.LANCZOS).save("assets/icon-256.png", optimize=True)
sizes = [(s, s) for s in (16, 24, 32, 48, 64, 128, 256)]
icon.save("assets/windows/supreme.ico", sizes=sizes)
PY
(cd assets/windows && python -m ziglang rc /fo supreme.res supreme.rc)
echo "updated assets/icon-256.png, assets/windows/supreme.ico and supreme.res"
