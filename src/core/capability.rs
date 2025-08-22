use crate::core::component::TechLevel;

/// Represents a functional capability of a drone
pub trait Capability {
    /// Returns the name of the capability
    fn name(&self) -> &str;
    
    /// Returns a description of the capability
    fn description(&self) -> &str;
    
    /// Returns the technology level of the capability
    fn tech_level(&self) -> TechLevel;
}

/// A basic implementation of a capability
#[derive(Debug, Clone)]
pub struct BasicCapability {
    /// Name of the capability
    name: String,
    
    /// Description of the capability
    description: String,
    
    /// Technology level
    tech_level: TechLevel,
}

impl BasicCapability {
    /// Create a new BasicCapability
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        tech_level: TechLevel,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            tech_level,
        }
    }
}

impl Capability for BasicCapability {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn description(&self) -> &str {
        &self.description
    }
    
    fn tech_level(&self) -> TechLevel {
        self.tech_level
    }
}

/// Trait for providing capabilities to drones
pub trait CapabilityProvider {
    /// Returns the name of the provider
    fn name(&self) -> &str;
    
    /// Returns a description of the provider
    fn description(&self) -> &str;
    
    /// Creates a capability
    fn create_capability(&self, config: &str) -> Box<dyn Capability>;
} 