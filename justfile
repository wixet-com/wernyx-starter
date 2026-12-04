# Checks for the example application. `just` without arguments lists the recipes.
#
# Requires wx-api cloned at ../wx-api, cargo-hack and cargo-deny (`cargo install --locked
# cargo-hack cargo-deny`), and Docker for `test-postgres`. The library's checks are in its own justfile.

set shell := ["bash", "-euo", "pipefail", "-c"]

# MSRV declared in Cargo.toml.
msrv := `sed -n 's/^rust-version = "\(.*\)"$/\1/p' Cargo.toml`

default:
    @just --list

# Enables the versioned hooks in .githooks (once per clone).
hooks:
    git config core.hooksPath .githooks

# Checks the authorship policy (CONTRIBUTING.md) on the commits of the current branch.
authorship:
    #!/usr/bin/env bash
    set -euo pipefail
    message=$(mktemp)
    trap 'rm -f "$message"' EXIT
    for commit in $(git rev-list HEAD); do
        git log -1 --format=%B "$commit" > "$message"
        AUTHOR_IDENT=$(git log -1 --format='%an <%ae>' "$commit") \
        COMMITTER_IDENT=$(git log -1 --format='%cn <%ce>' "$commit") \
            .githooks/commit-msg "$message" || { echo "in commit $commit" >&2; exit 1; }
    done
    echo "Authorship policy: $(git rev-list --count HEAD) commits OK."

# Formatting, clippy (with and without features), and tests without PostgreSQL.
check:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --all-features -- -D warnings
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace --all-features

# Tests with the `rust-version` toolchain.
msrv:
    rustup toolchain install {{msrv}} --profile minimal
    cargo +{{msrv}} test --workspace --all-features

# Clippy on each application feature.
features:
    cargo hack clippy -p wx-api-example --each-feature --exclude-features default --all-targets -- -D warnings

# Dependency advisories (RustSec) and licenses, with deny.toml.
deny:
    cargo deny --all-features check advisories licenses

# pg-schema-diff and cornucopia are looked up in PATH or in PG_SCHEMA_DIFF / CORNUCOPIA.
# Ignored tests against a disposable PostgreSQL 18 in Docker, removed when finished.
test-postgres port="55418":
    #!/usr/bin/env bash
    set -euo pipefail
    name="wx-api-example-pg18-$$"
    docker run -d --rm --name "$name" -e POSTGRES_PASSWORD=postgres -p "{{port}}:5432" postgres:18 > /dev/null
    trap 'docker stop "$name" > /dev/null' EXIT
    # The image starts a temporary server for initdb: wait for the second "ready".
    for _ in $(seq 60); do
        ready=$(docker logs "$name" 2>&1 | grep -c 'ready to accept connections' || true)
        [ "$ready" -ge 2 ] && break
        sleep 1
    done
    [ "$ready" -ge 2 ] || { echo "PostgreSQL did not start within 60 s"; exit 1; }
    TEST_DATABASE_URL="postgres://postgres:postgres@localhost:{{port}}/postgres" \
        cargo test --workspace --all-features -- --ignored
