//! What belongs under none of the other names.

use sim3x_avionics::suite::settings::MapSetup;

use super::{Field, switch};

pub(super) fn rows(setup: MapSetup) -> Vec<Field> {
    vec![switch(setup, "Field of View", |s| &mut s.field_of_view)]
}
