#!/usr/bin/env bash
# Cross-compiles the Windows build from Linux/WSL, with no system packages:
# zig (from pip, in .local-venv) provides the linker and dlltool.
#
#   scripts/build-windows.sh   →  target/x86_64-pc-windows-gnu/release/supreme.exe
set -euo pipefail

cd "$(dirname "$0")/.."
TARGET=x86_64-pc-windows-gnu
source scripts/zig-setup.sh

# Rust calls x86_64-w64-mingw32-dlltool for raw-dylib imports; zig ships one.
shims=target/zig-shims
mkdir -p "$shims"
printf '#!/bin/sh\nexec python -m ziglang dlltool "$@"\n' > "$shims/x86_64-w64-mingw32-dlltool"
chmod +x "$shims/x86_64-w64-mingw32-dlltool"

PATH="$PWD/$shims:$PATH" cargo zigbuild --locked --release --target "$TARGET"
echo "built target/$TARGET/release/supreme.exe"
