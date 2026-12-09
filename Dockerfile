# syntax=docker/dockerfile:1
# The pintaildb-server image: PintailDB over the Postgres wire protocol. Build it from the repository root:
#
#   docker build -t pintaildb-server .
#
# (add --build-arg JOBS=2 to compile on fewer cores) and see crates/pintaildb-server/docker/README.md for running it.

FROM rust:1.95-slim-trixie AS build
# the compile jobs: all cores when empty
ARG JOBS=
# The binary's debug information: none by default, which keeps a panic's function names but not its file lines.
# --build-arg DEBUG=line-tables-only keeps the lines too, as `cargo build --release` does, for some 300 MB more.
ARG DEBUG=none
WORKDIR /src
COPY . .
# the caches keep the crates downloaded and the build between image builds
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    CARGO_PROFILE_RELEASE_DEBUG=$DEBUG \
    CARGO_PROFILE_RELEASE_STRIP=$([ "$DEBUG" = none ] && echo debuginfo || echo none) \
    cargo build --release --locked -p pintaildb-server ${JOBS:+-j $JOBS} \
 && cp target/release/pintaildb-server /usr/local/bin/pintaildb-server

FROM debian:13-slim
RUN useradd --system --uid 10001 --user-group --home-dir /var/lib/pintaildb pintaildb \
 && mkdir -p /var/lib/pintaildb /var/backups/pintaildb /etc/pintaildb/tls \
 && chown pintaildb:pintaildb /var/lib/pintaildb /var/backups/pintaildb
COPY --from=build /usr/local/bin/pintaildb-server /usr/local/bin/pintaildb-server
COPY crates/pintaildb-server/docker/pintaildb-server.toml /etc/pintaildb/pintaildb-server.example.toml
USER pintaildb
WORKDIR /var/lib/pintaildb
VOLUME /var/lib/pintaildb
# Postgres clients, /healthz, /readyz and /metrics, and Arrow Flight SQL when [flight] is on
EXPOSE 5432 9187 31337
HEALTHCHECK --interval=10s --timeout=5s --start-period=10s --retries=3 \
    CMD ["pintaildb-server", "healthcheck", "--config", "/etc/pintaildb/pintaildb-server.toml"]
# what `docker stop` sends: the server stops taking clients, gives sessions shutdown_grace_ms, then checkpoints
STOPSIGNAL SIGTERM
ENTRYPOINT ["pintaildb-server"]
CMD ["serve", "--config", "/etc/pintaildb/pintaildb-server.toml"]
