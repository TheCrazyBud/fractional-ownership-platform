# Multi-stage build for Rust backend
FROM rustlang/rust:nightly-slim as builder

# Install dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libpq-dev \
    && rm -rf /var/lib/apt/lists/*

# Create app directory
WORKDIR /app

# Copy workspace files
COPY Cargo.toml Cargo.lock ./
COPY backend ./backend
COPY programs ./programs

# Build the backend
WORKDIR /app/backend
# Use sqlx offline mode with the prepared query metadata
ENV SQLX_OFFLINE=true
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    libpq5 \
    && rm -rf /var/lib/apt/lists/*

# Create app user
RUN useradd -m -u 1000 app

# Copy binary from builder
COPY --from=builder /app/target/release/backend /usr/local/bin/backend

# Set ownership
RUN chown app:app /usr/local/bin/backend

# Switch to app user
USER app

# Expose port
EXPOSE 8080

# Run the application
CMD ["backend"]
