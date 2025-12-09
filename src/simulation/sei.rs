// OPV: SEI (Solid Electrolyte Interface) module removed
// SEI is battery-specific and not relevant to organic photovoltaics
// This stub is kept for compilation compatibility

use crate::body::Body;

/// Placeholder for SEI-related functionality - not used in OPV
pub fn update_sei_formation(_bodies: &mut [Body], _dt: f32) {
    // No-op for OPV
}
