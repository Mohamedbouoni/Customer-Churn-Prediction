# Multi-stage build for Rust API - Use newer Rust version
FROM rust:1.83 as builder

WORKDIR /app

# Copy source code
COPY Cargo.toml ./
COPY src ./src

# Build the application
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

# Install OpenSSL and CA certificates
RUN apt-get update && \
    apt-get install -y ca-certificates libssl3 curl && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy binary from builder
COPY --from=builder /app/target/release/rust-api /app/rust-api

# Copy .env file
COPY .env .env

EXPOSE 3000

CMD ["./rust-api"]
