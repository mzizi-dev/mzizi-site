#!/usr/bin/env bash
# Builds beta.mzizi.dev as static files into ./dist, for the interim Cloudflare Worker
# `mzizi-beta` (Workers Builds, root directory `beta`, deploy command `npx wrangler deploy`).
#
# This is a stopgap until the Coolify container serves beta.mzizi.dev: the same Rust renderer
# writes every page to files instead of serving them, so the pages are the same, but `/search`
# lists every page instead of answering a query (a static host cannot). The container build is
# ./Dockerfile.
set -euo pipefail
cd "$(dirname "$0")"
repo="$(cd .. && pwd)"

if ! command -v cargo >/dev/null 2>&1; then
  # rustup-init from the Rust project's own server, checked against its published SHA-256
  # before it runs. Nothing is piped into a shell.
  tmp="$(mktemp -d)"
  url="https://static.rust-lang.org/rustup/dist/x86_64-unknown-linux-gnu/rustup-init"
  curl --proto '=https' --tlsv1.2 -sSfL -o "$tmp/rustup-init" "$url"
  curl --proto '=https' --tlsv1.2 -sSfL -o "$tmp/rustup-init.sha256" "$url.sha256"
  expected="$(cut -d ' ' -f 1 "$tmp/rustup-init.sha256")"
  echo "$expected  $tmp/rustup-init" | sha256sum --check --status
  chmod +x "$tmp/rustup-init"
  "$tmp/rustup-init" -y --profile minimal --no-modify-path
  rm -rf "$tmp"
  export PATH="$HOME/.cargo/bin:$PATH"
fi

# mzizi-registry at the pinned commit.
rev="$(tr -d '[:space:]' < registry.rev)"
if [ ! -d registry/.git ] || [ "$(git -C registry rev-parse HEAD)" != "$rev" ]; then
  rm -rf registry
  git init -q registry
  git -C registry fetch -q --depth 1 https://github.com/mzizi-dev/mzizi-registry "$rev"
  git -C registry checkout -q FETCH_HEAD
fi

# mzizi.dev's own stylesheet and reference pages.
data="$PWD/data"
rm -rf "$data"
mkdir -p "$data"
corepack enable >/dev/null 2>&1 || true
scripts/site-assets.sh "$repo" "$data/site"

# `mz floor` from npm, under the name the suites call.
shim="$(mktemp -d)"
printf '#!/bin/sh\nexec npx --yes @nyuchi/mzizi-cli "$@"\n' > "$shim/mz"
chmod +x "$shim/mz"
PATH="$shim:$PATH"

cargo build --release --locked
PATH="$shim:$PATH" ./target/release/mzizi-beta suites --registry registry --beta . --out "$data"

sha="${WORKERS_CI_COMMIT_SHA:-}"
if ! [[ "$sha" =~ ^[0-9a-f]{7,40}$ ]]; then
  sha="$(git -C "$repo" rev-parse HEAD 2>/dev/null || echo)"
fi
rm -rf dist
GIT_SHA="$sha" BETA_BRANCH="${WORKERS_CI_BRANCH:-local}" BETA_DATA="$data" \
  ./target/release/mzizi-beta export dist
