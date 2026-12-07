# Local synthetic development only. This is not a production image.
# Official multi-architecture image; no forced amd64 emulation.
FROM rust:1-bookworm
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates build-essential cmake clang pkg-config libssl-dev python3 \
    && rm -rf /var/lib/apt/lists/* \
    && rustup component add rustfmt clippy \
    && useradd --create-home --uid 10001 --shell /bin/bash zalo \
    && mkdir -p /workspace \
    && chown -R zalo:zalo /workspace /usr/local/cargo
WORKDIR /workspace
ENV HOME=/home/zalo
COPY --chown=zalo:zalo . .
USER zalo
# Bootstrap resolution is for isolated debug only. Preserve any supplied lockfile.
RUN if [ ! -f Cargo.lock ]; then \
      echo "WARNING: generating unreviewed local debug lockfile" >&2; \
      cargo generate-lockfile; \
    fi && cargo fetch --locked
RUN cargo build --workspace --locked
ENV CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
CMD ["bash", "scripts/check.sh"]
