#!/bin/sh
# Compile G3 Control pour Windows 64 bits (depuis Linux, avec MinGW)
set -e
cd "$(dirname "$0")"
x86_64-w64-mingw32-windres icon.rc icon.o
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
RUSTFLAGS="-C link-arg=$PWD/icon.o" cargo build --release --target x86_64-pc-windows-gnu
