# Comprobaciones de la aplicación de ejemplo. `just` sin argumentos lista las recetas.
#
# Necesita wx-api clonado en ../wx-api, cargo-hack (`cargo install --locked cargo-hack`) y
# Docker para `test-postgres`. Las comprobaciones de la biblioteca están en su justfile.

set shell := ["bash", "-euo", "pipefail", "-c"]

default:
    @just --list

# Activa los hooks versionados de .githooks (una vez por clon).
hooks:
    git config core.hooksPath .githooks

# Comprueba la política de autoría (CONTRIBUTING.md) en los commits de la rama actual.
authorship:
    #!/usr/bin/env bash
    set -euo pipefail
    message=$(mktemp)
    trap 'rm -f "$message"' EXIT
    for commit in $(git rev-list HEAD); do
        git log -1 --format=%B "$commit" > "$message"
        AUTHOR_IDENT=$(git log -1 --format='%an <%ae>' "$commit") \
        COMMITTER_IDENT=$(git log -1 --format='%cn <%ce>' "$commit") \
            .githooks/commit-msg "$message" || { echo "en el commit $commit" >&2; exit 1; }
    done
    echo "Política de autoría: $(git rev-list --count HEAD) commits correctos."

# Formato, clippy (con y sin features) y pruebas sin PostgreSQL.
check:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --all-features -- -D warnings
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace --all-features

# Clippy en cada feature de la aplicación.
features:
    cargo hack clippy -p wx-api-example --each-feature --exclude-features default --all-targets -- -D warnings

# pg-schema-diff y cornucopia se buscan en PATH o en PG_SCHEMA_DIFF / CORNUCOPIA.
# Pruebas ignoradas contra un PostgreSQL 18 desechable en Docker, que se borra al terminar.
test-postgres port="55418":
    #!/usr/bin/env bash
    set -euo pipefail
    name="wx-api-example-pg18-$$"
    docker run -d --rm --name "$name" -e POSTGRES_PASSWORD=postgres -p "{{port}}:5432" postgres:18 > /dev/null
    trap 'docker stop "$name" > /dev/null' EXIT
    # La imagen arranca un servidor temporal para initdb: esperar al segundo «ready».
    for _ in $(seq 60); do
        ready=$(docker logs "$name" 2>&1 | grep -c 'ready to accept connections' || true)
        [ "$ready" -ge 2 ] && break
        sleep 1
    done
    [ "$ready" -ge 2 ] || { echo "PostgreSQL no arrancó en 60 s"; exit 1; }
    TEST_DATABASE_URL="postgres://postgres:postgres@localhost:{{port}}/postgres" \
        cargo test --workspace --all-features -- --ignored
