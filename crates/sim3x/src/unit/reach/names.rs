//! Names that hold in every flight.

use super::super::act::{Act, Page, Popup};
use super::super::state::State;

/// The largest number that stays in a name: a tab, a place, a number of steps.
const LARGEST: i32 = 99;

/// The name of what `state` shows, without its tabs.
pub(super) fn place(state: &State) -> String {
    let page = if state.split {
        format!("Page {}", brief(&format!("{:?}", state.page)))
    } else {
        "Instruments".to_owned()
    };
    let mut open = state.popups.iter().rev();
    let Some(top) = open.next() else {
        if state.starting {
            return "Start-up".to_owned();
        }
        let looks = [
            (state.draft.is_some(), " changing the plan"),
            (state.picking.is_some(), " choosing a waypoint"),
            (state.chart.expanded, " with the whole chart"),
        ];
        let looks = looks.iter().filter(|(is_so, _)| *is_so);
        return looks.fold(page, |page, (_, look)| page + look);
    };
    // These are about what lies beneath them.
    let beneath = match top {
        Popup::PageMenu => page,
        Popup::SelectPage if matches!(state.page, Page::Nearest(_)) => "Nearest".to_owned(),
        Popup::WindowMenu | Popup::Confirm { .. } => open.next().map_or(page, window),
        _ => return window(top),
    };
    format!("{} of {beneath}", window(top))
}

/// The name of a window.
fn window(popup: &Popup) -> String {
    match popup {
        Popup::Choices(choices) => format!("Choices {}", choices.title),
        Popup::Confirm { act: asked, .. } => format!("Confirm {}", act(asked)),
        Popup::Procedures { kind, .. } => format!("Procedures({kind:?})"),
        Popup::Pad(pad) => format!("Pad({})", brief(&format!("{:?}", pad.entry))),
        Popup::Feature(told) => format!("Feature({})", told.kind),
        _ => without_numbers(&brief(&format!("{popup:?}"))),
    }
}

/// The name of what pressing something does.
pub(super) fn act(act: &Act) -> String {
    match act {
        Act::Open(popup) => format!("Open {}", window(popup)),
        Act::Instead(popup) => format!("Instead {}", window(popup)),
        Act::All(acts) => {
            let acts: Vec<String> = acts.iter().map(self::act).collect();
            acts.join(" + ")
        }
        _ => brief(&format!("{act:?}")),
    }
}

/// A window about the third of something is the same as one about the first.
fn without_numbers(name: &str) -> String {
    let mut parts = name.split(['(', ')', ',', ' ']);
    if parts.all(|part| part.parse::<i32>().is_err()) {
        return name.to_owned();
    }
    let mut out = String::new();
    let mut before = ' ';
    for letter in name.chars() {
        let is_figure = (letter.is_ascii_digit() || letter == '-') && !before.is_alphabetic();
        if !is_figure {
            out.push(letter);
        } else if before != '_' {
            out.push('_');
        }
        before = if is_figure { '_' } else { letter };
    }
    out
}

/// `debug`, what is written of a value for people who look for faults, without what differs
/// from flight to flight: texts, large numbers, fractions, and the parts of structures and lists.
pub(super) fn brief(debug: &str) -> String {
    let mut out = String::new();
    let mut letters = debug.chars().peekable();
    let mut depth = 0_u32;
    while let Some(letter) = letters.next() {
        match letter {
            '"' => {
                skip_text(&mut letters);
                if depth == 0 {
                    out.push('_');
                }
            }
            '{' | '[' => {
                if depth == 0 {
                    out.truncate(out.trim_end().len());
                }
                depth = depth.saturating_add(1);
            }
            '}' | ']' => depth = depth.saturating_sub(1),
            _ if depth > 0 => {}
            '\'' => {
                // A letter, which may be any of these signs.
                out.push('\'');
                for letter in letters.by_ref() {
                    out.push(letter);
                    if letter == '\'' && !out.ends_with("''") {
                        break;
                    }
                }
            }
            '-' | '0'..='9' if !out.ends_with(char::is_alphanumeric) => {
                let mut number = String::from(letter);
                while let Some(more) =
                    letters.next_if(|c| c.is_ascii_digit() || "._e-".contains(*c))
                {
                    number.push(more);
                }
                let small = number.parse::<i32>().is_ok_and(|n| n.abs() <= LARGEST);
                out.push_str(if small { &number } else { "_" });
            }
            _ => out.push(letter),
        }
    }
    out
}

/// Passes the rest of a text.
fn skip_text(letters: &mut impl Iterator<Item = char>) {
    while let Some(letter) = letters.next() {
        match letter {
            '\\' => {
                letters.next();
            }
            '"' => return,
            _ => {}
        }
    }
}
