// OPV: Solvation diagnostic module removed
// Solvation shells (EC, DMC, VC, FEC, EMC) are battery electrolyte specific
// Not applicable to organic photovoltaics
// This stub is kept for compilation compatibility

use crate::body::Body;
use crate::quadtree::Quadtree;

/// Solvation diagnostic - stub for OPV
pub struct SolvationDiagnostic {
    pub cip_fraction: f32,
    pub sip_fraction: f32,
    pub s2ip_fraction: f32,
    pub fd_fraction: f32,
    pub cip_ion_ids: Vec<u64>,
    pub sip_ion_ids: Vec<u64>,
    pub s2ip_ion_ids: Vec<u64>,
    pub fd_ion_ids: Vec<u64>,
    pub cip_pairs: Vec<(u64, u64, Vec<u64>, Vec<u64>)>,
    pub sip_pairs: Vec<(u64, u64, Vec<u64>, Vec<u64>)>,
    pub s2ip_pairs: Vec<(u64, u64, Vec<u64>, Vec<u64>)>,
    pub fd_cations: Vec<(u64, Vec<u64>)>,
}

impl SolvationDiagnostic {
    pub fn new() -> Self {
        Self {
            cip_fraction: 0.0,
            sip_fraction: 0.0,
            s2ip_fraction: 0.0,
            fd_fraction: 0.0,
            cip_ion_ids: Vec::new(),
            sip_ion_ids: Vec::new(),
            s2ip_ion_ids: Vec::new(),
            fd_ion_ids: Vec::new(),
            cip_pairs: Vec::new(),
            sip_pairs: Vec::new(),
            s2ip_pairs: Vec::new(),
            fd_cations: Vec::new(),
        }
    }

    /// Stub - solvation not applicable to OPV
    pub fn calculate(&mut self, _bodies: &[Body], _quadtree: &Quadtree) {
        // No-op for OPV
    }
}
