#!/usr/bin/env bash
# Builds the Linux binary with zig against glibc 2.17, so the same file runs
# on any x86_64 distribution from 2014 on (CentOS 7, Ubuntu 14.04 and newer),
# whatever glibc the build machine has.
#
#   scripts/build-linux.sh   →  target/x86_64-unknown-linux-gnu/release/supreme
set -euo pipefail

cd "$(dirname "$0")/.."
TARGET=x86_64-unknown-linux-gnu.2.17
source scripts/zig-setup.sh

cargo zigbuild --locked --release --target "$TARGET"
echo "built target/x86_64-unknown-linux-gnu/release/supreme"
