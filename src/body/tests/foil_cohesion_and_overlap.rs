// OPV: Tests for electrode cohesion
#![cfg(any(test, feature = "unit_tests"))]
#[cfg(test)]
mod electrode_cohesion {
    use crate::body::foil::Foil;
    use crate::body::{Body, Electron, Species};
    use crate::simulation::Simulation;
    use smallvec::smallvec;
    use ultraviolet::Vec2;

    #[test]
    fn overlapping_electrode_indices_handled() {
        let mut sim = Simulation::new();
        let mut body = Body::new(
            Vec2::zero(),
            Vec2::zero(),
            1.0,
            1.0,
            0.0,
            Species::Cathode,
        );
        body.electrons = smallvec![Electron { rel_pos: Vec2::zero(), vel: Vec2::zero() }; 1];
        let idx = sim.bodies.len();
        let id = body.id;
        sim.bodies.push(body);
        
        // Two foils referencing same body - should not crash
        sim.foils.push(Foil::new(vec![id], Vec2::zero(), 1.0, 1.0, 1.0, 0.0));
        sim.foils.push(Foil::new(vec![id], Vec2::zero(), 1.0, 1.0, -1.0, 0.0));
        
        sim.step();
        
        // Net current is zero, so electrons should stay the same
        assert_eq!(
            sim.bodies[idx].electrons.len(),
            1,
            "Overlapping electrodes should not crash and net current is zero"
        );
    }

    #[test]
    fn electrode_particles_maintain_spacing() {
        let n = 3;
        let spacing = 2.0;
        let mut sim = Simulation::new();
        let mut ids = Vec::new();
        
        for i in 0..n {
            let mut body = Body::new(
                Vec2::new(i as f32 * spacing, 0.0),
                Vec2::zero(),
                1e6,  // Large mass = inertial
                1.0,
                0.0,
                Species::Cathode,
            );
            body.electrons = smallvec![Electron { rel_pos: Vec2::zero(), vel: Vec2::zero() }; 1];
            ids.push(body.id);
            sim.bodies.push(body);
        }
        
        sim.foils.push(Foil::new(
            ids.clone(),
            Vec2::zero(),
            n as f32 * spacing,
            1.0,
            0.0,  // No current
            0.0,
        ));
        
        let initial_avg_dist: f32 = (0..n - 1)
            .map(|i| (sim.bodies[i + 1].pos - sim.bodies[i].pos).mag())
            .sum::<f32>()
            / (n as f32 - 1.0);
        
        for _ in 0..10 {
            sim.step();
        }
        
        let final_avg_dist: f32 = (0..n - 1)
            .map(|i| (sim.bodies[i + 1].pos - sim.bodies[i].pos).mag())
            .sum::<f32>()
            / (n as f32 - 1.0);
        
        // Large mass particles should stay roughly in place
        assert!(
            (final_avg_dist - initial_avg_dist).abs() < initial_avg_dist * 0.5,
            "Electrode particles moved too much: {} vs {}",
            initial_avg_dist,
            final_avg_dist
        );
    }
}
