# Anneal verification runner: the pinned alpha toolchain is published for
# x86-64 Linux with glibc only, so verification happens in this image.
#
# `cargo anneal setup` downloads the versioned omnibus archive at build time so
# later verify runs need no network access.
FROM --platform=linux/amd64 ubuntu:24.04

ARG CARGO_ANNEAL_VERSION=0.2.0-alpha.18
ENV DEBIAN_FRONTEND=noninteractive \
    CARGO_HOME=/root/.cargo \
    RUSTUP_HOME=/root/.rustup \
    PATH=/root/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin

RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      build-essential ca-certificates curl git pkg-config \
 && rm -rf /var/lib/apt/lists/*

RUN curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable \
 && cargo install --locked cargo-anneal --version "${CARGO_ANNEAL_VERSION}" \
 && cargo anneal setup \
 && cargo anneal --version

WORKDIR /work
ENTRYPOINT ["cargo", "anneal"]
