# ---------- Build: corre NATIVO en tu PC, genera binario ARM64 ----------
FROM --platform=$BUILDPLATFORM rust:1-bookworm AS builder

RUN apt-get update \
    && apt-get install -y --no-install-recommends gcc-aarch64-linux-gnu libc6-dev-arm64-cross \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add aarch64-unknown-linux-gnu

ENV CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
    CC_aarch64_unknown_linux_gnu=aarch64-linux-gnu-gcc

WORKDIR /app

# Cache de dependencias
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs \
    && cargo build --release --target aarch64-unknown-linux-gnu \
    && rm -rf src

# Código real
COPY src ./src
COPY migrations ./migrations
RUN touch src/main.rs && cargo build --release --target aarch64-unknown-linux-gnu

# ---------- Runtime ----------
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=builder /app/target/aarch64-unknown-linux-gnu/release/efemeride_api /usr/local/bin/efemeride_api
EXPOSE 8083
CMD ["/usr/local/bin/efemeride_api"]