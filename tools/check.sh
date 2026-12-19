#!/usr/bin/env bash
# Verificações repetíveis a partir de qualquer diretório. As opções vão para performance.py.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fmt --check
cargo clippy --locked --release --all-targets --features screenshot --no-deps -- -D warnings
cargo test --locked --release --features screenshot -- --include-ignored
python3 -m unittest discover -s tools -p 'test_*.py'
python3 tools/performance.py "$@"
