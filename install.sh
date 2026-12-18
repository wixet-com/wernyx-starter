#!/bin/sh

if ! command -v bash >/dev/null 2>&1; then
    printf '%s\n' 'Bash is required to install and update Wernyx.' >&2
    exit 1
fi

# Read the full installer before passing it to Bash, including when invoked through a pipe.
installer=$(cat <<'WERNYX_INSTALLER'
set -euo pipefail

if [[ $# -eq 1 && ( "$1" == -h || "$1" == --help ) ]]; then
    printf '%s\n' 'Usage: sh install.sh' \
        'Install or update the shared Wernyx starter and the wernyx-new command for the current user.'
    exit 0
fi
if [[ $# -ne 0 ]]; then
    printf '%s\n' 'Usage: sh install.sh' >&2
    exit 2
fi

if ! command -v git >/dev/null; then
    printf '%s\n' 'Git is required to install and update Wernyx.' >&2
    exit 1
fi

remote=https://github.com/wixet-com/wernyx-starter.git
libraries="${XDG_DATA_HOME:-$HOME/.local/share}/wernyx/libraries"
starter="$libraries/wernyx-starter"
bin="${WERNYX_BIN_DIR:-$HOME/.local/bin}"
launcher="$bin/wernyx-new"
launcher_marker='# Wernyx installer launcher'

mkdir -p -- "$libraries" "$bin"
lock="$libraries/.install-lock"
if ! mkdir -- "$lock" 2>/dev/null; then
    printf 'An installation is already in progress, or its lock remains at %s.\n' "$lock" >&2
    exit 1
fi
new_launcher=
staging=
cleanup() {
    if [[ -n "$new_launcher" && -f "$new_launcher" ]]; then unlink "$new_launcher" || true; fi
    if [[ -n "$staging" ]]; then rmdir "$staging" || true; fi
    rmdir "$lock"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

if [[ -e "$launcher" || -L "$launcher" ]]; then
    if [[ -L "$launcher" || ! -f "$launcher" || "$(sed -n '2p' "$launcher")" != "$launcher_marker" ]]; then
        printf 'An existing command is using %s. Move it before installing Wernyx.\n' "$launcher" >&2
        exit 1
    fi
fi

if [[ -e "$starter" || -L "$starter" ]]; then
    if [[ -L "$starter" || ! -d "$starter/.git" ]] ||
        [[ "$(git -C "$starter" config --local --get remote.origin.url)" != "$remote" ]]; then
        printf 'The directory %s is already in use. Move it before installing Wernyx.\n' "$starter" >&2
        exit 1
    fi
    if [[ "$(git -C "$starter" symbolic-ref --quiet --short HEAD)" != main ||
        -n "$(git -C "$starter" status --porcelain)" ]]; then
        printf 'Switch %s to a clean main branch before updating Wernyx.\n' "$starter" >&2
        exit 1
    fi
    git -C "$starter" fetch --no-tags origin refs/heads/main:refs/remotes/origin/main
    if ! git -C "$starter" merge-base --is-ancestor HEAD origin/main; then
        printf 'The main branch in %s contains local history. Use the upstream main branch to update.\n' "$starter" >&2
        exit 1
    fi
    git -C "$starter" merge --ff-only origin/main
else
    staging=$(mktemp -d "$libraries/.install.XXXXXX")
    git clone --branch main --single-branch "$remote" "$staging/starter"
    mv -- "$staging/starter" "$starter"
fi

new_launcher=$(mktemp "$bin/.wernyx-new.XXXXXX")
{
    printf '%s\n' '#!/usr/bin/env bash' "$launcher_marker"
    printf 'starter=%q\n' "$starter"
    cat <<'SH'
set -euo pipefail
WERNYX_NEW_APP_PARENT="$PWD" exec "$starter/new-app" "$@"
SH
} > "$new_launcher"
chmod 755 "$new_launcher"
mv -f -- "$new_launcher" "$launcher"
new_launcher=

printf 'Wernyx starter %s is ready in %s.\n' "$(git -C "$starter" rev-parse --short HEAD)" "$starter"
printf 'Create a project with %s my-app.\n' "$launcher"
case ":$PATH:" in
    *":$bin:"*) ;;
    *) printf 'Add %s to your PATH to use wernyx-new by name.\n' "$bin" ;;
esac
WERNYX_INSTALLER
) || exit 1

exec bash -c "$installer" install.sh "$@"
