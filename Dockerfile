# ---- Build stage ----
ARG RUST_VERSION=1.86
FROM rust:${RUST_VERSION} as build
WORKDIR /app

# Copy manifests first for better caching
COPY Cargo.toml Cargo.lock ./
# Then the rest (including migrations/)
COPY . .

# Show versions for debugging
RUN rustc --version && cargo --version

# Respect your lockfile to avoid resolver drift
RUN cargo build --release --locked

# ---- Runtime stage ----
FROM debian:bookworm-slim
WORKDIR /app

COPY --from=build /app/target/release/string-analyzer-api /usr/local/bin/app
COPY --from=build /app/migrations /app/migrations

# SQLite writable dir (for Fly volume mounted at /data)
RUN mkdir -p /data && useradd -m appuser && chown -R appuser:appuser /data /app
USER appuser

ENV RUST_LOG=info
ENV PORT=8080
ENV DATABASE_URL=sqlite:///data/strings.db?mode=rwc

EXPOSE 8080
CMD ["/usr/local/bin/app"]
