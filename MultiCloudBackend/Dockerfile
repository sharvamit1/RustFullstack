# ==========================================
# Stage 1: Build/Compile the Application
# ==========================================
FROM rust:1.85-alpine AS builder

# Install system dependencies needed for compiling musl target safely
RUN apk add --no-cache musl-dev

WORKDIR /usr/src/multicloudbackend

# Copy the dependency manifests first (improves Docker layer caching)
COPY Cargo.toml ./

# Create a dummy source file to compile dependencies and cache them
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release
RUN rm -rf src

# Now copy your actual source code
COPY src ./src

# Build the production-ready optimized binary
# Using an explicit strip ensures the binary size remains drastically compressed
RUN cargo build --release && \
    strip target/release/multicloudbackend

# ==========================================
# Stage 2: Final Lightweight Runtime Image
# ==========================================
FROM alpine:3.21 AS runner

# Add standard security updates and CA certificates for secure cloud requests
RUN apk add --no-cache ca-certificates libgcc

WORKDIR /app

# Copy the compiled binary from the builder stage
COPY --from=builder /usr/src/multicloudbackend/target/release/multicloudbackend .

# Run the binary on container startup
CMD ["./multicloudbackend"]