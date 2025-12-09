// OPV: Battery-specific anion tests removed
// TODO: Add OPV-specific tests for charge carriers

#![cfg(any(test, feature = "unit_tests"))]
#[cfg(test)]
mod opv_charge_carriers {
    use crate::body::{Body, Electron, Species};
    use ultraviolet::Vec2;

    #[test]
    fn electron_charge_updates_correctly() {
        let mut electron = Body::new(
            Vec2::zero(),
            Vec2::zero(),
            1.0,
            1.0,
            -1.0,
            Species::Electron,
        );
        electron.electrons.push(Electron {
            rel_pos: Vec2::zero(),
            vel: Vec2::zero(),
        });
        electron.update_charge_from_electrons();
        assert_eq!(electron.charge, -1.0);
    }

    #[test]
    fn hole_is_positively_charged() {
        let hole = Body::new(
            Vec2::zero(),
            Vec2::zero(),
            1.0,
            1.0,
            1.0,
            Species::Hole,
        );
        assert_eq!(hole.charge, 1.0);
    }
}
