// scenario.rs
// OPV-specific simulation scenarios

use crate::body::{Body, Species};
use crate::init_config::InitConfig;
use crate::renderer::state::{SimCommand, SIM_COMMAND_SENDER};
use ultraviolet::Vec2;

/// Load and apply the initial scenario configuration
pub fn load_and_apply_scenario() -> Result<(), Box<dyn std::error::Error>> {
    let init_config = match InitConfig::load_default() {
        Ok(config) => {
            println!("Loaded initial configuration from init_config.toml");
            config
        }
        Err(e) => {
            eprintln!("Failed to load init_config.toml: {}", e);
            eprintln!("Using default OPV configuration");
            return apply_default_opv_scenario();
        }
    };

    apply_configuration(init_config)?;
    Ok(())
}

/// Apply default OPV scenario: simple bulk heterojunction setup
fn apply_default_opv_scenario() -> Result<(), Box<dyn std::error::Error>> {
    let tx = SIM_COMMAND_SENDER.lock().as_ref().unwrap().clone();
    
    // Reset time
    tx.send(SimCommand::ResetTime)?;
    
    // Set domain size (200x200 Angstroms = 20nm x 20nm, typical OPV thin film scale)
    let domain_size = 200.0;
    *crate::renderer::state::DOMAIN_WIDTH.lock() = domain_size;
    *crate::renderer::state::DOMAIN_HEIGHT.lock() = domain_size;
    tx.send(SimCommand::SetDomainSize { 
        width: domain_size, 
        height: domain_size 
    })?;
    
    // Add electrodes at top and bottom
    // Cathode at top
    let cathode = Body::new(
        Vec2::zero(),
        Vec2::zero(),
        Species::Cathode.mass(),
        Species::Cathode.radius(),
        0.0,
        Species::Cathode,
    );
    tx.send(SimCommand::AddRectangle {
        body: cathode,
        x: -domain_size / 2.0,
        y: domain_size / 2.0 - 10.0,
        width: domain_size,
        height: 10.0,
    })?;
    
    // Anode at bottom  
    let anode = Body::new(
        Vec2::zero(),
        Vec2::zero(),
        Species::Anode.mass(),
        Species::Anode.radius(),
        0.0,
        Species::Anode,
    );
    tx.send(SimCommand::AddRectangle {
        body: anode,
        x: -domain_size / 2.0,
        y: -domain_size / 2.0,
        width: domain_size,
        height: 10.0,
    })?;
    
    // Add some donor and acceptor sites in the bulk
    let donor = Body::new(
        Vec2::zero(),
        Vec2::zero(),
        Species::DonorSite.mass(),
        Species::DonorSite.radius(),
        0.0,
        Species::DonorSite,
    );
    tx.send(SimCommand::AddRandom {
        body: donor,
        count: 100,
        domain_width: domain_size * 0.9,
        domain_height: domain_size * 0.6,
    })?;
    
    let acceptor = Body::new(
        Vec2::zero(),
        Vec2::zero(),
        Species::AcceptorSite.mass(),
        Species::AcceptorSite.radius(),
        0.0,
        Species::AcceptorSite,
    );
    tx.send(SimCommand::AddRandom {
        body: acceptor,
        count: 100,
        domain_width: domain_size * 0.9,
        domain_height: domain_size * 0.6,
    })?;
    
    println!("Applied default OPV bulk heterojunction scenario");
    Ok(())
}

/// Apply the loaded configuration to the simulation
fn apply_configuration(init_config: InitConfig) -> Result<(), Box<dyn std::error::Error>> {
    let tx = SIM_COMMAND_SENDER.lock().as_ref().unwrap().clone();

    tx.send(SimCommand::ResetTime)?;

    let (global_width, global_height) = if let Some(ref sim_config) = init_config.simulation {
        let (width, height) = sim_config.domain_size();
        println!("Setting domain size to {}x{}", width, height);
        *crate::renderer::state::DOMAIN_WIDTH.lock() = width;
        *crate::renderer::state::DOMAIN_HEIGHT.lock() = height;
        tx.send(SimCommand::SetDomainSize { width, height })?;
        (width, height)
    } else {
        let size = crate::config::DOMAIN_BOUNDS * 2.0;
        *crate::renderer::state::DOMAIN_WIDTH.lock() = size;
        *crate::renderer::state::DOMAIN_HEIGHT.lock() = size;
        (size, size)
    };

    let body_templates = create_body_templates();

    // Add circles
    for circle_config in &init_config.particles.circles {
        match circle_config.to_species() {
            Ok(species) => {
                let body = get_body_for_species(&body_templates, species);
                tx.send(SimCommand::AddCircle {
                    body,
                    x: circle_config.x,
                    y: circle_config.y,
                    radius: circle_config.radius,
                })?;
                println!(
                    "Added circle: {} at ({}, {}) with radius {}",
                    circle_config.species, circle_config.x, circle_config.y, circle_config.radius
                );
            }
            Err(e) => eprintln!("Error in circle config: {}", e),
        }
    }

    // Add metal rectangles (electrodes)
    for rect_config in &init_config.particles.metal_rectangles {
        match rect_config.to_species() {
            Ok(species) => {
                let body = get_body_for_species(&body_templates, species);
                let (origin_x, origin_y) = rect_config.to_origin_coords();
                tx.send(SimCommand::AddRectangle {
                    body,
                    x: origin_x,
                    y: origin_y,
                    width: rect_config.width,
                    height: rect_config.height,
                })?;
                println!(
                    "Added {} rectangle: {}x{} at center ({}, {})",
                    rect_config.species,
                    rect_config.width,
                    rect_config.height,
                    rect_config.x,
                    rect_config.y
                );
            }
            Err(e) => eprintln!("Error in metal rectangle config: {}", e),
        }
    }

    // Add random particles
    for random_config in &init_config.particles.random {
        match random_config.to_species() {
            Ok(species) => {
                let body = get_body_for_species(&body_templates, species);
                let width = random_config.domain_width.unwrap_or(global_width);
                let height = random_config.domain_height.unwrap_or(global_height);
                tx.send(SimCommand::AddRandom {
                    body,
                    count: random_config.count,
                    domain_width: width,
                    domain_height: height,
                })?;
                println!(
                    "Added {} random {} particles in {}x{} domain",
                    random_config.count, random_config.species, width, height
                );
            }
            Err(e) => eprintln!("Error in random config: {}", e),
        }
    }

    println!("Initial configuration loaded successfully!");
    Ok(())
}

/// Create body templates for each OPV species
fn create_body_templates() -> std::collections::HashMap<Species, Body> {
    let mut templates = std::collections::HashMap::new();
    
    for species in [
        Species::Electron,
        Species::Hole,
        Species::Exciton,
        Species::DonorSite,
        Species::AcceptorSite,
        Species::Cathode,
        Species::Anode,
        Species::HTL,
        Species::ETL,
    ] {
        let charge = match species {
            Species::Electron => -1.0,
            Species::Hole => 1.0,
            _ => 0.0,
        };
        templates.insert(
            species,
            Body::new(
                Vec2::zero(),
                Vec2::zero(),
                species.mass(),
                species.radius(),
                charge,
                species,
            ),
        );
    }
    
    templates
}

/// Get a clone of the body template for a species
fn get_body_for_species(templates: &std::collections::HashMap<Species, Body>, species: Species) -> Body {
    templates.get(&species).cloned().unwrap_or_else(|| {
        Body::new(
            Vec2::zero(),
            Vec2::zero(),
            species.mass(),
            species.radius(),
            0.0,
            species,
        )
    })
}

// Scenario presets for OPV devices

/// Bulk heterojunction (BHJ) scenario - interpenetrating donor/acceptor network
pub fn create_bhj_scenario() -> Result<(), Box<dyn std::error::Error>> {
    apply_default_opv_scenario()
}

/// Planar heterojunction scenario - layered donor/acceptor structure  
pub fn create_planar_heterojunction() -> Result<(), Box<dyn std::error::Error>> {
    let tx = SIM_COMMAND_SENDER.lock().as_ref().unwrap().clone();
    
    tx.send(SimCommand::ResetTime)?;
    
    let domain_size = 200.0;
    *crate::renderer::state::DOMAIN_WIDTH.lock() = domain_size;
    *crate::renderer::state::DOMAIN_HEIGHT.lock() = domain_size;
    tx.send(SimCommand::SetDomainSize { 
        width: domain_size, 
        height: domain_size 
    })?;
    
    // Cathode at top
    let cathode = Body::new(
        Vec2::zero(), Vec2::zero(),
        Species::Cathode.mass(), Species::Cathode.radius(),
        0.0, Species::Cathode,
    );
    tx.send(SimCommand::AddRectangle {
        body: cathode,
        x: -domain_size / 2.0,
        y: domain_size / 2.0 - 10.0,
        width: domain_size,
        height: 10.0,
    })?;
    
    // ETL layer
    let etl = Body::new(
        Vec2::zero(), Vec2::zero(),
        Species::ETL.mass(), Species::ETL.radius(),
        0.0, Species::ETL,
    );
    tx.send(SimCommand::AddRectangle {
        body: etl,
        x: -domain_size / 2.0,
        y: domain_size / 2.0 - 30.0,
        width: domain_size,
        height: 15.0,
    })?;
    
    // Acceptor layer (upper active layer)
    let acceptor = Body::new(
        Vec2::zero(), Vec2::zero(),
        Species::AcceptorSite.mass(), Species::AcceptorSite.radius(),
        0.0, Species::AcceptorSite,
    );
    tx.send(SimCommand::AddRectangle {
        body: acceptor,
        x: -domain_size / 2.0,
        y: 20.0,
        width: domain_size,
        height: 40.0,
    })?;
    
    // Donor layer (lower active layer)
    let donor = Body::new(
        Vec2::zero(), Vec2::zero(),
        Species::DonorSite.mass(), Species::DonorSite.radius(),
        0.0, Species::DonorSite,
    );
    tx.send(SimCommand::AddRectangle {
        body: donor,
        x: -domain_size / 2.0,
        y: -20.0,
        width: domain_size,
        height: 40.0,
    })?;
    
    // HTL layer
    let htl = Body::new(
        Vec2::zero(), Vec2::zero(),
        Species::HTL.mass(), Species::HTL.radius(),
        0.0, Species::HTL,
    );
    tx.send(SimCommand::AddRectangle {
        body: htl,
        x: -domain_size / 2.0,
        y: -domain_size / 2.0 + 15.0,
        width: domain_size,
        height: 15.0,
    })?;
    
    // Anode at bottom
    let anode = Body::new(
        Vec2::zero(), Vec2::zero(),
        Species::Anode.mass(), Species::Anode.radius(),
        0.0, Species::Anode,
    );
    tx.send(SimCommand::AddRectangle {
        body: anode,
        x: -domain_size / 2.0,
        y: -domain_size / 2.0,
        width: domain_size,
        height: 10.0,
    })?;
    
    println!("Applied planar heterojunction OPV scenario");
    Ok(())
}

/// Legacy function - loads default OPV scenario
pub fn load_hardcoded_scenario() -> Result<(), Box<dyn std::error::Error>> {
    apply_default_opv_scenario()
}
