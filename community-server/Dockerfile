# Build from the repository root (the server uses the course-model, community-proto, kids-pack,
# light-plugins, midi-file and platform crates of this workspace):
#   docker build -f community-server/Dockerfile -t community-server .
# With the browser version of the game served on the same address (a much longer build; needs
# BuildKit, the default of current Docker):
#   docker build -f community-server/Dockerfile --build-arg WEB=page -t community-server .
ARG WEB=none

FROM rust:slim AS build
WORKDIR /src
# The whole workspace is copied: cargo needs every member's manifest to resolve it.
COPY . .
RUN cargo build --release -p community-server

FROM debian:stable-slim AS server
RUN useradd --system --create-home --home-dir /data community \
    && mkdir -p /data && chown community /data
COPY --from=build /src/target/release/community-server /usr/local/bin/community-server
USER community
ENV COMMUNITY_BIND=0.0.0.0:8080 COMMUNITY_DATA_DIR=/data
VOLUME /data
EXPOSE 8080
ENTRYPOINT ["community-server"]
CMD ["serve"]

# The browser version of the game. Only built for WEB=page.
FROM rust:slim AS page-build
# SQLite is compiled to wasm with clang.
RUN apt-get update && apt-get install -y --no-install-recommends clang llvm \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY . .
RUN rustup target add wasm32-unknown-unknown && cargo run --release -p web-tool -- --build

FROM server AS with-none

FROM server AS with-page
COPY --from=page-build /src/target/web /usr/local/share/sonicthesia/web
ENV COMMUNITY_WEB_ROOT=/usr/local/share/sonicthesia/web

FROM with-${WEB}
