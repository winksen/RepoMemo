# syntax=docker/dockerfile:1.7
#
# RepoMemo as containers (roadmap O7): two images from one file.
#
#   docker build --target server -t repomemo-server .   the API, background work and the data folder
#   docker build --target webapp -t repomemo-web    .   the web client over plain HTTP
#   docker build --target edge   -t repomemo-edge   .   Caddy: TLS only, optional, in front of the web image
#
# `docker compose up` (see docker-compose.yml) builds and starts them. The
# guide is mindmap/technical/operations.md, "Running it in containers".

# Every base image is pinned by digest (roadmap E17): a tag can move, a digest cannot.
# Dependabot (.github/dependabot.yml) proposes the next digest, and `npm run container:check`
# refuses a FROM line without one.

# ---------------------------------------------------------------------------
# The web app. The API is the page's own host, so it is called by relative
# address (an empty VITE_REPOMEMO_API_URL): the same image works under any name.
FROM node:22-bookworm-slim@sha256:a6385bc33f0f9d6a08482c87f52baee537a9184e2b47dea1ed97caac62f8960c AS web
WORKDIR /build
COPY package.json package-lock.json ./
COPY apps/desktop/package.json apps/desktop/package.json
RUN npm ci --no-audit --no-fund
COPY apps/desktop apps/desktop
# The list of AI providers, which the client and the server share.
COPY crates/ai/providers.json crates/ai/providers.json
ENV VITE_REPOMEMO_API_URL=""
RUN npm run build

# ---------------------------------------------------------------------------
# The server binary, in three steps so that a change of code does not build the world again (V0.4.7):
# the dependencies are built from a recipe that holds only the manifests and the lock file, in a layer that
# stays cached until a dependency changes; then the code is built on top of it.
FROM rust:1-trixie@sha256:931c2c0531a8b143e044f0f3914dfe802f15bb3d1955f0b657e9359327ac2ffc AS chef
RUN cargo install cargo-chef --locked --version 0.1.71
WORKDIR /build
# The Rust the code asks for, before anything is compiled: brought by `COPY . .` alone, it would come after the dependencies were
# built with the Rust of the base image, and all of them would be built again with every change (V0.14.252).
COPY rust-toolchain.toml rust-toolchain.toml
RUN rustup toolchain install

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS build
COPY --from=planner /build/recipe.json recipe.json
# The dependencies of the server and nothing else. This layer is the one that is reused.
RUN cargo chef cook --release --locked -p repomemo-server --recipe-path recipe.json
COPY . .
# What this build is called, printed by /health and --version (V0.4.3).
ARG REPOMEMO_BUILD_COMMIT=unknown
ARG REPOMEMO_BUILD_DATE=unknown
ARG REPOMEMO_IMAGE_TAG=unknown
RUN cargo build --release --locked -p repomemo-server \
    && mkdir -p /out \
    && strip --strip-unneeded -o /out/repomemo-server target/release/repomemo-server

# ---------------------------------------------------------------------------
# The server, on Debian 13 (trixie): its git 2.47.3 is a release the remote-clone check
# accepts, where Debian 12's 2.39.5 is refused (`npm run container:check` asserts the pair).
# postgresql-client-17 is `pg_dump` and `pg_restore` for the backups of a server on PostgreSQL (V0.12.116): it reads 15 to 17.
# Readings of documents start this same program again, so it must stay where it is.
# Layout-accurate Office previews need LibreOffice, which is large and parses files strangers uploaded:
# the compose file runs it in the `converter` stage below, a container of its own with no network, and
# reaches it through repomemo-soffice-wrapper. `--build-arg WITH_LIBREOFFICE=true` still puts it in this
# image, for a plain `docker run`.
FROM debian:trixie-slim@sha256:f6b08b09a05725f9431502d3b5714f5c4576e82c1a84fa1debe0c24a7e0c3ec4 AS server
ARG WITH_LIBREOFFICE=false
# Text recognition of scans (REPOMEMO_TESSERACT=auto), with the languages named here.
ARG WITH_TESSERACT=false
ARG TESSERACT_LANGUAGES="eng fra osd"
RUN apt-get update \
    && apt-get upgrade -y \
    && apt-get install -y --no-install-recommends ca-certificates git socat postgresql-client-17 \
    && if [ "$WITH_LIBREOFFICE" = "true" ]; then \
         apt-get install -y --no-install-recommends libreoffice-core libreoffice-writer libreoffice-calc libreoffice-impress fonts-dejavu-core; \
       fi \
    && if [ "$WITH_TESSERACT" = "true" ]; then \
         apt-get install -y --no-install-recommends tesseract-ocr $(printf 'tesseract-ocr-%s ' $TESSERACT_LANGUAGES); \
       fi \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --home-dir /var/lib/repomemo --shell /usr/sbin/nologin repomemo \
    && mkdir -p /var/lib/repomemo /var/lib/repomemo-previews /run/soffice \
    && chown repomemo:repomemo /var/lib/repomemo /var/lib/repomemo-previews /run/soffice
COPY --from=build /out/repomemo-server /usr/local/bin/repomemo-server
# The notices of what others wrote (V0.11.265). A release build writes the file first; a local build may have none, and
# deny.toml is named beside it so that the line still has something to copy.
COPY deny.toml THIRD_PARTY_NOTICES.m[d] /usr/share/doc/repomemo/
COPY --chmod=0755 docker/soffice-wrapper.sh /usr/local/bin/repomemo-soffice-wrapper
# Starts as root only to give a volume that belongs to someone else to user 10001 and drop to it (V0.4.10).
COPY --chmod=0755 docker/entrypoint.sh /usr/local/bin/repomemo-entrypoint

# The data folder (the database, the stored files, the key file and the
# backups) is `workspace-data/` under the working directory. Keep it in a volume.
WORKDIR /var/lib/repomemo
VOLUME /var/lib/repomemo
# No USER line: the entrypoint runs as root, fixes the ownership of the data folders and runs the server as
# user 10001 (repomemo). Started with another user, it only checks that the folders can be written.
ENV REPOMEMO_SERVER_ADDR=0.0.0.0:3020 \
    REPOMEMO_SERVER_DATA_DIR=main
EXPOSE 3020
HEALTHCHECK --interval=15s --timeout=5s --start-period=40s --retries=3 \
    CMD ["repomemo-server", "--health"]
# Labels, last so that a new commit does not rebuild what is above (V0.4.9).
ARG REPOMEMO_SOURCE_URL=https://github.com/winksen/RepoMemo
ARG REPOMEMO_BUILD_COMMIT=unknown
ARG REPOMEMO_BUILD_DATE=unknown
ARG REPOMEMO_IMAGE_TAG=unknown
LABEL org.opencontainers.image.title="repomemo-server" \
      org.opencontainers.image.description="RepoMemo API: the server, its database and its stored files" \
      org.opencontainers.image.source="${REPOMEMO_SOURCE_URL}" \
      org.opencontainers.image.licenses="MIT" \
      org.opencontainers.image.version="${REPOMEMO_IMAGE_TAG}" \
      org.opencontainers.image.revision="${REPOMEMO_BUILD_COMMIT}" \
      org.opencontainers.image.created="${REPOMEMO_BUILD_DATE}"
ENTRYPOINT ["repomemo-entrypoint"]

# ---------------------------------------------------------------------------
# The converter (V0.2.148): LibreOffice and nothing else, for the compose profile `previews`. It listens on a
# socket on a volume it shares with the server, sees only the previews volume, and has no network.
# Debian 13's LibreOffice may be older than the fixed releases the server insists on; the server says so in
# System > Overview and converts nothing until it is a release at or past them.
FROM debian:trixie-slim@sha256:f6b08b09a05725f9431502d3b5714f5c4576e82c1a84fa1debe0c24a7e0c3ec4 AS converter
RUN apt-get update \
    && apt-get upgrade -y \
    && apt-get install -y --no-install-recommends bash socat libreoffice-core libreoffice-writer libreoffice-calc libreoffice-impress fonts-dejavu-core \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --home-dir /tmp --shell /usr/sbin/nologin repomemo \
    && mkdir -p /var/lib/repomemo-previews /run/soffice \
    && chown repomemo:repomemo /var/lib/repomemo-previews /run/soffice
COPY --chmod=0755 docker/soffice-listener.sh /usr/local/bin/repomemo-soffice-listener
COPY --chmod=0755 docker/soffice-run.sh /usr/local/bin/repomemo-soffice-run
USER repomemo
ENV HOME=/tmp
# Labels, last so that a new commit does not rebuild what is above (V0.4.9).
ARG REPOMEMO_SOURCE_URL=https://github.com/winksen/RepoMemo
ARG REPOMEMO_BUILD_COMMIT=unknown
ARG REPOMEMO_BUILD_DATE=unknown
ARG REPOMEMO_IMAGE_TAG=unknown
LABEL org.opencontainers.image.title="repomemo-converter" \
      org.opencontainers.image.description="RepoMemo converter: LibreOffice for layout-accurate previews, with no network" \
      org.opencontainers.image.source="${REPOMEMO_SOURCE_URL}" \
      org.opencontainers.image.licenses="MIT" \
      org.opencontainers.image.version="${REPOMEMO_IMAGE_TAG}" \
      org.opencontainers.image.revision="${REPOMEMO_BUILD_COMMIT}" \
      org.opencontainers.image.created="${REPOMEMO_BUILD_DATE}"
ENTRYPOINT ["repomemo-soffice-listener"]

# ---------------------------------------------------------------------------
# Caddy, built with the Go and the libraries that fix what the image scan finds in its own release (V0.15.19).
# shortcut: only while Caddy 2.11.9 is the newest release; when a later one scans clean, take this stage and its two COPYs out.
FROM golang:1.27.5-alpine@sha256:8a75a689dd0c842764e6df05ff6d8a06fd2c2824f3668352f747bef28e6b39fa AS caddy
ENV CGO_ENABLED=0 GOTOOLCHAIN=local
RUN go install github.com/caddyserver/xcaddy/cmd/xcaddy@v0.4.7 \
    && xcaddy build v2.11.9 --output /caddy \
        --replace golang.org/x/net=golang.org/x/net@v0.64.0 \
        --replace github.com/klauspost/compress=github.com/klauspost/compress@v1.20.2 \
    && /caddy version

# ---------------------------------------------------------------------------
# The edge (V0.4.18): TLS and nothing else, optional, in front of the web image. Caddy gets a certificate for a
# public name, makes its own for localhost, or uses the ones mounted at /certs (docker/edge-entrypoint.sh).
FROM caddy:2-alpine@sha256:003a97808e781aa9f7e75cc2f43d34d461099031faf5e20faefb9f61126836f0 AS edge
RUN apk upgrade --no-cache
COPY --from=caddy /caddy /usr/bin/caddy
COPY docker/Caddyfile.edge /etc/caddy/Caddyfile
COPY --chmod=0755 docker/edge-entrypoint.sh /usr/local/bin/repomemo-edge-entrypoint
EXPOSE 80 443 443/udp
# Labels, last so that a new commit does not rebuild what is above (V0.4.9).
ARG REPOMEMO_SOURCE_URL=https://github.com/winksen/RepoMemo
ARG REPOMEMO_BUILD_COMMIT=unknown
ARG REPOMEMO_BUILD_DATE=unknown
ARG REPOMEMO_IMAGE_TAG=unknown
LABEL org.opencontainers.image.title="repomemo-edge" \
      org.opencontainers.image.description="RepoMemo edge: TLS in front of the web image, with automatic or supplied certificates" \
      org.opencontainers.image.source="${REPOMEMO_SOURCE_URL}" \
      org.opencontainers.image.licenses="MIT" \
      org.opencontainers.image.version="${REPOMEMO_IMAGE_TAG}" \
      org.opencontainers.image.revision="${REPOMEMO_BUILD_COMMIT}" \
      org.opencontainers.image.created="${REPOMEMO_BUILD_DATE}"
ENTRYPOINT ["repomemo-edge-entrypoint"]

# ---------------------------------------------------------------------------
# The web client on its own (V0.4.15): the built app behind a small static server, over plain HTTP on 8080, with
# no API and no TLS. A front door brings the certificate; REPOMEMO_WEB_API_URL and REPOMEMO_PRODUCT_NAME say
# what the app is told when it starts (/config.json). The Caddy copied in has no file capability, so the image also
# runs with every capability dropped.
FROM caddy:2-alpine@sha256:003a97808e781aa9f7e75cc2f43d34d461099031faf5e20faefb9f61126836f0 AS webapp
RUN apk upgrade --no-cache \
    && adduser -S -D -H -u 10001 -h /nonexistent repomemo
COPY --from=caddy /caddy /usr/bin/caddy
COPY --from=web /build/apps/desktop/dist /srv/web
COPY deny.toml THIRD_PARTY_NOTICES.m[d] /usr/share/doc/repomemo/
COPY docker/Caddyfile.web /etc/caddy/Caddyfile
COPY --chmod=0755 docker/web-entrypoint.sh /usr/local/bin/repomemo-web-entrypoint
# The policy is the build's, with the API's origin added to connect-src when the container starts
# (REPOMEMO_WEB_API_ORIGIN, worked out by the entrypoint from REPOMEMO_WEB_API_URL). The build's own copy of the
# policy in the page is taken out: a policy in the page could only ever narrow the one the header sends.
RUN sed -i '/http-equiv="Content-Security-Policy"/d' /srv/web/index.html \
    && printf 'header ?Content-Security-Policy "%s"\n' "$(sed "s/connect-src 'self'/connect-src 'self' {\$REPOMEMO_WEB_API_ORIGIN:}/" /srv/web/content-security-policy.txt)" > /etc/caddy/csp.caddy
ENV XDG_DATA_HOME=/tmp XDG_CONFIG_HOME=/tmp
USER 10001
EXPOSE 8080
HEALTHCHECK --interval=15s --timeout=5s --start-period=5s --retries=3 \
    CMD ["wget", "--quiet", "--output-document=/dev/null", "http://127.0.0.1:8080/healthz"]
ENTRYPOINT ["repomemo-web-entrypoint"]
# Labels, last so that a new commit does not rebuild what is above (V0.4.9).
ARG REPOMEMO_SOURCE_URL=https://github.com/winksen/RepoMemo
ARG REPOMEMO_BUILD_COMMIT=unknown
ARG REPOMEMO_BUILD_DATE=unknown
ARG REPOMEMO_IMAGE_TAG=unknown
LABEL org.opencontainers.image.title="repomemo-web" \
      org.opencontainers.image.description="RepoMemo web client: the built app over plain HTTP, with no API behind it" \
      org.opencontainers.image.source="${REPOMEMO_SOURCE_URL}" \
      org.opencontainers.image.licenses="MIT" \
      org.opencontainers.image.version="${REPOMEMO_IMAGE_TAG}" \
      org.opencontainers.image.revision="${REPOMEMO_BUILD_COMMIT}" \
      org.opencontainers.image.created="${REPOMEMO_BUILD_DATE}"
