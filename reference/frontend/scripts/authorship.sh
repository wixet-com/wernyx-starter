#!/usr/bin/env bash
# Checks the authorship policy (CONTRIBUTING.md) on every commit of the current branch.
set -euo pipefail
if ! git rev-parse --verify -q HEAD > /dev/null; then
    echo "Authorship policy: no commits yet"
    exit 0
fi
message=$(mktemp)
trap 'rm -f "$message"' EXIT
for commit in $(git rev-list HEAD); do
    git log -1 --format=%B "$commit" > "$message"
    AUTHOR_IDENT=$(git log -1 --format='%an <%ae>' "$commit") \
    COMMITTER_IDENT=$(git log -1 --format='%cn <%ce>' "$commit") \
        "$(git rev-parse --show-toplevel)/.githooks/commit-msg" "$message" || { echo "in commit $commit" >&2; exit 1; }
done
echo "Authorship policy: $(git rev-list --count HEAD) commits OK"
