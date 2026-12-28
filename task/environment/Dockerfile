FROM rust:1.90-slim-bookworm

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        build-essential \
        ca-certificates \
        git \
        patch \
        python3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /workspace
COPY repo/ /workspace/

# Fetch the crates once at image build time; the agent / verifier run offline.
RUN cargo fetch --locked \
    && cargo build --offline \
    && git init -q \
    && git add -A \
    && git add -f Cargo.lock \
    && git -c user.email=task@example.invalid -c user.name=task commit -qm "tantivy 0.26.0-dev @ b86caee"

ENV CARGO_NET_OFFLINE=true
