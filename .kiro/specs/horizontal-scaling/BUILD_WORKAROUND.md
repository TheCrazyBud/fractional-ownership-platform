# Build Workaround for Horizontal Scaling

## Issue

The Docker build is failing because sqlx requires compile-time database access to verify queries, but the query metadata file (`.sqlx/query-metadata.json`) is empty.

## Quick Solution

Build the backend outside Docker first, then use the pre-built binary:

### Step 1: Build Backend in WSL

```bash
wsl bash -c "cd backend && DATABASE_URL=postgres://postgres:postgres@localhost:5432/co_ownership_marketplace cargo build --release"
```

This will take 20-30 minutes for the first build.

### Step 2: Update Dockerfile to Use Pre-built Binary

Replace the build stage with a simple copy:

```dockerfile
# Runtime stage only
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    libpq5 \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Create app user
RUN useradd -m -u 1000 app

# Copy pre-built binary
COPY target/release/backend /usr/local/bin/backend

# Set ownership
RUN chown app:app /usr/local/bin/backend

# Switch to app user
USER app

# Expose port
EXPOSE 8080

# Run the application
CMD ["backend"]
```

### Step 3: Start Platform

```bash
wsl bash ./start-platform-scaled.sh
```

## Alternative: Generate SQLx Metadata

If you want proper Docker builds:

1. Start PostgreSQL:
```bash
wsl docker-compose -f docker-compose.scaled.yml up -d postgres
```

2. Run migrations:
```bash
wsl bash -c "cd backend && DATABASE_URL=postgres://postgres:postgres@localhost:5432/co_ownership_marketplace sqlx database create"
wsl bash -c "cd backend && DATABASE_URL=postgres://postgres:postgres@localhost:5432/co_ownership_marketplace sqlx migrate run"
```

3. Generate metadata:
```bash
wsl bash -c "cd backend && DATABASE_URL=postgres://postgres:postgres@localhost:5432/co_ownership_marketplace cargo sqlx prepare"
```

4. Rebuild with offline mode:
```bash
wsl docker-compose -f docker-compose.scaled.yml build
```

## Current Status

The infrastructure (PostgreSQL, Redis, RabbitMQ) is running successfully. Only the backend build is failing due to sqlx compile-time verification.

Choose one of the solutions above to proceed.
