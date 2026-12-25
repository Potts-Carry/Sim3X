//! What the FAA's codes mean.

use sim3x_avionics::navdata::{FuelKind, RunwaySurface, StationClass, Traffic};

/// The kinds of fuel in a list such as `100LL,A+`, each once. A code that is not known adds
/// nothing.
pub(super) fn fuels(codes: &str) -> Vec<FuelKind> {
    let kind = |code: &str| match code.trim() {
        "80" | "100" | "100LL" | "115" | "UL91" | "UL94" | "G100UL" => Some(FuelKind::Avgas),
        "MOGAS" => Some(FuelKind::Mogas),
        code if code.starts_with(['A', 'B', 'J']) => Some(FuelKind::Jet),
        _ => None,
    };
    let mut kinds: Vec<FuelKind> = codes.split(',').filter_map(kind).collect();
    kinds.sort_unstable();
    kinds.dedup();
    kinds
}

/// Which way the traffic turns, from the flag that it turns right.
pub(super) fn traffic(right: &str) -> Option<Traffic> {
    match right {
        "Y" => Some(Traffic::Right),
        "N" => Some(Traffic::Left),
        _ => None,
    }
}

/// What a runway of the code `ASPH-TURF` is, each part a surface of its own.
///
/// Oil or lime makes ground `TRTD`, treated, which is what sealed means. A runway that is
/// paved in part, or of two kinds of loose ground, is soft: a pilot is not to count on the
/// better one. Codes for a roof, a deck or mats have no word here.
pub(super) fn surface(code: &str) -> Option<RunwaySurface> {
    let part = |code: &str| match code.trim() {
        "ASPH" | "CONC" | "PEM" | "BRICK" => Some(RunwaySurface::Hard),
        "TRTD" | "TREATED" => Some(RunwaySurface::Sealed),
        "TURF" | "GRASS" | "SOD" => Some(RunwaySurface::Turf),
        "GRVL" | "GRAVEL" => Some(RunwaySurface::Gravel),
        "DIRT" | "SAND" => Some(RunwaySurface::Dirt),
        "WATER" => Some(RunwaySurface::Water),
        _ => None,
    };
    let parts: Option<Vec<RunwaySurface>> = code.split(['-', '/']).map(part).collect();
    parts?.into_iter().reduce(|whole, part| {
        if whole == part {
            whole
        } else if whole.is_hard() && part.is_hard() {
            RunwaySurface::Sealed
        } else {
            RunwaySurface::Soft
        }
    })
}

/// The class of a station: of a range by its altitudes, of a beacon by its power, `MHW`, or
/// by the marker it stands at, `MHW/LOM`.
pub(super) fn class(range: &str, beacon: &str) -> Option<StationClass> {
    match range {
        "H" | "VH" => return Some(StationClass::High),
        "L" | "VL" => return Some(StationClass::Low),
        "T" => return Some(StationClass::Terminal),
        _ => {}
    }
    if beacon.contains("LOM") {
        return Some(StationClass::Locator);
    }
    // W has no voice and Z a marker of its own; neither tells how far the beacon reaches.
    let power = beacon.split('/').next()?;
    match power.trim_end_matches(['W', 'Z']) {
        "MH" => Some(StationClass::Medium),
        "H" => Some(StationClass::Homing),
        "HH" => Some(StationClass::Powerful),
        _ => None,
    }
}
