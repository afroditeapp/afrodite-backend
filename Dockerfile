FROM rust:slim AS toolchain
RUN apt-get update && \
 apt-get install -y git build-essential pkg-config libsqlite3-dev libpq-dev && \
 rm -rf /var/lib/apt/lists/*
WORKDIR /usr/src/afrodite-backend
COPY rust-toolchain.toml .
RUN rustup toolchain install

FROM toolchain AS development
RUN --mount=type=cache,id=afrodite-backend-cargo-registry,target=/usr/local/cargo/registry \
 cargo install --locked --version 2.8.0 watchexec-cli
ENV CARGO_HOME=/cache/cargo \
    CARGO_TARGET_DIR=/cache/target \
    VERGEN_DEFAULT_ON_ERROR=true
ENTRYPOINT ["watchexec", "--restart", "--shell=none", \
            "--watch", "crates", "--watch", "migrations", \
            "--watch", "Cargo.toml", "--watch", "Cargo.lock", "--"]
CMD ["cargo", "run", "--locked", "--bin", "afrodite-backend", "--", \
     "server", "--config-dir", "/config", "--data-dir", "/data"]

FROM toolchain AS builder
COPY . .
# Source timestamps from another worktree can predate the cached workspace artifacts.
RUN --mount=type=cache,id=afrodite-backend-cargo-registry,target=/usr/local/cargo/registry \
 --mount=type=cache,id=afrodite-backend-cargo-git,target=/usr/local/cargo/git \
 --mount=type=cache,id=afrodite-backend-target,target=/usr/src/afrodite-backend/target,sharing=locked \
 cargo clean --release --locked --workspace && \
 VERGEN_DEFAULT_ON_ERROR=true cargo build --release --locked --bin afrodite-backend && \
 cp target/release/afrodite-backend /usr/local/bin/

FROM debian:stable-slim
RUN apt-get update && \
 apt-get upgrade -y && \
 apt-get install -y ca-certificates libpq5 && \
 rm -rf /var/lib/apt/lists/*
COPY --from=builder /usr/local/bin/afrodite-backend /usr/local/bin/afrodite-backend
ENTRYPOINT ["/usr/local/bin/afrodite-backend"]
