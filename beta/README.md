# beta.mzizi.dev

A small native Rust server that shows new Mzizi components and the visual
identity, and runs Mzizi's own checks against them. It is built on Mzizi Roots
(no Dioxus) and serves plain HTML and CSS. No JavaScript runs on the server or
in the page.

## What it does

- **Builds:** `cargo build` renders every page from Mzizi Roots and the
  registry stylesheets pinned in `registry.rev`.
- **Checks:** before serving, it checks every page for the shell, the tree mark
  and the Bundu floor (hit regions, gaps, text sizes, contrast). It refuses to
  start if a page fails.
- **Suites:** the image build runs the Mzizi Roots tests, the beta's own tests
  and `mz floor`, and publishes the results at `/checks.tsv` and `/logs/`.
- **Serves:** an axum server on port 8080, GET and HEAD only, with `/healthz`
  for the container health check.

## Run it locally

```sh
cd beta
git clone https://github.com/mzizi-dev/mzizi-registry registry
git -C registry checkout "$(cat registry.rev)"
cargo test
cargo run -- check
cargo run -- serve   # http://localhost:8080
```

`registry/` is gitignored. To test against a local registry checkout, point a
symlink at it instead.

## Build the container

The build context is the repository root, because the page uses
`public/brand/mzizi-mark.svg`:

```sh
docker build -f beta/Dockerfile --build-arg GIT_SHA="$(git rev-parse HEAD)" .
```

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
