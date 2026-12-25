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
    PATH="$bin:$PATH" bash "$here/check-boundaries.sh" "${2:-$here/..}" >/dev/null 2>&1
}

fail() {
    echo "check-boundaries.test: $1" >&2
    exit 1
}

run 'echo "$crate v0.1.0"; echo "libm v0.2.0"' || fail "a clean tree is refused"
if run 'echo "$crate v0.1.0"; echo "wgpu v1.0.0"'; then fail "a forbidden crate passes"; fi
if run 'exit 101'; then fail "a tree that cannot be read passes"; fi
if run 'true'; then fail "an empty tree passes"; fi
# The rule about unsafe code, on a small workspace of its own.
root="$bin/root"
mkdir -p "$root/crates/one" "$root/apps/sim3x-xplane-plugin"
lay() {
    printf '[workspace.lints.rust]\nunsafe_code = "forbid"\n' >"$root/Cargo.toml"
    printf '[lints]\nworkspace = true\n' >"$root/crates/one/Cargo.toml"
    printf '[lints.rust]\nunsafe_code = "deny"\n' >"$root/apps/sim3x-xplane-plugin/Cargo.toml"
}
clean='echo "$crate v0.1.0"'
lay
run "$clean" "$root" || fail "a workspace whose plugin alone allows unsafe code is refused"
printf '[lints.rust]\nunsafe_code = "allow"\n' >"$root/crates/one/Cargo.toml"
if run "$clean" "$root"; then fail "another crate may allow unsafe code"; fi
lay
printf '[package.metadata]\nworkspace = true\n' >"$root/crates/one/Cargo.toml"
if run "$clean" "$root"; then fail "a crate without the lints of the workspace passes"; fi
lay
printf '[dependencies]\nx = { path = "../../apps/sim3x-xplane-plugin" }\n' >>"$root/crates/one/Cargo.toml"
if run "$clean" "$root"; then fail "a crate may depend on the plugin"; fi
lay
printf '[workspace.lints.rust]\nunsafe_code = "deny"\n' >"$root/Cargo.toml"
if run "$clean" "$root"; then fail "the workspace need not forbid unsafe code"; fi
lay
printf '[workspace.dependencies]\nsim3x-xplane-plugin = { path = "x" }\n' >>"$root/Cargo.toml"
if run "$clean" "$root"; then fail "the plugin may be offered to other crates"; fi
echo "check-boundaries.test: ok"
