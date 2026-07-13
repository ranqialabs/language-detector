#!/bin/sh
# Build command para o Cloudflare Workers Builds (CI).
# O ambiente de CI não vem com Rust, então instalamos via rustup.
# Se cargo já existir (ex.: build local), pula a instalação.
set -e

if ! command -v cargo >/dev/null 2>&1; then
  curl https://sh.rustup.rs -sSf | sh -s -- -y
  . "$HOME/.cargo/env"
fi

cargo install -q worker-build
worker-build --release
