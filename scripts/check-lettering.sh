#!/usr/bin/env bash
# The display letters only with the heights of one table (crates/sim-glass/src/lettering.rs):
# a number in place of a height is a second table. `waiting` names the files that still have
# such numbers. A file that has none any more must come off the list, so it only gets shorter.
# Usage: scripts/check-lettering.sh [folder of the display's sources]
set -euo pipefail
export LC_ALL=C

scripts="$(cd "$(dirname "$0")" && pwd)"
waiting="${LETTERING_WAITING-$(sed -n '/^# waiting:$/,$s/^#   //p' "$scripts/check-lettering.sh")}"
cd "${1:-$scripts/../crates/sim3x/src/unit}"

# Finding nothing is no failure, not being able to look is one.
none() { [ "$1" -eq 1 ]; }
numbered="$({ grep -rlE '\b(flight|outside|unboxed|bold|plain|narrow|sized)\([0-9]' --include='*.rs' . || none $?; } |
    sed 's|^\./||' | { grep -vE '(^|/)tests(\.rs|/)' || none $?; } | sort)"

failures=0
while IFS= read -r file; do
    echo "check-lettering: $file letters with a height that is not in the table" >&2
    failures=$((failures + 1))
done < <(comm -23 <(printf '%s\n' "$numbered") <(sort <<<"$waiting") | sed '/^$/d')
while IFS= read -r file; do
    echo "check-lettering: $file keeps to the table: take it off the list" >&2
    failures=$((failures + 1))
done < <(comm -13 <(printf '%s\n' "$numbered") <(sort <<<"$waiting") | sed '/^$/d')

[ "$failures" -eq 0 ] || exit 1
echo "check-lettering: ok"
exit 0
# waiting:
#   data_bar/audio.rs
#   data_bar/radio.rs
#   data_bar/transponder.rs
#   pad/radio.rs
#   page/chart_frame.rs
#   page/features.rs
#   page/layers.rs
#   page/layers/airports.rs
#   page/layers/airspace.rs
#   page/layers/aloft.rs
#   page/layers/lost.rs
#   page/layers/surface.rs
#   page/map.rs
#   page/nearest.rs
#   page/nearest/airspaces.rs
#   page/nearest/reports.rs
#   page/picking.rs
#   page/plan/on_map.rs
#   page/plan/rows.rs
#   page/runways.rs
#   page/terrain.rs
#   page/terrain/obstacle.rs
#   page/terrain/profile.rs
#   page/traffic.rs
#   page/traffic/scope.rs
#   page/traffic/symbol.rs
#   page/warning.rs
#   page/waypoint.rs
#   page/waypoint/directory.rs
#   page/waypoint/frequencies.rs
#   page/waypoint/terminal.rs
#   page/weather/choice.rs
#   page/weather/legend.rs
#   page/weather/reports.rs
#   page/weather/sky.rs
#   pfd/outside/ground.rs
#   pfd/plates.rs
#   pfd/source.rs
#   popup/databases.rs
#   popup/direct.rs
#   popup/feature.rs
#   popup/hazards.rs
#   popup/menus.rs
#   popup/plan.rs
#   popup/procedures.rs
#   popup/radios.rs
#   popup/radios/find.rs
#   popup/radios/own.rs
#   popup/stored.rs
#   popup/user_points.rs
#   popup/vnav.rs
