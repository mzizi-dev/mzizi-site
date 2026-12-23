# beta.mzizi.dev

mzizi.dev, drawn and served by Rust. The beta wears mzizi.dev's own header,
menu, page head and footer, on mzizi.dev's own stylesheet, and shows new Mzizi
components and the visual identity inside them. It is built on Mzizi Roots (no
Dioxus) and serves plain HTML and CSS. No JavaScript runs on the server or in
the page: the menu and search panel open with the HTML popover attribute, and
search is answered by the server.

## What it does

- **Builds:** `cargo build` renders every page from Mzizi Roots and the
  registry pinned in `registry.rev`, in the chrome from `src/chrome.rs`.
- **Matches mzizi.dev:** `scripts/site-assets.sh` builds mzizi.dev's stylesheet
  from `src/styles/site.css` (Tailwind over `@bundu/ui`, the one step that is
  not Rust) and three of its pages. `mzizi-beta check` holds the Rust header,
  menu, page head and footer against those pages and fails on any difference.
- **Checks:** every page is checked for the shell, the mark and the Bundu
  floor (hit regions, gaps, text sizes, contrast). The server refuses to start
  if a page fails.
- **Suites:** the image build runs the Mzizi Roots tests, the beta's own tests
  and `mz floor`, and publishes the results at `/checks.tsv` and `/logs/`.
- **Serves:** an axum server on port 8080, GET and HEAD only, with `/search`
  and `/healthz`. Pages live at mzizi.dev's paths, such as `/components`; a
  page mzizi.dev has and the beta does not draw yet links to mzizi.dev. The
  components page's filter box is a form the server answers
  (`/components?q=&type=`); static exports leave it out. On the overview, the
  contract bench's step buttons and its tab set do the same (`/?sm=48&step=sm:-4`,
  `/?tab=isnt`), with the bench's messages as `mz contract` gives them; static
  exports show the bench's first paint and every tab panel, as mzizi.dev does
  with scripts off.
- **mzizi.dev's pages:** `/` (the overview), `/components` and `/tokens` are
  mzizi.dev's own, drawn in Rust from the API answers the build read, and each
  body is held against mzizi.dev's render. The overview's fixed prose is kept
  as mzizi.dev renders it, in `src/overview.html`, with its data filled in by
  `src/overview_page.rs`. The beta's own summary is at `/beta`.

## Run it locally

```sh
cd beta
git clone https://github.com/mzizi-dev/mzizi-registry registry
git -C registry checkout "$(cat registry.rev)"
scripts/site-assets.sh .. data/site   # needs pnpm; mzizi.dev's stylesheet
cargo test
BETA_DATA=data cargo run -- check
BETA_DATA=data cargo run -- serve      # http://localhost:8080
```

`registry/` is gitignored. To test against a local registry checkout, point a
symlink at it instead.

## Build the container

The build context is the repository root, because the page uses
`public/brand/mzizi-mark.svg`:

```sh
docker build -f beta/Dockerfile --build-arg GIT_SHA="$(git rev-parse HEAD)" .
```

## Deploy on Vercel

Vercel runs the same image as a container. `Dockerfile.vercel` and
`Dockerfile.vercel.dockerignore` at the repository root are links to
`beta/Dockerfile` and its ignore file, so Vercel builds the image from the
repository root, the same build context as above. The Vercel project needs:

- **Root directory:** the repository root
- **Environment variable:** `PORT` set to `8080`, the port the server listens on

## Deploy on Coolify

Create an application from this repository with these settings:

- **Build pack:** Dockerfile
- **Base directory:** `/`
- **Dockerfile location:** `/beta/Dockerfile`
- **Port:** 8080
- **Domain:** `https://beta.mzizi.dev`
- **Build argument:** `GIT_SHA` set to the commit Coolify builds
- **Health check:** built into the image (`mzizi-beta healthcheck`)

To move the beta to a newer registry, change `registry.rev` in a pull request.

## Until the container serves

`cf-build.sh` and `wrangler.jsonc` build the same pages as static files for the
Cloudflare Worker `mzizi-beta`, which serves beta.mzizi.dev until the Coolify
app does. On that host `/search` lists every page instead of answering a query.
Retire both once beta.mzizi.dev points at the container.
