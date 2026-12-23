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
# Where api.mzizi.dev answers (Docker builds, CI, the Workers build), it also builds
# mzizi.dev's tokens, components and overview pages from the live API, as mzizi.dev's own
# build does, and writes:
#
#   $OUT/api/*.json            what those pages read from the API, so the Rust pages draw
#                              from the same data
#   $OUT/reference/{tokens,components,index}.html
#                              those pages as mzizi.dev renders them
#   $OUT/pages.css             the styles Astro inlines into those pages
#
# Without the API (an offline machine) it builds as before, and the beta says so on /checks.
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

# The API pages, kept only where the API answers.
api="${MZIZI_API_ORIGIN:-https://api.mzizi.dev}"
keep=()
mkdir -p "$out/api"
if node -e '
  const [api, out] = process.argv.slice(1);
  const fs = require("fs");
  const get = async (path, file) => {
    const r = await fetch(`${api}/v1${path}`, { headers: { accept: "application/json" } });
    if (!r.ok) throw new Error(`${path} answered ${r.status}`);
    fs.writeFileSync(`${out}/${file}`, JSON.stringify(await r.json()));
  };
  const json = async (url, headers = {}) => {
    const r = await fetch(url, { headers: { accept: "application/json", ...headers } });
    return { status: r.status, ok: r.ok, body: r.ok ? await r.json() : await r.text() };
  };
  (async () => {
    await get("/brand", "brand.json");
    await get("/ui/mzizi-tokens-globals", "mzizi-tokens-globals.json");
    await get("/ui", "ui.json");
    await get("/architecture", "architecture.json");
    // Which components have a Rust implementation, and the crate each names: what
    // mzizi.dev reads from /rs/<name> for every component.
    const { items } = JSON.parse(fs.readFileSync(`${out}/ui.json`, "utf8"));
    const rust = {};
    for (let i = 0; i < items.length; i += 16) {
      await Promise.all(items.slice(i, i + 16).map(async ({ name }) => {
        const r = await json(`${api}/v1/rs/${encodeURIComponent(name)}`);
        if (r.ok) rust[name] = { crate: r.body.crate };
        else if (r.status === 404 && String(r.body).includes("has no Rust implementation")) rust[name] = null;
        else throw new Error(`/rs/${name} answered ${r.status}`);
      }));
    }
    // The state of each crate on crates.io, as mzizi.dev asks it.
    const names = new Set(["mzizi-roots", "mzizi-roots-server"]);
    for (const r of Object.values(rust)) if (r) names.add(r.crate.name);
    const crates = {};
    for (const name of names) {
      try {
        const r = await json(`https://crates.io/api/v1/crates/${encodeURIComponent(name)}`, {
          "user-agent": "mzizi-site build (https://github.com/mzizi-dev/mzizi-site)",
        });
        const v = r.ok && r.body.crate && r.body.crate.max_version;
        crates[name] = r.status === 404 ? { state: "absent" } : v ? { state: "published", version: v } : { state: "unknown" };
      } catch {
        crates[name] = { state: "unknown" };
      }
    }
    fs.writeFileSync(`${out}/rust.json`, JSON.stringify({ rust, crates }));
    // The CLI version the overview names, as mzizi.dev asks npm for it: `latest`.
    let cli = { state: "unknown" };
    try {
      const r = await json("https://registry.npmjs.org/@nyuchi%2fmzizi-cli/latest");
      cli = r.status === 404 ? { state: "absent" } : r.ok && r.body.version ? { state: "published", version: r.body.version } : cli;
    } catch {}
    fs.writeFileSync(`${out}/cli.json`, JSON.stringify(cli));
  })().catch((e) => { console.error(`site-assets: ${e.message}`); process.exit(1); });
' "$api" "$out/api"; then
  keep=(src/pages/tokens.astro src/pages/components.astro src/pages/index.astro)
  date -u +%Y-%m-%dT%H:%MZ >"$out/api/read-at.txt"
  cp src/data/component-previews.json "$out/api/previews.json" 2>/dev/null || echo '{}' >"$out/api/previews.json"
else
  rm -rf "$out/api"
  echo "site-assets: $api did not answer; building without the API pages" >&2
fi

unbuild() {
  mkdir -p src/unbuilt
  find src/pages -name '*.astro' \
    ! -path 'src/pages/404.astro' ! -path 'src/pages/legal/*' -print0 |
    while IFS= read -r -d '' page; do
      for k in "$@"; do [ "$page" = "$k" ] && continue 2; done
      mkdir -p "src/unbuilt/$(dirname "${page#src/pages/}")"
      mv "$page" "src/unbuilt/${page#src/pages/}"
    done
}

pnpm install --frozen-lockfile --ignore-scripts >/dev/null
unbuild "${keep[@]}"
if [ "${#keep[@]}" -gt 0 ] && ! pnpm exec astro build >/dev/null; then
  # The API answered but a page would not build: keep the stylesheet and the chrome check.
  echo "site-assets: the API pages would not build; building without them" >&2
  for k in "${keep[@]}"; do
    mkdir -p "src/unbuilt/$(dirname "${k#src/pages/}")"
    mv "$k" "src/unbuilt/${k#src/pages/}"
  done
  keep=()
  rm -rf "$out/api" dist
fi
[ -d dist ] || pnpm exec astro build >/dev/null

css="$(find dist/_astro -name 'Site.*.css' | head -n 1)"
[ -n "$css" ] || { echo "site-assets: the Astro build wrote no Site.*.css" >&2; exit 1; }
cp "$css" "$out/site.css"
cp dist/404.html "$out/reference/404.html"
cp dist/legal/privacy.html "$out/reference/privacy.html"
cp dist/legal/terms.html "$out/reference/terms.html"
for k in "${keep[@]}"; do
  name="$(basename "$k" .astro)"
  cp "dist/$name.html" "$out/reference/$name.html"
done
# The styles Astro inlines into those pages (a component's scoped style, a page's own), for
# the beta to serve as a stylesheet: its policy refuses style elements.
node -e '
  const fs = require("fs");
  const [out, ...pages] = process.argv.slice(1);
  const seen = new Set();
  let css = "";
  for (const page of pages) {
    // Not the style inside <noscript>: it is for a browser with scripts off, and the beta
    // draws the tab sets itself (beta.css shows every panel where the server has not).
    const html = fs.readFileSync(page, "utf8").replace(/<noscript>[\s\S]*?<\/noscript>/g, "");
    for (const m of html.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g)) {
      const block = m[1].trim();
      if (block && !seen.has(block)) { seen.add(block); css += block + "\n"; }
    }
  }
  fs.writeFileSync(out, css);
' "$out/pages.css" "$out"/reference/*.html
echo "site-assets: $(wc -c <"$out/site.css") bytes of site.css, $((3 + ${#keep[@]})) reference pages"
