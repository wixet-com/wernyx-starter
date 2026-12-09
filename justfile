# Checks for the example application. `just` without arguments lists the recipes.
#
# Requires wx-api cloned at ../wx-api, cargo-hack and cargo-deny (`cargo install --locked
# cargo-hack cargo-deny`), Docker for `test-postgres` and `contract-compat`, and jq. The
# library's checks are in its own justfile.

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

# Breaking changes pass only with a major version bump in Cargo.toml (minor in 0.x), which the
# contract carries as `info.version`; see docs/api.md, «Compatibility».
# `--flatten-allof` compares each error body (`ApiErrorResponse` plus its `code` enum) as a whole.
# Breaking changes in contract/openapi.json since `base` (a git ref), with oasdiff in Docker.
contract-compat base="master":
    #!/usr/bin/env bash
    set -euo pipefail
    # The first push of a branch has no previous head: GitHub gives an all-zero hash.
    if [[ "{{base}}" =~ ^0+$ ]]; then
        echo "No previous commit to compare with: nothing to check"
        exit 0
    fi
    git rev-parse --verify --quiet "{{base}}^{commit}" > /dev/null \
        || { echo "{{base}} is not a commit of this repository" >&2; exit 1; }
    specs=$(mktemp -d)
    trap 'rm -rf "$specs"' EXIT
    if ! git show "{{base}}:contract/openapi.json" > "$specs/base.json" 2> /dev/null; then
        echo "{{base}} has no contract/openapi.json: nothing to compare."
        exit 0
    fi
    cp contract/openapi.json "$specs/current.json"
    echo "API $(jq -r .info.version "$specs/base.json") at {{base}} -> $(jq -r .info.version "$specs/current.json") here"
    docker run --rm -v "$specs:/specs:ro" \
        tufin/oasdiff:v1.39.0@sha256:004bef22058ace818b61f0eb2f05efb89fc6a3882f68bf4db0b6a86f40723fe0 \
        breaking /specs/base.json /specs/current.json --flatten-allof --fail-on MISSING-VERSION-BUMP \
        || { echo "Breaking changes need a new major version in Cargo.toml (minor in 0.x); then regenerate the contract." >&2; exit 1; }
