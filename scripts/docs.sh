#!/usr/bin/env bash
# Builds the documentation of every crate. A warning, such as a link that leads nowhere, fails.
set -euo pipefail

export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-.sergeant/work/cargo}" RUSTDOCFLAGS="-D warnings"
cargo doc --workspace --no-deps --document-private-items --locked
