#!/bin/bash

# Build script for the Leptos frontend

set -e

echo "Building quant-frontend WASM module..."

# Get the script directory and workspace root
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WORKSPACE_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

# Build the WASM module from workspace root
cd "$WORKSPACE_ROOT"
cargo build --package quant-frontend --target wasm32-unknown-unknown --release

# Generate JS bindings
wasm-bindgen "$WORKSPACE_ROOT/target/wasm32-unknown-unknown/release/quant_frontend.wasm" \
    --out-dir "$SCRIPT_DIR/public/pkg" \
    --target web \
    --no-typescript

echo "Build complete! WASM module is in public/pkg/"
echo ""
echo "To serve the frontend, run:"
echo "  cd public && python3 -m http.server 8080"
echo ""
echo "Or use a tool like 'simple-http-server' or 'miniserve':"
echo "  cargo install miniserve"
echo "  miniserve public --port 8080"

