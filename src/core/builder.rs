use std::collections::HashSet;
use crate::error::{DroneError, DroneResult};
use crate::core::drone::{DroneComponents, DroneCapabilities, DroneSpecifications, GenericDrone, Range};
use crate::utils::geo::Country;
use crate::types::DroneType;
use crate::utils::units::{Distance, Mass};
use crate::specs::dimensions::Dimensions;
use crate::components::airframe::Airframe;
use crate::components::engine::Engine;
use crate::components::communication::CommunicationSystem;
use crate::capabilities::autonomy::AutonomyLevel;
use crate::capabilities::control::ControlMethod;
use crate::capabilities::mission::MissionType;
use crate::specs::performance::Performance;
use crate::specs::endurance::Endurance;

/// Builder for creating drone instances
pub struct DroneBuilder {
    /// Name of the drone
    name: String,
    
    /// Manufacturer of the drone
    manufacturer: Option<String>,
    
    /// Country of origin
    country: Option<Country>,
    
    /// Drone type
    drone_type: Option<DroneType>,
    
    /// Maximum range
    max_range: Option<Distance>,
    
    /// Payload capacity
    payload_capacity: Option<Mass>,
    
    /// Dimensions
    dimensions: Option<Dimensions>,
    
    /// Tags
    tags: HashSet<String>,
}

impl DroneBuilder {
    /// Create a new DroneBuilder with the given name
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            manufacturer: None,
            country: None,
            drone_type: None,
            max_range: None,
            payload_capacity: None,
            dimensions: None,
            tags: HashSet::new(),
        }
    }
    
    /// Set the manufacturer
    pub fn manufacturer(mut self, manufacturer: impl Into<String>) -> Self {
        self.manufacturer = Some(manufacturer.into());
        self
    }
    
    /// Set the country of origin
    pub fn country(mut self, country: Country) -> Self {
        self.country = Some(country);
        self
    }
    
    /// Set the drone type
    pub fn drone_type(mut self, drone_type: DroneType) -> Self {
        self.drone_type = Some(drone_type);
        self
    }
    
    /// Set the maximum range
    pub fn max_range(mut self, max_range: Distance) -> Self {
        self.max_range = Some(max_range);
        self
    }
    
    /// Set the payload capacity
    pub fn payload_capacity(mut self, payload_capacity: Mass) -> Self {
        self.payload_capacity = Some(payload_capacity);
        self
    }
    
    /// Set the dimensions
    pub fn dimensions(mut self, dimensions: Dimensions) -> Self {
        self.dimensions = Some(dimensions);
        self
    }
    
    /// Add a tag
    pub fn add_tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.insert(tag.into());
        self
    }
    
    /// Build the drone
    pub fn build(self) -> DroneResult<GenericDrone> {
        // Validate required fields
        let country = self.country.ok_or_else(|| 
            DroneError::InvalidSpecification("Country is required".to_string())
        )?;
        
        let drone_type = self.drone_type.ok_or_else(|| 
            DroneError::InvalidSpecification("Drone type is required".to_string())
        )?;
        
        let payload_capacity = self.payload_capacity.unwrap_or_else(|| Mass::default());
        
        let dimensions = self.dimensions.unwrap_or_else(|| Dimensions::default());
        
        // Create component structures
        let components = DroneComponents {
            airframe: Airframe::default(),
            engine: Engine::default(),
            sensors: vec![],
            communication: CommunicationSystem::default(),
            weapons: None,
            payload_capacity,
        };
        
        // Create capability structures
        let capabilities = DroneCapabilities {
            autonomy: AutonomyLevel::Manual,
            control: ControlMethod::LineOfSight,
            mission: vec![MissionType::Reconnaissance],
            stealth: None,
            swarm: None,
            autonomy_level: 0, // Default autonomy level
        };
        
        // Create specification structures
        let specifications = DroneSpecifications {
            dimensions,
            performance: Performance::default(),
            range: Range::new(self.max_range),
            endurance: Endurance::default(),
            signature: None,
            mass: 0.0, // Default mass
            ceiling: 0.0, // Default ceiling
            endurance_hours: 0.0, // Default endurance
            introduction_year: 2020, // Default year
        };
        
        // Create the drone
        let drone = GenericDrone::new(
            self.name,
            self.manufacturer,
            country,
            drone_type,
            components,
            capabilities,
            specifications,
        );
        
        Ok(drone)
    }
} 