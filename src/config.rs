// Centralized configuration for OPV simulation parameters

use crate::body::Species;
use crate::units;

// ====================
// OPV-Specific Parameters  
// ====================

/// Exciton diffusion length in Angstroms (~10 nm typical)
pub const EXCITON_DIFFUSION_LENGTH: f32 = 100.0;

/// Exciton lifetime in femtoseconds (~1 ns = 1e6 fs typical)
pub const EXCITON_LIFETIME_FS: f32 = 1.0e6;

/// Exciton binding energy in eV (~0.3-0.5 eV for organics)
pub const EXCITON_BINDING_ENERGY: f32 = 0.35;

/// Photon absorption rate (excitons per fs per donor site under illumination)
pub const PHOTON_ABSORPTION_RATE: f32 = 1.0e-6;

/// Dielectric constant of organic materials (~3-4)
pub const DIELECTRIC_CONSTANT: f32 = 3.5;

// ====================
// Polaron Hopping Parameters (Marcus Theory)
// ====================
pub const HOP_RADIUS_FACTOR: f32 = 2.5;
pub const HOP_RATE_K0: f32 = 1.0;
pub const HOP_TRANSFER_COEFF: f32 = 0.5;
pub const HOP_ACTIVATION_ENERGY: f32 = 0.1;  // Reorganization energy ~0.1-0.3 eV

pub fn default_hop_alignment_bias() -> f32 {
    0.01
}

// ====================
// Electron/Polarization Parameters
// ====================
pub const ELECTRON_SPRING_K: f32 = 5.0;

pub fn electron_spring_k(_species: Species) -> f32 {
    ELECTRON_SPRING_K
}

pub const ELECTRON_MAX_SPEED_FACTOR: f32 = 10.0;
pub const POLAR_CHARGE_DEFAULT: f32 = 1.0;

// ====================
// LJ Force Parameters
// ====================
pub const LJ_EPSILON_EV: f32 = 0.05;
pub const LJ_SIGMA_A: f32 = 3.0;
pub const LJ_CUTOFF_A: f32 = 6.0;
pub const LJ_FORCE_EPSILON: f32 = (LJ_EPSILON_EV as f64 * units::EV_TO_SIM) as f32;
pub const LJ_FORCE_SIGMA: f32 = LJ_SIGMA_A;
pub const LJ_FORCE_CUTOFF: f32 = LJ_CUTOFF_A;
pub const LJ_FORCE_MAX: f32 = 200.0;
pub const LJ_CELL_DENSITY_THRESHOLD: f32 = 0.001;

// ====================
// Species/Body Parameters (OPV)
// ====================
pub const CATHODE_NEUTRAL_ELECTRONS: usize = 1;
pub const ANODE_NEUTRAL_ELECTRONS: usize = 1;

// Legacy compatibility - not used in OPV but kept for compilation
pub const FOIL_NEUTRAL_ELECTRONS: usize = 1;
pub const LITHIUM_METAL_NEUTRAL_ELECTRONS: usize = 1;
pub const ENABLE_ELECTRON_SEA_PROTECTION: bool = false;
pub const SURROUND_RADIUS_FACTOR: f32 = 3.5;
pub const SURROUND_NEIGHBOR_THRESHOLD: usize = 4;
pub const SURROUND_MOVE_THRESHOLD: f32 = 0.5;
pub const SURROUND_CHECK_INTERVAL: usize = 10;

// ====================
// History/Playback Performance
// ====================
pub const PLAYBACK_HISTORY_FRAMES: usize = 10000;

// ====================
// Simulation Parameters
// ====================
pub const DEFAULT_DT_FS: f32 = 5.0;
pub const COLLISION_PASSES: usize = 7;

// ====================
// Quadtree Parameters
// ====================
pub const QUADTREE_THETA: f32 = 1.0;
pub const QUADTREE_EPSILON: f32 = 2.0;
pub const QUADTREE_LEAF_CAPACITY: usize = 1;
pub const QUADTREE_THREAD_CAPACITY: usize = 1024;

// ====================
// Domain Parameters
// ====================
pub const CLUMP_RADIUS: f32 = 20.0;
pub const DOMAIN_BOUNDS: f32 = 200.0;  // Smaller domain for OPV thin films
pub const DOMAIN_DEPTH: f32 = 1.0;
pub const OUT_OF_PLANE_ENABLED: bool = false;
pub const Z_STIFFNESS: f32 = 1.0;
pub const Z_DAMPING: f32 = 0.5;
pub const MAX_Z: f32 = DOMAIN_DEPTH;

// ====================
// Collision Softness
// ====================
pub const LI_COLLISION_SOFTNESS: f32 = 0.8;

// ====================
// Threading/Parallelism
// ====================
pub const MIN_THREADS: usize = 3;
pub const THREADS_LEAVE_FREE: usize = 2;

// ====================
// Window/Rendering
// ====================
pub const WINDOW_WIDTH: u32 = 1500;
pub const WINDOW_HEIGHT: u32 = 1200;

// ====================
// DISPLAY/GUI Parameters
// ====================
pub const SHOW_FIELD_ISOLINES: bool = false;
pub const SHOW_VELOCITY_VECTORS: bool = false;
pub const SHOW_CHARGE_DENSITY: bool = false;
pub const SHOW_2D_DOMAIN_DENSITY: bool = false;
pub const SHOW_FIELD_VECTORS: bool = false;

// ====================
// Temperature
// ====================
pub const DEFAULT_TEMPERATURE: f32 = 300.0;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DipoleModel {
    SingleOffset,
    ConjugatePair,
}

impl Default for DipoleModel {
    fn default() -> Self {
        DipoleModel::SingleOffset
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum IsolineFieldMode {
    Total,
    ExternalOnly,
    BodyOnly,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SimConfig {
    pub hop_rate_k0: f32,
    pub hop_transfer_coeff: f32,
    pub hop_activation_energy: f32,
    pub hop_radius_factor: f32,
    #[serde(default = "default_hop_alignment_bias")]
    pub hop_alignment_bias: f32,
    pub use_butler_volmer: bool,
    pub bv_exchange_current: f32,
    pub bv_transfer_coeff: f32,
    pub bv_overpotential_scale: f32,
    pub show_field_isolines: bool,
    pub show_velocity_vectors: bool,
    pub show_charge_density: bool,
    pub show_2d_domain_density: bool,
    pub show_field_vectors: bool,
    pub isoline_field_mode: IsolineFieldMode,
    pub isoline_count: usize,
    pub isoline_target_samples: usize,
    pub isoline_bias: f32,
    pub isoline_clip_margin: f32,
    pub isoline_local_refine: bool,
    pub isoline_local_refine_factor: usize,
    pub isoline_local_refine_band: f32,
    pub isoline_color_strength: f32,
    pub isoline_color_gamma: f32,
    pub isoline_filled: bool,
    pub isoline_fill_alpha: u8,
    pub isoline_distribution_gamma: f32,
    pub damping_base: f32,
    pub show_lj_vs_coulomb_ratio: bool,
    pub cell_list_density_threshold: f32,
    pub lj_force_epsilon: f32,
    pub lj_force_sigma: f32,
    pub lj_force_cutoff: f32,
    pub coulomb_constant: f32,
    pub temperature: f32,
    #[serde(alias = "thermostat_frequency")]
    pub thermostat_interval_fs: f32,
    pub enable_out_of_plane: bool,
    pub z_stiffness: f32,
    pub z_damping: f32,
    pub max_z: f32,
    pub enable_z_many_body_forces: bool,
    pub li_collision_softness: f32,
    pub soft_collision_lithium_ion: bool,
    pub soft_collision_anion: bool,
    pub induced_field_gain: f32,
    pub induced_field_smoothing: f32,
    pub induced_field_use_direction: bool,
    pub induced_field_overpot_scale: f32,
    pub hop_vacancy_polarization_gain: f32,
    #[serde(default)]
    pub dipole_model: DipoleModel,
    
    // OPV-specific parameters
    #[serde(default = "default_exciton_lifetime")]
    pub exciton_lifetime_fs: f32,
    #[serde(default = "default_photon_rate")]
    pub photon_absorption_rate: f32,
    #[serde(default = "default_dielectric")]
    pub dielectric_constant: f32,
    
    // Legacy SEI fields (not used in OPV)
    #[serde(default)]
    pub sei_formation_enabled: bool,
    #[serde(default)]
    pub sei_formation_probability: f32,
    #[serde(default)]
    pub sei_formation_bias: f32,
    
    #[serde(skip)]
    pub config_version: u64,
}

fn default_exciton_lifetime() -> f32 { EXCITON_LIFETIME_FS }
fn default_photon_rate() -> f32 { PHOTON_ABSORPTION_RATE }
fn default_dielectric() -> f32 { DIELECTRIC_CONSTANT }

impl Default for SimConfig {
    fn default() -> Self {
        Self {
            config_version: 0,
            hop_rate_k0: HOP_RATE_K0,
            hop_transfer_coeff: HOP_TRANSFER_COEFF,
            hop_activation_energy: HOP_ACTIVATION_ENERGY,
            hop_radius_factor: HOP_RADIUS_FACTOR,
            hop_alignment_bias: default_hop_alignment_bias(),
            use_butler_volmer: false,
            bv_exchange_current: 0.1,
            bv_transfer_coeff: 0.5,
            bv_overpotential_scale: 0.025,
            show_field_isolines: SHOW_FIELD_ISOLINES,
            show_velocity_vectors: SHOW_VELOCITY_VECTORS,
            show_charge_density: SHOW_CHARGE_DENSITY,
            show_2d_domain_density: SHOW_2D_DOMAIN_DENSITY,
            show_field_vectors: SHOW_FIELD_VECTORS,
            isoline_field_mode: IsolineFieldMode::Total,
            isoline_count: 12,
            isoline_target_samples: 2,
            isoline_bias: 0.0,
            isoline_clip_margin: 0.035,
            isoline_local_refine: true,
            isoline_local_refine_factor: 4,
            isoline_local_refine_band: 1.0,
            isoline_color_strength: 0.4,
            isoline_color_gamma: 1.0,
            isoline_filled: false,
            isoline_fill_alpha: 40,
            isoline_distribution_gamma: 1.0,
            damping_base: 1.00,
            show_lj_vs_coulomb_ratio: false,
            cell_list_density_threshold: LJ_CELL_DENSITY_THRESHOLD,
            lj_force_epsilon: LJ_FORCE_EPSILON,
            lj_force_sigma: LJ_FORCE_SIGMA,
            lj_force_cutoff: LJ_FORCE_CUTOFF,
            coulomb_constant: units::COULOMB_CONSTANT / DIELECTRIC_CONSTANT,
            temperature: DEFAULT_TEMPERATURE,
            thermostat_interval_fs: 1.0,
            enable_out_of_plane: OUT_OF_PLANE_ENABLED,
            z_stiffness: Z_STIFFNESS,
            z_damping: Z_DAMPING,
            max_z: MAX_Z,
            enable_z_many_body_forces: false,
            li_collision_softness: LI_COLLISION_SOFTNESS,
            soft_collision_lithium_ion: false,
            soft_collision_anion: false,
            induced_field_gain: 0.0,
            induced_field_smoothing: 0.9,
            induced_field_use_direction: true,
            induced_field_overpot_scale: 100.0,
            hop_vacancy_polarization_gain: 0.0,
            dipole_model: DipoleModel::SingleOffset,
            exciton_lifetime_fs: EXCITON_LIFETIME_FS,
            photon_absorption_rate: PHOTON_ABSORPTION_RATE,
            dielectric_constant: DIELECTRIC_CONSTANT,
            sei_formation_enabled: false,
            sei_formation_probability: 0.0,
            sei_formation_bias: 0.0,
        }
    }
}

use once_cell::sync::Lazy;
use parking_lot::Mutex;

pub static LJ_CONFIG: Lazy<Mutex<SimConfig>> = Lazy::new(|| Mutex::new(SimConfig::default()));

// Legacy compatibility constants - kept for compilation
pub const FOIL_MAX_ELECTRONS: usize = 10;
pub const LITHIUM_METAL_MAX_ELECTRONS: usize = 10;
pub const ELECTRODE_MAX_ELECTRONS: usize = 10;
