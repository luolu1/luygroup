FROM rust:1.100 AS builder
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main(){}" > src/main.rs && cargo build --release && rm -rf src
COPY src ./src
COPY templates ./templates
COPY static ./static
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /build/target/release/groupguard /app/groupguard
COPY --from=builder /build/templates /app/templates
COPY --from=builder /build/static /app/static
ENV GROUPGUARD_CONFIG=/app/config.json
EXPOSE 8090
CMD ["/app/groupguard"]
