//! The lines along which water freezes at the same height.

use sim3x_avionics::sensed::{Advisory, AdvisoryKind, AirmetKind};

use super::Air;
use super::advisory::{Corner, heading, sides, until};
use super::survey::Survey;

/// From the height of one line to the next, feet, and the highest: every four thousand feet,
/// as the weather service draws them.
const STEP_FT: f64 = 4_000.0;
const LINES: u8 = 5;

/// The lines `survey` has, each with its height: on one side of it water freezes higher.
pub(super) fn lines(survey: &Survey, air: Air<'_>) -> Vec<Advisory> {
    let heights = (1..=LINES).map(|step| f64::from(step) * STEP_FT);
    let of_height = heights.flat_map(|height_ft| {
        let text = format!(
            "G-AIRMET {}: {height_ft:.0}FT MSL. VALID UNTIL {}",
            AirmetKind::FreezingLevel.name(),
            until(air, 6)
        );
        chains(between(survey, height_ft))
            .into_iter()
            .map(move |corners| Advisory {
                kind: AdvisoryKind::Airmet(AirmetKind::FreezingLevel),
                text: text.clone(),
                outline: corners.into_iter().map(|at| survey.corner(at)).collect(),
                height_ft: Some(height_ft),
                age_min: 0.0,
            })
    });
    of_height.collect()
}

/// The sides between a cell in which water freezes at `height_ft` or higher, on their left,
/// and one in which it freezes lower. The rim of what is known is not one of them.
fn between(survey: &Survey, height_ft: f64) -> Vec<(Corner, Corner)> {
    let known = survey.columns.iter().enumerate();
    let known = known.filter_map(|(index, column)| Some((index, column.as_ref()?)));
    let high = known.filter(|(_, column)| column.freezing_ft >= height_ft);
    let high: Vec<usize> = high.map(|(index, _)| index).collect();
    let is_known = |index: usize| survey.columns.get(index).is_some_and(Option::is_some);
    let mut sides = sides(&high);
    sides.retain(|(from, to)| on_the_right(*from, *to).is_some_and(is_known));
    sides
}

/// The cell on the right of a side, if the survey reaches there.
fn on_the_right(from: Corner, to: Corner) -> Option<usize> {
    let [row, column] = from;
    let (row, column) = match heading(from, to) {
        [0, 1] => (row.checked_sub(1)?, column),
        [0, _] => (row, column.checked_sub(1)?),
        [1, _] => (row, column),
        _ => (row.checked_sub(1)?, column.checked_sub(1)?),
    };
    (row < Survey::ROW && column < Survey::ROW).then_some(row * Survey::ROW + column)
}

/// The lines that `sides` make end to end. One that closes comes back to its first corner.
fn chains(mut sides: Vec<(Corner, Corner)>) -> Vec<Vec<Corner>> {
    let mut chains = Vec::new();
    while !sides.is_empty() {
        let begins = |side: &(Corner, Corner)| !sides.iter().any(|(_, to)| *to == side.0);
        let mut next = Some(sides.iter().position(begins).unwrap_or(0));
        let mut chain: Vec<Corner> = Vec::new();
        let mut before = [0, 0];
        while let Some(index) = next {
            let (from, to) = sides.swap_remove(index);
            let way = heading(from, to);
            if chain.is_empty() {
                chain.push(from);
            } else if way == before {
                chain.pop();
            }
            chain.push(to);
            before = way;
            next = sides.iter().position(|side| side.0 == to);
        }
        chains.push(chain);
    }
    chains
}
