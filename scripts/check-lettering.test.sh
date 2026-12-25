#!/usr/bin/env bash
# The lettering check passes files that keep to the table and those it waits for, and fails on
# a number in place of a height and on a file that no longer has to be waited for.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(mktemp -d)"
trap 'rm -rf "$root"' EXIT

# Runs the check on one file of the given text, waiting for the files named.
run() {
    printf '%s\n' "$1" >"$root/page.rs"
    LETTERING_WAITING="$2" bash "$here/check-lettering.sh" "$root" >/dev/null 2>&1
}

fail() {
    echo "check-lettering.test: $1" >&2
    exit 1
}

run 'bold(PageCaps::ROW, Theme::WHITE)' '' || fail "a height of the table is refused"
run 'bold(13.0, Theme::WHITE)' 'page.rs' || fail "a file that is waited for is refused"
if run 'bold(13.0, Theme::WHITE)' ''; then fail "a number passes"; fi
if run 'ButtonLook::default().sized(11.0)' ''; then fail "a number for a button passes"; fi
if run 'bold(PageCaps::ROW, Theme::WHITE)' 'page.rs'; then fail "a file nobody waits for passes"; fi
echo "check-lettering.test: ok"
