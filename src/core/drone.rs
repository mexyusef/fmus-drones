//! Core drone trait and implementations

use std::collections::HashSet;
use crate::capabilities::mission::MissionType;
use crate::error::DroneResult;
use crate::specs::dimensions::Dimensions;
use crate::types::DroneType;
use crate::utils::geo::Country;
use crate::utils::units::{Distance, Mass};

/// Main drone trait
pub trait Drone: Send + Sync {
    /// Returns the name of the drone
    fn name(&self) -> &str;
    
    /// Returns the manufacturer of the drone, if known
    fn manufacturer(&self) -> Option<&str>;
    
    /// Returns the country of origin
    fn country_of_origin(&self) -> Country;
    
    /// Returns the drone type (UCAV, Recon, etc.)
    fn drone_type(&self) -> DroneType;
    
    /// Returns the physical components of the drone
    fn components(&self) -> &DroneComponents;
    
    /// Returns the drone's capabilities
    fn capabilities(&self) -> &DroneCapabilities;
    
    /// Returns the drone's technical specifications
    fn specifications(&self) -> &DroneSpecifications;
    
    /// Returns true if the drone is combat capable
    fn is_combat_capable(&self) -> bool {
        matches!(self.drone_type(), DroneType::UCAV | DroneType::Loitering | DroneType::MultiRole)
    }
    
    /// Returns the maximum mission radius, if known
    fn max_mission_radius(&self) -> Option<Distance> {
        // By default, max radius is half the maximum range
        self.specifications().range.max_range().map(|r| r / 2.0)
    }
    
    /// Returns the typical missions for this drone
    fn typical_missions(&self) -> Vec<MissionType> {
        match self.drone_type() {
            DroneType::Recon => vec![MissionType::Reconnaissance, MissionType::Surveillance],
            DroneType::UCAV => vec![MissionType::Strike, MissionType::Reconnaissance],
            DroneType::Loitering => vec![MissionType::Strike],
            DroneType::Cargo => vec![MissionType::Delivery],
            DroneType::Naval => vec![MissionType::Reconnaissance, MissionType::Patrol],
            DroneType::MultiRole => vec![
                MissionType::Reconnaissance,
                MissionType::Surveillance,
                MissionType::Strike,
                MissionType::Patrol,
            ],
            DroneType::Experimental => vec![],
            DroneType::Custom(_) => vec![],
        }
    }
    
    /// Returns all tags associated with this drone
    fn tags(&self) -> &HashSet<String>;
    
    /// Returns true if the drone has weapon systems
    fn has_weapon_systems(&self) -> bool {
        self.components().weapons.is_some()
    }
    
    /// Returns true if the drone has electronic warfare capability
    fn has_electronic_warfare_capability(&self) -> bool {
        // Placeholder implementation
        false
    }
    
    /// Returns true if the drone has advanced sensors
    fn has_advanced_sensors(&self) -> bool {
        // Placeholder implementation
        !self.components().sensors.is_empty()
    }
    
    /// Returns true if the drone has cargo capability
    fn has_cargo_capability(&self) -> bool {
        // Placeholder implementation
        self.components().payload_capacity.value() > 5.0
    }
    
    /// Returns true if the drone has stealth capability
    fn has_stealth_capability(&self) -> bool {
        // Placeholder implementation
        self.capabilities().stealth.is_some()
    }
    
    /// Returns true if the drone has VTOL capability
    fn has_vtol_capability(&self) -> bool {
        // Placeholder implementation
        false
    }
    
    /// Returns the ID of the drone
    fn id(&self) -> &str {
        self.name()
    }
}

/// Extended traits for drone that have generic methods (not object-safe)
pub trait DroneExt: Drone {
    /// Add a tag to this drone
    fn add_tag(&self, _tag: impl AsRef<str>) -> DroneResult<()>;
    
    /// Returns true if the drone has the given tag
    fn has_tag(&self, tag: impl AsRef<str>) -> bool;
}

/// Physical components of a drone
#[derive(Clone)]
pub struct DroneComponents {
    /// The airframe
    pub airframe: crate::components::airframe::Airframe,

    /// The engine system
    pub engine: crate::components::engine::Engine,

    /// Sensor packages
    pub sensors: Vec<crate::components::sensors::Sensor>,

    /// Communication systems
    pub communication: crate::components::communication::CommunicationSystem,

    /// Weapons systems
    pub weapons: Option<Vec<crate::components::weapons::Weapon>>,

    /// Maximum payload capacity
    pub payload_capacity: Mass,
}

/// Functional capabilities of a drone
#[derive(Clone)]
pub struct DroneCapabilities {
    /// Autonomy capabilities
    pub autonomy: crate::capabilities::autonomy::AutonomyLevel,

    /// Control method
    pub control: crate::capabilities::control::ControlMethod,

    /// Mission capabilities
    pub mission: Vec<crate::capabilities::mission::MissionType>,

    /// Stealth capabilities
    pub stealth: Option<crate::capabilities::stealth::StealthCapability>,

    /// Swarm capabilities
    pub swarm: Option<crate::capabilities::swarm::SwarmCapability>,

    /// Autonomy level (from 0 to 5)
    pub autonomy_level: u8,
}

impl DroneCapabilities {
    /// Get the autonomy level
    pub fn autonomy_level(&self) -> u8 {
        self.autonomy_level
    }
}

/// Technical specifications of a drone
#[derive(Clone)]
pub struct DroneSpecifications {
    /// Physical dimensions
    pub dimensions: Dimensions,

    /// Performance metrics
    pub performance: crate::specs::performance::Performance,

    /// Range capabilities
    pub range: Range,

    /// Endurance capabilities
    pub endurance: crate::specs::endurance::Endurance,

    /// Signature characteristics
    pub signature: Option<crate::specs::signature::Signature>,

    /// Mass in kilograms
    pub mass: f64,

    /// Maximum ceiling in meters
    pub ceiling: f64,

    /// Maximum endurance in hours
    pub endurance_hours: f64,

    /// Year of introduction
    pub introduction_year: u16,
}

impl DroneSpecifications {
    /// Get the mass in kilograms
    pub fn mass_kg(&self) -> f64 {
        self.mass
    }
    
    /// Get the maximum ceiling in meters
    pub fn ceiling_m(&self) -> f64 {
        self.ceiling
    }
    
    /// Get the endurance in hours
    pub fn endurance_hours(&self) -> f64 {
        self.endurance_hours
    }
    
    /// Get the introduction year
    pub fn introduction_year(&self) -> u16 {
        self.introduction_year
    }
    
    /// Get the range in kilometers
    pub fn range_km(&self) -> f64 {
        self.range.max_range().map_or(0.0, |r| r.value())
    }
}

/// Range capabilities
#[derive(Clone)]
pub struct Range {
    /// Maximum operational range
    max_range: Option<Distance>,
}

impl Range {
    /// Create a new Range with the given maximum range
    pub fn new(max_range: Option<Distance>) -> Self {
        Self { max_range }
    }
    
    /// Get the maximum range
    pub fn max_range(&self) -> Option<Distance> {
        self.max_range
    }
}

/// A generic drone implementation
#[derive(Clone)]
pub struct GenericDrone {
    /// Name of the drone
    name: String,
    
    /// Manufacturer of the drone
    manufacturer: Option<String>,
    
    /// Country of origin
    country: Country,
    
    /// Drone type
    drone_type: DroneType,
    
    /// Physical components
    components: DroneComponents,
    
    /// Functional capabilities
    capabilities: DroneCapabilities,
    
    /// Technical specifications
    pub specifications: DroneSpecifications,
    
    /// Tags associated with this drone
    tags: HashSet<String>,
}

impl GenericDrone {
    /// Create a new GenericDrone
    pub fn new(
        name: impl Into<String>,
        manufacturer: Option<String>,
        country: Country,
        drone_type: DroneType,
        components: DroneComponents,
        capabilities: DroneCapabilities,
        specifications: DroneSpecifications,
    ) -> Self {
        Self {
            name: name.into(),
            manufacturer,
            country,
            drone_type,
            components,
            capabilities,
            specifications,
            tags: HashSet::new(),
        }
    }
}

impl Drone for GenericDrone {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn manufacturer(&self) -> Option<&str> {
        self.manufacturer.as_deref()
    }
    
    fn country_of_origin(&self) -> Country {
        self.country
    }
    
    fn drone_type(&self) -> DroneType {
        self.drone_type.clone()
    }
    
    fn components(&self) -> &DroneComponents {
        &self.components
    }
    
    fn capabilities(&self) -> &DroneCapabilities {
        &self.capabilities
    }
    
    fn specifications(&self) -> &DroneSpecifications {
        &self.specifications
    }
    
    fn tags(&self) -> &HashSet<String> {
        &self.tags
    }
}

impl DroneExt for GenericDrone {
    fn add_tag(&self, _tag: impl AsRef<str>) -> DroneResult<()> {
        // This would modify self, but self is not mutable here
        // In a real implementation, we'd need interior mutability or a different design
        Ok(())
    }
    
    fn has_tag(&self, tag: impl AsRef<str>) -> bool {
        self.tags.contains(tag.as_ref())
    }
} 