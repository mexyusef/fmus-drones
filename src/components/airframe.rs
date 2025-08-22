use crate::core::component::{Component, TechLevel};
use crate::utils::units::{Mass, Power};
use crate::specs::dimensions::Dimensions;

/// Airframe component of a drone
#[derive(Debug, Clone)]
pub struct Airframe {
    /// Name of the airframe
    name: String,
    
    /// Physical dimensions
    dimensions: Dimensions,
    
    /// Weight of the airframe
    weight: Mass,
    
    /// Technology level
    tech_level: TechLevel,
    
    /// Description
    description: Option<String>,
}

impl Airframe {
    /// Create a new Airframe
    pub fn new(
        name: impl Into<String>,
        dimensions: Dimensions,
        weight: Mass,
        tech_level: TechLevel,
    ) -> Self {
        Self {
            name: name.into(),
            dimensions,
            weight,
            tech_level,
            description: None,
        }
    }
    
    /// Set the description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
    
    /// Get the dimensions
    pub fn dimensions(&self) -> &Dimensions {
        &self.dimensions
    }
}

impl Component for Airframe {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn weight(&self) -> Mass {
        self.weight
    }
    
    fn power_requirement(&self) -> Option<Power> {
        None // Airframes don't consume power
    }
    
    fn tech_level(&self) -> TechLevel {
        self.tech_level
    }
    
    fn description(&self) -> &str {
        self.description.as_deref().unwrap_or("No description available")
    }
}

impl Default for Airframe {
    fn default() -> Self {
        Self::new(
            "Generic Airframe",
            Dimensions::default(),
            Mass::new(10.0),
            TechLevel::Standard,
        )
    }
}