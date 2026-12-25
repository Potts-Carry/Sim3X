//! The mouse on the pilot's screen in the 3D cockpit, where X-Plane does not tell of it.

use std::ffi::c_int;

use sim3x_cockpit::xplane::screen::{Mesh, View};

use crate::sim::{DataRef, Sim};

/// The view from the pilot's seat in the 3D cockpit.
const FROM_THE_SEAT: c_int = 1_026;

/// Finds the screen under the mouse from the files of the aircraft and the way X-Plane draws it.
#[derive(Debug)]
pub(crate) struct Aim {
    sim: Sim,
    size: [u32; 2],
    view: DataRef,
    aircraft: DataRef,
    projection: DataRef,
    centre_ft: [DataRef; 2],
    mesh: Option<Mesh>,
    looked: bool,
}

impl Aim {
    /// An aim at a screen of `size` texels, or none if this X-Plane does not say how it draws.
    pub(crate) fn at(sim: Sim, size: [u32; 2]) -> Option<Self> {
        let [up, aft] = ["Y", "Z"]
            .map(|side| sim.dataref(&format!("sim/aircraft/weight/acf_cg{side}_original")));
        Some(Self {
            sim,
            size,
            view: sim.dataref("sim/graphics/view/view_type")?,
            aircraft: sim.dataref("sim/graphics/view/acf_matrix")?,
            projection: sim.dataref("sim/graphics/view/projection_matrix_3d")?,
            centre_ft: [up?, aft?],
            mesh: None,
            looked: false,
        })
    }

    /// Another aircraft has come.
    pub(crate) fn forget(&mut self) {
        self.mesh = None;
        self.looked = false;
    }

    /// The texel under the mouse, from the lower left corner.
    pub(crate) fn texel(&mut self) -> Option<[c_int; 2]> {
        if self.view.whole_number() != FROM_THE_SEAT {
            return None;
        }
        if !self.looked {
            self.looked = true;
            self.look();
        }
        let view = View {
            aircraft: self.aircraft.numbers(),
            projection: self.projection.numbers(),
            centre_ft: self.centre_ft.map(DataRef::number),
            window: self.sim.screen_bounds(),
        };
        let mesh = self.mesh.as_ref()?;
        mesh.under_mouse(&view, self.sim.mouse(), self.size)
    }

    fn look(&mut self) {
        let Some(aircraft) = self.sim.aircraft() else {
            return;
        };
        match Mesh::of_aircraft(&aircraft) {
            Ok(mesh) => {
                self.mesh = Some(mesh);
                self.sim
                    .log("the aircraft's files say where the screen is in the 3D cockpit");
            }
            Err(error) => self.sim.log(&format!(
                "the mouse works on the screen only where X-Plane tells of it: {error}"
            )),
        }
    }
}
