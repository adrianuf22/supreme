#!/usr/bin/env bash
# Cross-compiles the Windows build from Linux/WSL, with no system packages:
# zig (from pip, in .local-venv) provides the linker and dlltool.
#
#   scripts/build-windows.sh   →  target/x86_64-pc-windows-gnu/release/supreme.exe
set -euo pipefail

cd "$(dirname "$0")/.."
TARGET=x86_64-pc-windows-gnu

if [[ ! -d .local-venv ]]; then
    python3 -m venv .local-venv
fi
# shellcheck disable=SC1091
source .local-venv/bin/activate
python -c 'import ziglang' 2>/dev/null || pip install -q ziglang

rustup target list --installed | grep -qx "$TARGET" || rustup target add "$TARGET"
# 0.20.x is the last cargo-zigbuild that builds on Rust < 1.88.
command -v cargo-zigbuild >/dev/null || cargo install --locked cargo-zigbuild@0.20.1

# Rust calls x86_64-w64-mingw32-dlltool for raw-dylib imports; zig ships one.
shims=target/zig-shims
mkdir -p "$shims"
printf '#!/bin/sh\nexec python -m ziglang dlltool "$@"\n' > "$shims/x86_64-w64-mingw32-dlltool"
chmod +x "$shims/x86_64-w64-mingw32-dlltool"

PATH="$PWD/$shims:$PATH" cargo zigbuild --release --target "$TARGET"
echo "built target/$TARGET/release/supreme.exe"
