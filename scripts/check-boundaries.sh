#!/usr/bin/env bash
# The avionics stay independent of everything around them: the crates below may build on each
# other and on published libraries, never on the simulator, a window, a GPU, or the second deck,
# whose core comes under another licence. A tree that cannot be read counts as a failure: the
# check says "ok" only of what it has seen.
# Usage: scripts/check-boundaries.sh [repo-root]
set -euo pipefail
cd "${1:-$(dirname "$0")/..}"

outside='^(sim|flightdeck|navigate|aviate|pilotage|maplibre|wgpu|winit|tokio|fg1000|jsbsim|world|flightbag|indicate)'
failures=0
check() {
    local crate="$1" allowed="$2" tree found
    if ! tree="$(cargo tree --locked -p "$crate" -e normal --prefix none --format '{p}')" ||
        ! grep -q "^$crate v" <<<"$tree"; then
        echo "check-boundaries: what $crate depends on cannot be read" >&2
        failures=$((failures + 1))
        return
    fi
    found="$(cut -d' ' -f1 <<<"$tree" | sort -u | { grep -E "$outside" || true; } |
        { grep -vxE "$crate|$allowed" || true; })"
    if [ -n "$found" ]; then
        echo "check-boundaries: $crate depends on" $found >&2
        failures=$((failures + 1))
    fi
}

scenes='indicate-.*'
check sim3x-avionics none
check sim3x-lines none
check sim3x-sound sim3x-avionics
check sim3x-transponder sim3x-lines
check sim-glass "$scenes"
check sim3x "sim3x-avionics|sim-glass|$scenes"
check sim-glass-link none

# Unsafe code is for one crate alone, the plugin that X-Plane loads: every other takes the lints
# of the workspace, which forbid it, and none depends on the plugin.
plugin=sim3x-xplane-plugin
if ! grep -qx 'unsafe_code = "forbid"' Cargo.toml; then
    echo "check-boundaries: the workspace does not forbid unsafe code" >&2
    failures=$((failures + 1))
fi
manifests=0
for manifest in crates/*/Cargo.toml adapters/*/Cargo.toml apps/*/Cargo.toml; do
    [ -f "$manifest" ] || continue
    manifests=$((manifests + 1))
    [ "$manifest" != "apps/$plugin/Cargo.toml" ] || continue
    if ! awk '/^\[/ { lints = ($0 == "[lints]") } lints && /^workspace = true$/ { found = 1 } END { exit !found }' "$manifest"; then
        echo "check-boundaries: $manifest does not take the lints of the workspace" >&2
        failures=$((failures + 1))
    fi
    if grep -q "$plugin" "$manifest"; then
        echo "check-boundaries: $manifest depends on $plugin" >&2
        failures=$((failures + 1))
    fi
done
if [ "$manifests" -eq 0 ]; then
    echo "check-boundaries: there are no crates to read" >&2
    failures=$((failures + 1))
fi
if grep -q "^$plugin\b" Cargo.toml; then
    echo "check-boundaries: $plugin is offered to the other crates" >&2
    failures=$((failures + 1))
fi

[ "$failures" -eq 0 ] || exit 1
echo "check-boundaries: ok"
