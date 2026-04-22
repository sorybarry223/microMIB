# microMIB: Vite + Rust + net-snmp in one image
# Build from repo root:  docker build -t micromib .

# --- Frontend (Vite) ---
FROM node:20-bookworm-slim AS web
WORKDIR /src
COPY frontend/package.json ./
RUN npm install --no-audit
COPY frontend/ ./
RUN npm run build

# --- Backend (Rust) ---
FROM rust:1.84-bookworm AS rust
WORKDIR /w
COPY backend/Cargo.toml backend/Cargo.lock* ./
# Full source
COPY backend/ ./
RUN cargo build --release

# --- Runtime ---
FROM debian:bookworm-slim
# `snmp` provides snmpwalk/snmptranslate. MIB packs differ by image; mount host `~/.snmp/mibs` if needed.
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
       ca-certificates \
       snmp \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
ENV HOST=0.0.0.0
ENV PORT=8080
ENV STATIC_DIR=/app/static
ENV RUST_LOG=info

COPY --from=rust /w/target/release/micromib /app/micromib
COPY --from=web /src/dist /app/static

EXPOSE 8080
RUN chown -R nobody:nogroup /app
USER nobody

ENTRYPOINT ["/app/micromib"]
