#!/bin/sh
# Builds and installs the `studytui` command into ~/.cargo/bin
set -e
cargo install --path "$(dirname "$0")" --force
echo "Done. Run: studytui   (make sure ~/.cargo/bin is in your PATH)"
