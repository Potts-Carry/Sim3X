//! The light of the picture and of the keys.

use crate::navigator::Navigator;

/// The light of a picture that is too hot, as a share of the full one. Assumed: the guide only
/// says that it stays readable by day (NFL-016).
const HOT: f64 = 0.6;

impl Navigator {
    /// How light the picture and the keys are, as a share of the full light. It follows the
    /// dimmer of the panel if there is one, and otherwise the sensor with the offset of the
    /// crew, which is added; that is assumed (NUN-027, NSY-044, NSY-045). None without power,
    /// and when nobody tells how light it is.
    pub fn light(&self) -> Option<f64> {
        let offset = f64::from(self.memory.settings.light_offset) / 100.0;
        let by_sensor = self.inputs.cockpit_light.map(|light| light + offset);
        let asked = self.inputs.dimmer.or(by_sensor);
        let light = asked.filter(|light| self.is_on() && light.is_finite())?;
        let most = if self.inputs.faults.hot { HOT } else { 1.0 };
        Some(light.clamp(0.0, most))
    }
}
