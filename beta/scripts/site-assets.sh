#!/usr/bin/env bash
# The beta's one build step that is not Rust: mzizi.dev's own stylesheet.
#
# mzizi.dev is styled by src/styles/site.css (Tailwind v4 over @bundu/ui), compiled by the
# site's Astro build. The beta uses that same compiled file, so the two cannot drift apart.
# This builds the pages of mzizi.dev that need no network (404 and the legal pages) from a copy
# of the repository, with every other page moved out of src/pages but kept on disk so Tailwind
# still sees their classes, and writes:
#
#   $OUT/site.css              the compiled stylesheet, the same one mzizi.dev serves
#   $OUT/reference/*.html      those pages as mzizi.dev renders them, which `mzizi-beta check`
#                              holds the Rust header, menu and footer against
#
# Usage: beta/scripts/site-assets.sh <repo-root> <out-dir>
set -euo pipefail
root="$(cd "$1" && pwd)"
out="$2"
mkdir -p "$out/reference"
out="$(cd "$out" && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# A copy of the tracked files (or of the build context, where there is no git).
if git -C "$root" rev-parse --git-dir >/dev/null 2>&1; then
  git -C "$root" ls-files -z | (cd "$root" && xargs -0 cp --parents -t "$work")
else
  (cd "$root" && tar --exclude=./beta --exclude=./node_modules -cf - .) | (cd "$work" && tar -xf -)
fi
cd "$work"
rm -rf beta
mkdir -p src/unbuilt
find src/pages -name '*.astro' \
  ! -path 'src/pages/404.astro' ! -path 'src/pages/legal/*' -print0 |
  while IFS= read -r -d '' page; do
    mkdir -p "src/unbuilt/$(dirname "${page#src/pages/}")"
    mv "$page" "src/unbuilt/${page#src/pages/}"
  done

pnpm install --frozen-lockfile --ignore-scripts >/dev/null
pnpm exec astro build >/dev/null

css="$(find dist/_astro -name 'Site.*.css' | head -n 1)"
[ -n "$css" ] || { echo "site-assets: the Astro build wrote no Site.*.css" >&2; exit 1; }
cp "$css" "$out/site.css"
cp dist/404.html "$out/reference/404.html"
cp dist/legal/privacy.html "$out/reference/privacy.html"
cp dist/legal/terms.html "$out/reference/terms.html"
echo "site-assets: $(wc -c <"$out/site.css") bytes of site.css, 3 reference pages"
