#!/usr/bin/env bash
# Uso local e no GitHub Actions. Não altera as associações do desktop.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ ${1:-} != --no-build ]]; then
    cargo build --locked --release --bin rustfiles
fi
mkdir -p target dist
stage=$(mktemp -d target/linux.XXXXXXXX)
trap 'rm -rf -- "$stage"' EXIT
install -m755 target/release/rustfiles "$stage/"
cp README.md changelog.md "$stage/"
cp assets/lucide/LICENSE "$stage/LICENSE-lucide.txt"
cp packaging/linux/rustfiles-portable "$stage/"
cp -r packaging/linux "$stage/integration"
cp docs/LINUX.md "$stage/"
tar -czf dist/Rustfiles-Linux-x64.tar.gz -C "$stage" .
(cd dist && sha256sum Rustfiles-Linux-x64.tar.gz >Rustfiles-Linux-x64.tar.gz.sha256)
