ARG NODE_IMAGE=node:22.23.1-bookworm-slim
ARG RUST_IMAGE=rust:bookworm

FROM ${NODE_IMAGE} AS node-toolchain

FROM ${RUST_IMAGE}

ARG TARGETARCH
ARG NIUPANEL_TARGET_ARCH

ENV DEBIAN_FRONTEND=noninteractive \
    COREPACK_NPM_REGISTRY=https://registry.npmmirror.com \
    PNPM_HOME=/workspace/.cache/pnpm \
    npm_config_cache=/workspace/.cache/npm \
    PATH=/workspace/.cache/pnpm:/usr/local/cargo/bin:/usr/local/node/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin

RUN set -eux; \
    apt-get update; \
    apt-get install -y --no-install-recommends \
        ca-certificates \
        curl \
        git \
        procps \
        python3 \
        python3-pip \
        libatomic1 \
        libstdc++6 \
        sqlite3; \
    rm -rf /var/lib/apt/lists/*

COPY --from=node-toolchain /usr/local/ /usr/local/

RUN rustup component add rustfmt clippy

RUN set -eux; \
    corepack enable pnpm; \
    corepack prepare pnpm@12.9.1 --activate; \
    test "$(node --version)" = "v22.23.1"; \
    test "$(pnpm --version)" = "12.9.1"

WORKDIR /workspace

CMD ["bash"]
