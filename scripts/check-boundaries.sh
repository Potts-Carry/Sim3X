#!/usr/bin/env bash
# The avionics stay independent of everything around them: the crates below may build on each
# other and on published libraries, never on the simulator, a window, a GPU, or the second deck,
# whose core comes under another licence. A tree that cannot be read counts as a failure: the
# check says "ok" only of what it has seen.
set -euo pipefail
cd "$(dirname "$0")/.."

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
check sim3x-sound sim3x-avionics
check sim-glass "$scenes"
check sim3x "sim3x-avionics|sim-glass|$scenes"
check sim-glass-link none

[ "$failures" -eq 0 ] || exit 1
echo "check-boundaries: ok"
