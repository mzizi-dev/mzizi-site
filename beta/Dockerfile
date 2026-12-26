# syntax=docker/dockerfile:1
# beta.mzizi.dev: the native Rust server, as a standard OCI image.
#
# Build context: the root of mzizi-site. The first stage builds mzizi.dev's own stylesheet from
# src/styles/site.css (the one step that is not Rust, scripts/site-assets.sh); the server compiles
# in mzizi.dev's icons from public/.
#   docker build -f beta/Dockerfile --build-arg GIT_SHA="$(git rev-parse HEAD)" -t mzizi-beta .
#   docker run --rm -p 8080:8080 mzizi-beta
#
# Both base images are pinned by digest, the same pins the Nyuchi Servers API origin uses, so a
# moved tag cannot change what is built. Moving to newer images is a deliberate change here.
FROM node:22-bookworm-slim@sha256:c88745c2d38bc82ba20d2bdfdb18423b1d2b8968dbcfc6dbae140044ed14b31e AS site
WORKDIR /src
COPY . .
RUN corepack enable \
 && beta/scripts/site-assets.sh /src /out/site

FROM rust:1.97-slim-bookworm@sha256:2775a09d208ff0d7c1f50490c45b62db929e87ba1dcbc3f2132ac71a704bcdd3 AS build
# git fetches mzizi-registry at the pinned commit; cmake builds aws-lc for the Mzizi CLI's TLS.
RUN apt-get update \
 && apt-get install -y --no-install-recommends git cmake ca-certificates \
 && rm -rf /var/lib/apt/lists/*
# `mz floor`, the Mzizi CLI's spacing-floor check, built from crates.io.
RUN cargo install mzizi-cli --version 0.17.0 --locked
WORKDIR /src
COPY public/ public/
COPY beta/ beta/
COPY --from=site /out/site /srv/beta/site
# mzizi-registry at the commit in registry.rev: the Roots crate, the stylesheets and the icons.
RUN rev="$(tr -d '[:space:]' < beta/registry.rev)" \
 && rm -rf beta/registry \
 && git init -q beta/registry \
 && git -C beta/registry fetch -q --depth 1 https://github.com/mzizi-dev/mzizi-registry "$rev" \
 && git -C beta/registry checkout -q FETCH_HEAD
WORKDIR /src/beta
# A page that fails the shell or identity checks, or a header, menu, page head or footer that is
# no longer the same as mzizi.dev's, fails the build here.
RUN cargo build --release --locked && cargo test --release --locked \
 && BETA_DATA=/srv/beta ./target/release/mzizi-beta check
# The suites the beta reports (Roots tests, its own tests, mz floor). A failing suite is shown
# on /checks/, not fatal.
RUN ./target/release/mzizi-beta suites --registry registry --beta . --out /srv/beta

# Distroless (Debian 12, the same glibc as the build stage): no shell, no package manager, and
# the `nonroot` user (uid 65532).
FROM gcr.io/distroless/cc-debian12:nonroot@sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f
ARG GIT_SHA
ARG BETA_BRANCH=main
ENV GIT_SHA=${GIT_SHA} \
    BETA_BRANCH=${BETA_BRANCH} \
    BETA_LISTEN=0.0.0.0:8080 \
    BETA_DATA=/srv/beta
COPY --from=build /src/beta/target/release/mzizi-beta /usr/local/bin/mzizi-beta
COPY --from=build /srv/beta /srv/beta
USER nonroot:nonroot
EXPOSE 8080
# The server answers its own health check: no shell or curl in the image.
HEALTHCHECK --interval=30s --timeout=5s --start-period=5s --retries=3 \
  CMD ["/usr/local/bin/mzizi-beta", "healthcheck"]
ENTRYPOINT ["/usr/local/bin/mzizi-beta"]
CMD ["serve"]
