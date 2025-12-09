// OPV: Battery-specific ion/anion tests removed
// TODO: Add OPV-specific tests for electron/hole interactions

#![cfg(any(test, feature = "unit_tests"))]
#[cfg(test)]
mod electron_vs_hole {
    use crate::body::{Body, Species};
    use crate::simulation::Simulation;
    use ultraviolet::Vec2;

    #[test]
    fn electrons_and_holes_attraction() {
        let mut sim = Simulation::new();
        
        // Create electron (negative charge)
        let electron = Body::new(
            Vec2::new(0.0, 0.0),
            Vec2::zero(),
            1.0,
            1.0,
            -1.0,
            Species::Electron,
        );
        sim.bodies.push(electron);
        
        // Create hole (positive charge) some distance away
        let hole = Body::new(
            Vec2::new(5.0, 0.0),
            Vec2::zero(),
            1.0,
            1.0,
            1.0,
            Species::Hole,
        );
        sim.bodies.push(hole);
        
        let initial_distance = (sim.bodies[0].pos - sim.bodies[1].pos).mag();
        
        // Step simulation - opposite charges should attract
        for _ in 0..10 {
            sim.step();
        }
        
        let final_distance = (sim.bodies[0].pos - sim.bodies[1].pos).mag();
        
        // They should have moved closer together
        assert!(final_distance < initial_distance, 
            "Electron and hole should attract: initial={}, final={}", 
            initial_distance, final_distance);
    }
}
