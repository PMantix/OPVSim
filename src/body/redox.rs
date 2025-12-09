// body/redox.rs
// Contains charge update and redox logic for Body (OPV version)
// In OPV, we don't have redox transitions like Li-ion batteries
// Charge carriers (electrons/holes) are created/destroyed through different mechanisms

use super::types::{Body, Species};

impl Body {
    /// Apply any species transitions (minimal for OPV)
    /// In OPV, species generally don't change - excitons dissociate into separate particles
    pub fn apply_redox(&mut self) {
        // OPV doesn't have redox transitions like batteries
        // Exciton dissociation is handled separately in the simulation loop
        // This is kept for API compatibility
    }
}

#[cfg(test)]
mod tests {
    use crate::body::{Body, Species};
    use ultraviolet::Vec2;

    #[test]
    fn species_remain_stable() {
        let mut electron = Body::new(
            Vec2::zero(),
            Vec2::zero(),
            1.0,
            0.5,
            -1.0,
            Species::Electron,
        );
        electron.apply_redox();
        assert_eq!(electron.species, Species::Electron);
        
        let mut hole = Body::new(
            Vec2::zero(),
            Vec2::zero(),
            1.0,
            0.5,
            1.0,
            Species::Hole,
        );
        hole.apply_redox();
        assert_eq!(hole.species, Species::Hole);
    }
}
