//! Species properties for OPV simulation

use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::Mutex;

use crate::body::Species;

#[derive(Clone, Copy, Debug)]
pub struct SpeciesProps {
    /// Mass in atomic mass units (amu) - effective mass for polarons
    pub mass: f32,
    /// Radius in angstroms (Å)
    pub radius: f32,
    pub damping: f32,
    pub color: [u8; 4],  // RGBA
    pub lj_enabled: bool,
    pub lj_epsilon: f32,
    pub lj_sigma: f32,
    pub lj_cutoff: f32,
    pub polar_offset: f32,
    pub polar_charge: f32,
    pub enable_repulsion: bool,
    pub repulsion_strength: f32,
    pub repulsion_cutoff: f32,
}

pub static SPECIES_PROPERTIES: Lazy<HashMap<Species, SpeciesProps>> = Lazy::new(|| {
    use Species::*;
    let mut m = HashMap::new();
    
    // Free electron (negative polaron in acceptor)
    m.insert(
        Electron,
        SpeciesProps {
            mass: 1.0,        // Effective mass (relative)
            radius: 0.5,      // Visualization size
            damping: 0.99,
            color: [0, 100, 255, 255],  // Blue
            lj_enabled: false,
            lj_epsilon: 0.0,
            lj_sigma: 1.0,
            lj_cutoff: 2.0,
            polar_offset: 0.0,
            polar_charge: -1.0,
            enable_repulsion: true,
            repulsion_strength: 10.0,
            repulsion_cutoff: 2.0,
        },
    );
    
    // Free hole (positive polaron in donor)
    m.insert(
        Hole,
        SpeciesProps {
            mass: 1.0,
            radius: 0.5,
            damping: 0.99,
            color: [255, 50, 50, 255],  // Red
            lj_enabled: false,
            lj_epsilon: 0.0,
            lj_sigma: 1.0,
            lj_cutoff: 2.0,
            polar_offset: 0.0,
            polar_charge: 1.0,
            enable_repulsion: true,
            repulsion_strength: 10.0,
            repulsion_cutoff: 2.0,
        },
    );
    
    // Exciton (bound electron-hole pair)
    m.insert(
        Exciton,
        SpeciesProps {
            mass: 2.0,        // Heavier than single carrier
            radius: 1.0,      // Larger than single carrier
            damping: 0.98,
            color: [255, 200, 0, 255],  // Yellow/gold
            lj_enabled: false,
            lj_epsilon: 0.0,
            lj_sigma: 1.0,
            lj_cutoff: 2.0,
            polar_offset: 0.0,
            polar_charge: 0.0,  // Neutral
            enable_repulsion: true,
            repulsion_strength: 5.0,
            repulsion_cutoff: 3.0,
        },
    );
    
    // Donor site (P3HT, PTB7, etc.)
    m.insert(
        DonorSite,
        SpeciesProps {
            mass: 1000.0,     // Effectively immobile
            radius: 3.0,      // ~1 nm conjugated segment
            damping: 0.1,
            color: [255, 150, 50, 180],  // Orange, semi-transparent
            lj_enabled: true,
            lj_epsilon: 0.05,
            lj_sigma: 3.0,
            lj_cutoff: 6.0,
            polar_offset: 0.0,
            polar_charge: 0.0,
            enable_repulsion: true,
            repulsion_strength: 20.0,
            repulsion_cutoff: 6.0,
        },
    );
    
    // Acceptor site (PCBM, ITIC, etc.)
    m.insert(
        AcceptorSite,
        SpeciesProps {
            mass: 1000.0,
            radius: 3.5,      // PCBM is ~1 nm diameter
            damping: 0.1,
            color: [100, 50, 150, 180],  // Purple, semi-transparent
            lj_enabled: true,
            lj_epsilon: 0.05,
            lj_sigma: 3.5,
            lj_cutoff: 7.0,
            polar_offset: 0.0,
            polar_charge: 0.0,
            enable_repulsion: true,
            repulsion_strength: 20.0,
            repulsion_cutoff: 7.0,
        },
    );
    
    // Cathode (electron collector - Al, Ca)
    m.insert(
        Cathode,
        SpeciesProps {
            mass: 1.0e6,
            radius: 2.0,
            damping: 0.01,
            color: [180, 180, 180, 255],  // Silver/gray
            lj_enabled: true,
            lj_epsilon: 0.1,
            lj_sigma: 2.0,
            lj_cutoff: 4.0,
            polar_offset: 0.0,
            polar_charge: 0.0,
            enable_repulsion: false,
            repulsion_strength: 0.0,
            repulsion_cutoff: 0.0,
        },
    );
    
    // Anode (hole collector - ITO, PEDOT:PSS)
    m.insert(
        Anode,
        SpeciesProps {
            mass: 1.0e6,
            radius: 2.0,
            damping: 0.01,
            color: [50, 200, 200, 255],  // Cyan/teal
            lj_enabled: true,
            lj_epsilon: 0.1,
            lj_sigma: 2.0,
            lj_cutoff: 4.0,
            polar_offset: 0.0,
            polar_charge: 0.0,
            enable_repulsion: false,
            repulsion_strength: 0.0,
            repulsion_cutoff: 0.0,
        },
    );
    
    // Hole Transport Layer
    m.insert(
        HTL,
        SpeciesProps {
            mass: 1.0e6,
            radius: 2.5,
            damping: 0.1,
            color: [200, 100, 100, 150],  // Light red
            lj_enabled: false,
            lj_epsilon: 0.0,
            lj_sigma: 2.5,
            lj_cutoff: 5.0,
            polar_offset: 0.0,
            polar_charge: 0.0,
            enable_repulsion: true,
            repulsion_strength: 10.0,
            repulsion_cutoff: 5.0,
        },
    );
    
    // Electron Transport Layer
    m.insert(
        ETL,
        SpeciesProps {
            mass: 1.0e6,
            radius: 2.5,
            damping: 0.1,
            color: [100, 100, 200, 150],  // Light blue
            lj_enabled: false,
            lj_epsilon: 0.0,
            lj_sigma: 2.5,
            lj_cutoff: 5.0,
            polar_offset: 0.0,
            polar_charge: 0.0,
            enable_repulsion: true,
            repulsion_strength: 10.0,
            repulsion_cutoff: 5.0,
        },
    );
    
    m
});

// Runtime-mutable overrides
pub static SPECIES_OVERRIDES: Lazy<Mutex<HashMap<Species, SpeciesProps>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

impl Species {
    pub fn mass(&self) -> f32 {
        if let Some(props) = SPECIES_OVERRIDES.lock().unwrap().get(self) {
            return props.mass;
        }
        SPECIES_PROPERTIES.get(self).map_or(1.0, |p| p.mass)
    }

    pub fn radius(&self) -> f32 {
        if let Some(props) = SPECIES_OVERRIDES.lock().unwrap().get(self) {
            return props.radius;
        }
        SPECIES_PROPERTIES.get(self).map_or(1.0, |p| p.radius)
    }

    pub fn damping(&self) -> f32 {
        if let Some(props) = SPECIES_OVERRIDES.lock().unwrap().get(self) {
            return props.damping;
        }
        SPECIES_PROPERTIES.get(self).map_or(1.0, |p| p.damping)
    }

    pub fn color(&self) -> [u8; 4] {
        if let Some(props) = SPECIES_OVERRIDES.lock().unwrap().get(self) {
            return props.color;
        }
        SPECIES_PROPERTIES
            .get(self)
            .map_or([255, 255, 255, 255], |p| p.color)
    }

    pub fn lj_enabled(&self) -> bool {
        if let Some(props) = SPECIES_OVERRIDES.lock().unwrap().get(self) {
            return props.lj_enabled;
        }
        SPECIES_PROPERTIES.get(self).map_or(false, |p| p.lj_enabled)
    }

    pub fn lj_epsilon(&self) -> f32 {
        if let Some(props) = SPECIES_OVERRIDES.lock().unwrap().get(self) {
            return props.lj_epsilon;
        }
        SPECIES_PROPERTIES.get(self).map_or(0.0, |p| p.lj_epsilon)
    }

    pub fn lj_sigma(&self) -> f32 {
        if let Some(props) = SPECIES_OVERRIDES.lock().unwrap().get(self) {
            return props.lj_sigma;
        }
        SPECIES_PROPERTIES.get(self).map_or(1.0, |p| p.lj_sigma)
    }

    pub fn lj_cutoff(&self) -> f32 {
        if let Some(props) = SPECIES_OVERRIDES.lock().unwrap().get(self) {
            return props.lj_cutoff;
        }
        SPECIES_PROPERTIES.get(self).map_or(2.0, |p| p.lj_cutoff)
    }

    pub fn polar_offset(&self) -> f32 {
        if let Some(props) = SPECIES_OVERRIDES.lock().unwrap().get(self) {
            return props.polar_offset;
        }
        SPECIES_PROPERTIES.get(self).map_or(0.0, |p| p.polar_offset)
    }

    pub fn polar_charge(&self) -> f32 {
        if let Some(props) = SPECIES_OVERRIDES.lock().unwrap().get(self) {
            return props.polar_charge;
        }
        SPECIES_PROPERTIES.get(self).map_or(0.0, |p| p.polar_charge)
    }

    pub fn repulsion_enabled(&self) -> bool {
        if let Some(props) = SPECIES_OVERRIDES.lock().unwrap().get(self) {
            return props.enable_repulsion;
        }
        SPECIES_PROPERTIES
            .get(self)
            .map_or(false, |p| p.enable_repulsion)
    }

    pub fn repulsion_strength(&self) -> f32 {
        if let Some(props) = SPECIES_OVERRIDES.lock().unwrap().get(self) {
            return props.repulsion_strength;
        }
        SPECIES_PROPERTIES
            .get(self)
            .map_or(0.0, |p| p.repulsion_strength)
    }

    pub fn repulsion_cutoff(&self) -> f32 {
        if let Some(props) = SPECIES_OVERRIDES.lock().unwrap().get(self) {
            return props.repulsion_cutoff;
        }
        SPECIES_PROPERTIES
            .get(self)
            .map_or(0.0, |p| p.repulsion_cutoff)
    }
}

/// Maximum LJ cutoff across all species
pub fn max_lj_cutoff() -> f32 {
    SPECIES_PROPERTIES
        .values()
        .filter(|p| p.lj_enabled)
        .map(|p| p.lj_cutoff)
        .fold(0.0f32, |a, b| a.max(b))
}

/// Maximum repulsion cutoff across all species
pub fn max_repulsion_cutoff() -> f32 {
    SPECIES_PROPERTIES
        .values()
        .filter(|p| p.enable_repulsion)
        .map(|p| p.repulsion_cutoff)
        .fold(0.0f32, |a, b| a.max(b))
}

// Helper functions for compatibility

/// Get species properties (for GUI and other systems)
pub fn get_species_props(species: Species) -> SpeciesProps {
    if let Some(props) = SPECIES_OVERRIDES.lock().unwrap().get(&species) {
        return *props;
    }
    SPECIES_PROPERTIES.get(&species).copied().unwrap_or(SpeciesProps {
        mass: 1.0,
        radius: 1.0,
        damping: 1.0,
        color: [255, 255, 255, 255],
        lj_enabled: false,
        lj_epsilon: 0.0,
        lj_sigma: 1.0,
        lj_cutoff: 2.0,
        polar_offset: 0.0,
        polar_charge: 0.0,
        enable_repulsion: false,
        repulsion_strength: 0.0,
        repulsion_cutoff: 0.0,
    })
}

/// Update species properties at runtime
pub fn update_species_props(species: Species, props: SpeciesProps) {
    SPECIES_OVERRIDES.lock().unwrap().insert(species, props);
}

/// Calculate particle counts for active layer (OPV equivalent of solvent)
/// Returns (donor_count, acceptor_count) for a given domain
/// Calculate particle counts for material composition
pub fn calculate_solvent_particle_counts(
    parts: &[(Species, f32)],
    total_count: usize,
) -> Vec<(Species, usize)> {
    let total_parts: f32 = parts.iter().map(|(_, p)| p).sum();
    if total_parts <= 0.0 {
        return Vec::new();
    }

    let mut result = Vec::new();
    let mut current_count = 0;

    for (i, (species, part)) in parts.iter().enumerate() {
        let count = if i == parts.len() - 1 {
            total_count.saturating_sub(current_count)
        } else {
            ((part / total_parts) * total_count as f32).round() as usize
        };

        if count > 0 {
            result.push((*species, count));
        }
        current_count += count;
    }

    result
}
