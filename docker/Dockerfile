# Location: arpadata/docker/Dockerfile

FROM rust:1.75 as builder

WORKDIR /app

# Copy manifests
COPY Cargo.toml Cargo.lock ./

# Copy source
COPY src ./src
COPY migrations ./migrations
COPY build.rs ./

# Build
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    python3 \
    python3-pip \
    nodejs \
    npm \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy binary
COPY --from=builder /app/target/release/arpadata .

# Copy templates and static
COPY templates ./templates
COPY static ./static

# Create directories
RUN mkdir -p data output logs

# Expose port
EXPOSE 5001

# Run
CMD ["./arpadata"]
