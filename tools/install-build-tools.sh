#!/bin/sh
# Install Rust and wasm-pack on the Cloudflare build machine, which has neither.
set -eu

RUST=1.99.1
WASM_PACK=wasm-pack-v0.15.2-x86_64-unknown-linux-musl
WASM_PACK_SHA256=2de6f571dc0dcaa5e141930310b2ac63be16d93712f74897c110399a16203adf

curl -fsSL --retry 3 https://sh.rustup.rs |
  sh -s -- -y --no-modify-path --profile minimal --default-toolchain "$RUST" --target wasm32-unknown-unknown

folder=$(mktemp -d)
curl -fsSL --retry 3 -o "$folder/wasm-pack.tar.gz" \
  "https://github.com/rustwasm/wasm-pack/releases/download/v0.15.2/$WASM_PACK.tar.gz"
echo "$WASM_PACK_SHA256  $folder/wasm-pack.tar.gz" | sha256sum -c -
tar -xzf "$folder/wasm-pack.tar.gz" -C "$folder"
mv "$folder/$WASM_PACK/wasm-pack" "$HOME/.cargo/bin/"
rm -r "$folder"
