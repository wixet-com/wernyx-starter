FROM golang:1.27-bookworm AS go-tools
RUN CGO_ENABLED=0 GOBIN=/out go install github.com/stripe/pg-schema-diff/cmd/pg-schema-diff@v1.0.9

FROM node:24.18.0-bookworm-slim AS node

FROM rust:1.100.1-slim-bookworm
COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules/npm /usr/local/lib/node_modules/npm
COPY --from=go-tools /out/pg-schema-diff /usr/local/bin/pg-schema-diff
ENV PLAYWRIGHT_BROWSERS_PATH=/ms-playwright
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
    && apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates git pkg-config libssl-dev postgresql-client \
    && npm install --global pnpm@11.10.0 @fission-ai/openspec@1.14.0 @playwright/test@1.65.1 \
    && playwright install --with-deps chromium \
    && chmod -R a+rX /ms-playwright \
    && rm -rf /var/lib/apt/lists/* \
    && cargo install cornucopia --version 1.0.1 --locked --root /usr/local
RUN apt-get update \
    && apt-get install -y --no-install-recommends build-essential cmake \
    && rm -rf /var/lib/apt/lists/* \
    && rustup component add clippy rustfmt
WORKDIR /workspace
