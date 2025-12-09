// OPV: Tests for electrode (cathode/anode) electron limits
#![cfg(any(test, feature = "unit_tests"))]
#[cfg(test)]
mod electrode_electron_limits {
    use crate::body::foil::Foil;
    use crate::body::{Body, Electron, Species};
    use crate::simulation::Simulation;
    use smallvec::smallvec;
    use ultraviolet::Vec2;

    #[test]
    fn cathode_maintains_electrons() {
        let mut sim = Simulation::new();

        // Create cathode particle
        let mut cathode = Body::new(
            Vec2::new(0.0, 0.0),
            Vec2::zero(),
            1.0,
            1.0,
            0.0,
            Species::Cathode,
        );
        cathode.electrons = smallvec![Electron { rel_pos: Vec2::zero(), vel: Vec2::zero() }; 1];
        let cathode_id = cathode.id;
        sim.bodies.push(cathode);

        // Create anode for balance
        let mut anode = Body::new(
            Vec2::new(10.0, 0.0),
            Vec2::zero(),
            1.0,
            1.0,
            0.0,
            Species::Anode,
        );
        anode.electrons = smallvec![Electron { rel_pos: Vec2::zero(), vel: Vec2::zero() }; 1];
        let anode_id = anode.id;
        sim.bodies.push(anode);

        // Create electrode "foils" 
        let foil1 = Foil::new(vec![cathode_id], Vec2::new(0.0, 0.0), 1.0, 1.0, 0.0, 0.0);
        sim.foils.push(foil1);

        let foil2 = Foil::new(vec![anode_id], Vec2::new(10.0, 0.0), 1.0, 1.0, 0.0, 0.0);
        sim.foils.push(foil2);

        sim.step();
        
        // Electrodes should maintain their electron count when no current flows
        assert_eq!(sim.bodies[0].electrons.len(), 1, "Cathode should maintain 1 electron");
        assert_eq!(sim.bodies[1].electrons.len(), 1, "Anode should maintain 1 electron");
    }

    #[test]
    fn electrode_species_are_distinct() {
        let cathode = Body::new(
            Vec2::new(0.0, 0.0),
            Vec2::zero(),
            1.0,
            1.0,
            0.0,
            Species::Cathode,
        );
        
        let anode = Body::new(
            Vec2::new(10.0, 0.0),
            Vec2::zero(),
            1.0,
            1.0,
            0.0,
            Species::Anode,
        );
        
        assert_ne!(cathode.species, anode.species);
    }
}
