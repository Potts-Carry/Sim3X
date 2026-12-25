//! Whatever the autopilot does, its words stay within their parts of the box.

use sim_glass::{CanvasBuffers, Faces};

use sim3x_avionics::suite::afcs::ArmedDescent;

use super::*;

const LATERAL: [Lateral; 10] = [
    Lateral::Roll,
    Lateral::Heading,
    Lateral::Track,
    Lateral::Gps,
    Lateral::Vor,
    Lateral::Localizer,
    Lateral::BackCourse,
    Lateral::Level,
    Lateral::Takeoff,
    Lateral::GoAround,
];
const VERTICAL: [Vertical; 13] = [
    Vertical::Pitch,
    Vertical::SelectedCapture,
    Vertical::ProfileCapture,
    Vertical::Altitude,
    Vertical::VerticalSpeed,
    Vertical::Airspeed,
    Vertical::Glide,
    Vertical::Profile,
    Vertical::Glidepath,
    Vertical::Glideslope,
    Vertical::Level,
    Vertical::Takeoff,
    Vertical::GoAround,
];

/// The parts of the box in the split view, where it is narrowest.
fn narrowest() -> [Rect; 3] {
    let pane = Layout::new(Rect::new(0.0, 0.0, 562.0, 684.0));
    parts(place(&pane), false, false)
}

/// The size of the letters of `pieces` in `part`, which they must not leave.
fn size(buffers: &mut CanvasBuffers, part: Rect, pieces: &[Piece<'_>]) -> f32 {
    let mut lettered = (0.0, [0.0; 2]);
    let mut hits = Vec::new();
    buffers
        .scene(|canvas| lettered = fit(&mut Ui::new(canvas, &mut hits, None), part, pieces))
        .unwrap();
    let (size, [from, to]) = lettered;
    assert!(from >= part.x + EDGE - 0.1, "begins at {from}");
    assert!(to <= part.right() - EDGE + 0.1, "ends at {to}");
    size
}

/// Letters no smaller than this can be read at a glance.
const SMALLEST: f32 = 8.5;

/// The director in `lateral` and `vertical` with its longest references, just after a loss.
fn director(lateral: Lateral, vertical: Vertical) -> Afcs {
    let mut afcs = Afcs::default();
    afcs.director = true;
    afcs.lateral = lateral;
    afcs.vertical = vertical;
    afcs.reference.altitude_ft = 48_880.0;
    afcs.reference.vs_fpm = -2_000.0;
    afcs.reference.ias_kt = 188.0;
    afcs.flashing.reference_s = 5.0;
    afcs
}

#[test]
fn the_lateral_words_fit() {
    let mut buffers = CanvasBuffers::new(Faces::load().unwrap());
    let courses = LATERAL.into_iter().filter(|mode| mode.navigates());
    for armed in courses.map(Some).chain([None]) {
        for lost in LATERAL {
            // A mode that was lost leaves the wings level.
            let mut afcs = director(Lateral::Roll, Vertical::Pitch);
            afcs.lateral_armed = armed;
            afcs.flashing.lost_lateral = Some((lost, 5.0));
            let size = size(&mut buffers, narrowest()[1], &lateral(&afcs, 0.0));
            assert!(size >= FlightCaps::MARK, "{armed:?} {lost:?} in {size}");
        }
    }
}

#[test]
fn the_vertical_words_fit() {
    let mut buffers = CanvasBuffers::new(Faces::load().unwrap());
    let altitudes = [Vertical::SelectedCapture, Vertical::ProfileCapture];
    let descents = [None, Some(ArmedDescent::InScale)];
    let paths = [None, Some(Vertical::Glidepath), Some(Vertical::Glideslope)];
    let armed = altitudes.into_iter().flat_map(|altitude| {
        descents
            .into_iter()
            .flat_map(move |descent| paths.map(|path| (altitude, descent, path)))
    });
    let armed: Vec<_> = armed.collect();
    for mode in VERTICAL {
        let lost = if mode == Vertical::Pitch {
            &VERTICAL[..]
        } else {
            &[]
        };
        for lost in lost.iter().copied().map(Some).chain([None]) {
            for &(altitude, descent, path) in &armed {
                let mut afcs = director(Lateral::Roll, mode);
                // Any mode but a path is lost with the air data, and the altitude with it.
                let guided = |mode: Vertical| mode == Vertical::Profile || mode.is_approach_path();
                let altitude = lost.is_none_or(guided).then_some(altitude);
                afcs.altitude_armed = altitude;
                // What is flown or was just lost is not armed; a descent may be again.
                afcs.descent_armed = descent.filter(|_| mode != Vertical::Profile);
                afcs.path_armed = path.filter(|path| mode != *path && lost != Some(*path));
                afcs.flashing.lost_vertical = lost.map(|mode| (mode, 5.0));
                let pieces = vertical(&afcs, SpeedUnit::Knots, 0.0);
                let size = size(&mut buffers, narrowest()[2], &pieces);
                let what = || format!("{lost:?} {mode:?} {altitude:?} {descent:?} {path:?}");
                assert!(size > SMALLEST, "{} in {size}", what());
                // Smaller letters are only for the ten seconds after a loss, and for the
                // airspeed with everything armed. One word or two have those of the guide's
                // figures (pp. 251, 307).
                if pieces.len() < 3 {
                    assert_eq!(size, FlightCaps::VALUE, "{}", what());
                } else if pieces.len() == 3 {
                    assert!(size >= FlightCaps::MARK, "{} in {size}", what());
                }
            }
        }
    }
}
