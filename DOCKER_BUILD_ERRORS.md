# Docker Build Errors - Multi-Instance Backend

## Issue Summary

The Docker build for the multi-instance backend is failing with **22 compilation errors** and **108 warnings** in the Rust backend code.

## Error Details

### Build Failure
```
error: could not compile `backend` (lib) due to 22 previous errors; 108 warnings emitted
Service 'backend-1' failed to build: Build failed
```

### Warnings (Sample)
The build shows numerous unused variable warnings in:
- `backend/src/services/damage_reporting.rs`
- `backend/src/services/liability_scoring.rs`
- `backend/src/services/boi_reporting.rs`
- `backend/src/services/sar_filing.rs`
- `backend/src/services/disclosure.rs`
- `backend/src/services/disclosure_templates.rs`
- `backend/src/services/blue_sky_compliance.rs`

## Root Cause

The Dockerfile attempts to build the backend with a workaround for sqlx offline mode:
```dockerfile
RUN if [ ! -f ../target/release/backend ]; then \
    echo "Building without sqlx verification..."; \
    find . -name "*.rs" -type f -exec sed -i 's/sqlx::query_as!/sqlx::query_as_unchecked!/g' {} \; && \
    find . -name "*.rs" -type f -exec sed -i 's/sqlx::query!/sqlx::query_unchecked!/g' {} \; && \
    cargo build --release; \
    fi
```

However, the backend code has compilation errors that prevent the build from completing.

## Solutions

### Option 1: Fix Compilation Errors First (Recommended)
Before attempting Docker build, fix the 22 compilation errors in the backend:

```powershell
# Check for errors locally
cd backend
cargo check 2>&1 | Select-String "error\["
```

### Option 2: Use Pre-Built Binary
If you have a working backend binary already compiled:

1. Build locally first:
```powershell
cd backend
cargo build --release
```

2. Then build Docker images (they'll use the existing binary)

### Option 3: Simplified Dockerfile
Create a simpler Dockerfile that doesn't try to modify source files:

```dockerfile
FROM rustlang/rust:nightly-slim as builder

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libpq-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY backend ./backend
COPY programs ./programs

WORKDIR /app/backend

# Set sqlx to offline mode
ENV SQLX_OFFLINE=true

RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y \
    libpq5 \
    libssl3 \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/backend /app/backend

EXPOSE 8080
CMD ["/app/backend"]
```

## Immediate Next Steps

1. **Stop the current build**:
```powershell
wsl bash -c "cd '/mnt/d/Fractional Ownership' && docker-compose -f docker-compose.scaled.yml down"
```

2. **Check compilation errors**:
```powershell
# In WSL or locally
cd backend
cargo check 2>&1 | grep "error\[E"
```

3. **Fix the errors** before attempting Docker build again

4. **Alternative**: Use single-instance testing while fixing Docker build:
```powershell
# If backend compiles locally
cd backend
cargo run --release
```

Then test with:
```powershell
.\quick-test-services.ps1
```

## Status

- ❌ Docker multi-instance build: **FAILED** (22 compilation errors)
- ⚠️  Backend code: **NEEDS FIXES**
- ✅ Test scripts: **READY**
- ✅ Infrastructure services (postgres, redis, rabbitmq): **STARTED** (but exited)

## Recommendation

Focus on fixing the 22 compilation errors in the backend code first. Once the backend compiles successfully with `cargo build --release`, the Docker build should work.

Would you like me to:
1. Investigate and fix the specific compilation errors?
2. Create a workaround Dockerfile?
3. Set up single-instance testing while we fix the multi-instance build?
