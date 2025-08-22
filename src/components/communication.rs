use std::fmt;
use crate::core::component::{Component, TechLevel};
use crate::utils::units::{Mass, Power, PowerUnit, Distance};

/// Types of communication systems used on drones
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommunicationType {
    /// Radio frequency communication
    Radio,
    
    /// Satellite communication
    Satellite,
    
    /// Line-of-sight data link
    LineOfSight,
    
    /// Mesh network
    MeshNetwork,
    
    /// Laser communication
    Laser,
    
    /// Other communication type
    Custom(String),
}

impl fmt::Display for CommunicationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommunicationType::Radio => write!(f, "Radio"),
            CommunicationType::Satellite => write!(f, "Satellite"),
            CommunicationType::LineOfSight => write!(f, "Line-of-Sight"),
            CommunicationType::MeshNetwork => write!(f, "Mesh Network"),
            CommunicationType::Laser => write!(f, "Laser Communication"),
            CommunicationType::Custom(s) => write!(f, "{}", s),
        }
    }
}

/// Communication system component of a drone
#[derive(Debug, Clone)]
pub struct CommunicationSystem {
    /// Name of the communication system
    name: String,
    
    /// Communication type
    comm_type: CommunicationType,
    
    /// Weight of the communication system
    weight: Mass,
    
    /// Power consumption
    power: Power,
    
    /// Maximum range
    range: Distance,
    
    /// Technology level
    tech_level: TechLevel,
    
    /// Description
    description: Option<String>,
}

impl CommunicationSystem {
    /// Create a new CommunicationSystem
    pub fn new(
        name: impl Into<String>,
        comm_type: CommunicationType,
        weight: Mass,
        power: Power,
        range: Distance,
        tech_level: TechLevel,
    ) -> Self {
        Self {
            name: name.into(),
            comm_type,
            weight,
            power,
            range,
            tech_level,
            description: None,
        }
    }
    
    /// Create a radio communication system
    pub fn radio(name: impl Into<String>) -> Self {
        Self::new(
            name,
            CommunicationType::Radio,
            Mass::new(2.0), // 2 kg, typical weight
            Power::new(10.0, PowerUnit::Watt),
            Distance::new(100.0), // 100 km range
            TechLevel::Standard,
        )
    }
    
    /// Create a satellite communication system
    pub fn satellite(name: impl Into<String>) -> Self {
        Self::new(
            name,
            CommunicationType::Satellite,
            Mass::new(5.0), // 5 kg, typical weight
            Power::new(50.0, PowerUnit::Watt),
            Distance::new(10000.0), // 10,000 km range (global)
            TechLevel::Advanced,
        )
    }
    
    /// Set the description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
    
    /// Get the communication type
    pub fn comm_type(&self) -> &CommunicationType {
        &self.comm_type
    }
    
    /// Get the range
    pub fn range(&self) -> Distance {
        self.range
    }
}

impl Component for CommunicationSystem {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn weight(&self) -> Mass {
        self.weight
    }
    
    fn power_requirement(&self) -> Option<Power> {
        Some(self.power)
    }
    
    fn tech_level(&self) -> TechLevel {
        self.tech_level
    }
    
    fn description(&self) -> &str {
        self.description.as_deref().unwrap_or("No description available")
    }
}

impl Default for CommunicationSystem {
    fn default() -> Self {
        Self::radio("Generic Radio System")
    }
}