#!/usr/bin/env bash
# The boundary check passes a clean tree, and fails on a forbidden crate and on a tree it cannot
# read. A stand-in for cargo prints what each case needs.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
bin="$(mktemp -d)"
trap 'rm -rf "$bin"' EXIT

# Runs the check with a cargo of the given body; $crate in it is the crate that is asked for.
run() {
    printf '#!/usr/bin/env bash\nwhile [ "$1" != -p ]; do shift; done\ncrate="$2"\n%s\n' "$1" >"$bin/cargo"
    chmod +x "$bin/cargo"
    PATH="$bin:$PATH" bash "$here/check-boundaries.sh" >/dev/null 2>&1
}

fail() {
    echo "check-boundaries.test: $1" >&2
    exit 1
}

run 'echo "$crate v0.1.0"; echo "libm v0.2.0"' || fail "a clean tree is refused"
if run 'echo "$crate v0.1.0"; echo "wgpu v1.0.0"'; then fail "a forbidden crate passes"; fi
if run 'exit 101'; then fail "a tree that cannot be read passes"; fi
if run 'true'; then fail "an empty tree passes"; fi
echo "check-boundaries.test: ok"
