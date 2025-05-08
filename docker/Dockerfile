#docker build --platform linux/arm64 --no-cache -t kore-sink:arm64 --target arm64 -f ./docker/Dockerfile .
#docker build --platform linux/amd64 --no-cache -t kore-sink:amd64 --target amd64 -f ./docker/Dockerfile .

# Etapa de compilación para AMD64
FROM rust:1.85-slim-bullseye AS builder-amd64
RUN apt-get update && apt-get install --no-install-recommends -y pkg-config libssl-dev \
 && apt-get clean \
 && rm -rf /var/lib/apt/lists/*
RUN rustup target add x86_64-unknown-linux-gnu

# Argumento de construcción para features
ARG FEATURES=""
ENV CARGO_FEATURES=$FEATURES

COPY ./src ./src
COPY ./Cargo.toml ./Cargo.toml

RUN cargo build --target x86_64-unknown-linux-gnu --release

# Etapa de compilación para ARM64
FROM rust:1.85-slim-bullseye AS builder-arm64
RUN apt-get update && apt-get install --no-install-recommends -y pkg-config libssl-dev \
 && apt-get clean \
 && rm -rf /var/lib/apt/lists/*
RUN rustup target add aarch64-unknown-linux-gnu

# Argumento de construcción para features
ARG FEATURES=""
ENV CARGO_FEATURES=$FEATURES

COPY ./src ./src
COPY ./Cargo.toml ./Cargo.toml

RUN cargo build --target aarch64-unknown-linux-gnu --release

# Imagen final para AMD64
FROM ubuntu:22.04 AS amd64
RUN apt-get update
COPY --from=builder-amd64 ./target/x86_64-unknown-linux-gnu/release/kore-sink /usr/local/bin/kore-sink

CMD ["kore-sink"]

# Imagen final para ARM64
FROM ubuntu:22.04 AS arm64
RUN apt-get update
COPY --from=builder-arm64 ./target/aarch64-unknown-linux-gnu/release/kore-sink /usr/local/bin/kore-sink

CMD ["kore-sink"]