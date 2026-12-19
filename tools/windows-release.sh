#!/usr/bin/env bash
# Compilação cruzada a partir do Linux. Ferramentas em target/wintools ou no PATH.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$PWD/target/wintools/usr/bin:$PATH"
export GPUI_SHADERS_DIR="${GPUI_SHADERS_DIR:-$PWD/target/wintools/shaders}"
for module in quad opaque_quad shadow path_tile underline monochrome_sprite subpixel_sprite polychrome_sprite; do
    for stage in vs ps; do
        shader="$GPUI_SHADERS_DIR/${module}_$stage.cso"
        if [[ ! -s "$shader" ]]; then
            echo "Shader ausente ou vazio em $shader" >&2
            exit 1
        fi
    done
done
cargo build --release --locked --target x86_64-pc-windows-gnu
mkdir -p target/windows-x64
x86_64-w64-mingw32-strip --strip-debug -o target/windows-x64/rustfiles.exe target/x86_64-pc-windows-gnu/release/rustfiles.exe
cp docs/WINDOWS.md target/windows-x64/LEIA-ME.txt
(cd target/windows-x64 && sha256sum rustfiles.exe > SHA256SUMS.txt && python3 -m zipfile -c ../Rustfiles-Windows-x64.zip rustfiles.exe LEIA-ME.txt SHA256SUMS.txt)
sha256sum target/Rustfiles-Windows-x64.zip
