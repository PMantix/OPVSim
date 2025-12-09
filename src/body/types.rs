// body/types.rs
// Contains the Species enum, Body struct, and related methods for OPV simulation

use super::electron::Electron;
use crate::config;
use crate::species::SpeciesProps;
use serde::{Deserialize, Serialize};
use smallvec::SmallVec;
use std::hash::Hash;
use ultraviolet::Vec2;

/// Species types for Organic Photovoltaic (OPV) simulation
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum Species {
    // Charge carriers
    Electron,           // Free electron (negative polaron) in acceptor phase
    Hole,               // Free hole (positive polaron) in donor phase
    Exciton,            // Bound electron-hole pair (neutral)
    
    // Material phases (static or slow-moving)
    DonorSite,          // Donor material site (e.g., P3HT, PTB7)
    AcceptorSite,       // Acceptor material site (e.g., PCBM, ITIC)
    
    // Electrodes
    Cathode,            // Electron-collecting electrode (e.g., Al, Ca)
    Anode,              // Hole-collecting electrode (e.g., ITO, PEDOT:PSS)
    
    // Interface layers (optional)
    HTL,                // Hole transport layer
    ETL,                // Electron transport layer
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Body {
    pub pos: Vec2,
    pub z: f32,
    pub vel: Vec2,
    pub vz: f32,
    pub acc: Vec2,
    pub az: f32,
    pub mass: f32,
    pub radius: f32,
    pub charge: f32,
    pub id: u64,
    pub species: Species,
    pub electrons: SmallVec<[Electron; 2]>,
    pub e_field: Vec2,
    pub surrounded_by_metal: bool,
    pub last_surround_pos: Vec2,
    pub last_surround_frame: usize,
    
    // OPV-specific fields
    pub energy_level: f32,      // HOMO/LUMO energy for hopping calculations
    pub exciton_lifetime: f32,  // Remaining lifetime for excitons (fs)
}

use std::sync::atomic::{AtomicU64, Ordering};
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

impl Body {
    pub fn new(
        pos: Vec2,
        vel: Vec2,
        mass: f32,
        radius: f32,
        charge: f32,
        species: Species,
    ) -> Self {
        // Validate inputs to prevent NaN/infinite values
        let safe_pos = Vec2::new(
            if pos.x.is_finite() { pos.x } else { 0.0 },
            if pos.y.is_finite() { pos.y } else { 0.0 },
        );
        let safe_vel = Vec2::new(
            if vel.x.is_finite() { vel.x } else { 0.0 },
            if vel.y.is_finite() { vel.y } else { 0.0 },
        );
        let safe_mass = if mass.is_finite() && mass > 0.0 {
            mass
        } else {
            1.0
        };
        let safe_radius = if radius.is_finite() && radius > 0.0 {
            radius
        } else {
            1.0
        };
        let safe_charge = if charge.is_finite() { charge } else { 0.0 };

        // Set default energy level and exciton lifetime based on species
        let energy_level = species.default_energy_level();
        let exciton_lifetime = if species == Species::Exciton {
            1000.0  // ~1 ps default exciton lifetime
        } else {
            0.0
        };

        Self {
            pos: safe_pos,
            z: 0.0,
            vel: safe_vel,
            vz: 0.0,
            acc: Vec2::zero(),
            az: 0.0,
            mass: safe_mass,
            radius: safe_radius,
            charge: safe_charge,
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            species,
            electrons: SmallVec::new(),
            e_field: Vec2::zero(),
            surrounded_by_metal: false,
            last_surround_pos: pos,
            last_surround_frame: 0,
            energy_level,
            exciton_lifetime,
        }
    }

    pub fn neutral_electron_count(&self) -> usize {
        self.species.neutral_electron_count()
    }

    pub fn max_electron_count(&self) -> usize {
        self.species.max_electron_count()
    }

    pub fn update_charge_from_electrons(&mut self) {
        // For OPV: electrons have -1 charge, holes have +1 charge
        // Sites and excitons are neutral
        match self.species {
            Species::Electron => self.charge = -1.0,
            Species::Hole => self.charge = 1.0,
            Species::Exciton => self.charge = 0.0,
            _ => {
                // Sites: charge based on trapped carriers
                let neutral = self.neutral_electron_count() as f32;
                self.charge = neutral - self.electrons.len() as f32;
            }
        }
    }
}

impl Species {
    /// Default energy level in eV (relative to vacuum)
    pub fn default_energy_level(&self) -> f32 {
        match self {
            // Typical P3HT:PCBM values
            Species::DonorSite => -5.0,     // HOMO of P3HT
            Species::AcceptorSite => -4.0,  // LUMO of PCBM
            Species::Electron => -4.0,      // In acceptor LUMO
            Species::Hole => -5.0,          // In donor HOMO
            Species::Exciton => -4.5,       // Average
            Species::Cathode => -4.3,       // Al work function
            Species::Anode => -5.0,         // ITO/PEDOT work function
            Species::HTL => -5.2,           // PEDOT:PSS
            Species::ETL => -4.2,           // ZnO
        }
    }

    pub fn neutral_electron_count(&self) -> usize {
        match self {
            Species::Electron => 0,
            Species::Hole => 0,
            Species::Exciton => 0,
            Species::DonorSite => 0,
            Species::AcceptorSite => 0,
            Species::Cathode => 1,
            Species::Anode => 1,
            Species::HTL => 0,
            Species::ETL => 0,
        }
    }

    pub fn max_electron_count(&self) -> usize {
        match self {
            Species::Electron => 0,
            Species::Hole => 0,
            Species::Exciton => 0,
            Species::DonorSite => 1,
            Species::AcceptorSite => 1,
            Species::Cathode => 10,
            Species::Anode => 10,
            Species::HTL => 1,
            Species::ETL => 1,
        }
    }

    /// Whether this species is a mobile charge carrier
    pub fn is_mobile(&self) -> bool {
        matches!(self, Species::Electron | Species::Hole | Species::Exciton)
    }

    /// Whether this species is part of the donor phase
    pub fn is_donor(&self) -> bool {
        matches!(self, Species::DonorSite | Species::Hole)
    }

    /// Whether this species is part of the acceptor phase
    pub fn is_acceptor(&self) -> bool {
        matches!(self, Species::AcceptorSite | Species::Electron)
    }
}

impl Body {
    /// Update species based on charge state (not used much in OPV)
    pub fn update_species(&mut self) {
        // In OPV, species don't typically convert based on charge
        // This is mostly a no-op but kept for compatibility
    }

    /// Reset z-position and velocity to zero
    pub fn reset_z(&mut self) {
        self.z = 0.0;
        self.vz = 0.0;
        self.az = 0.0;
    }

    /// Clamp z-position within bounds
    pub fn clamp_z(&mut self, max_z: f32) {
        if self.z > max_z {
            self.z = max_z;
            self.vz = 0.0;
        } else if self.z < -max_z {
            self.z = -max_z;
            self.vz = 0.0;
        }
    }
    
}

impl Species {
    /// Surface affinity for out-of-plane calculations (stub)
    pub fn surface_affinity(&self) -> f32 {
        0.0
    }

    /// Preferred z separation (stub)
    pub fn preferred_z_separation(&self) -> f32 {
        0.0
    }

    /// Solvation strength (stub - not relevant for OPV)
    pub fn solvation_strength(&self) -> f32 {
        0.0
    }
}

impl Body {
    /// Check if body is surrounded by metal - stub
    pub fn maybe_update_surrounded(&mut self, _bodies: &[Body], _frame: usize) {
        // Not relevant for OPV
    }
}
