use crate::utils::units::{Mass, Power};

/// Represents a technology level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TechLevel {
    /// Basic technology
    Basic,
    
    /// Standard military technology
    Standard,
    
    /// Advanced military technology
    Advanced,
    
    /// Cutting-edge technology
    CuttingEdge,
    
    /// Experimental technology
    Experimental,
}

/// Represents a physical component of a drone
pub trait Component {
    /// Returns the name of the component
    fn name(&self) -> &str;
    
    /// Returns the weight of the component
    fn weight(&self) -> Mass;
    
    /// Returns the power requirement of the component, if any
    fn power_requirement(&self) -> Option<Power>;
    
    /// Returns the technology level of the component
    fn tech_level(&self) -> TechLevel;
    
    /// Returns a description of the component
    fn description(&self) -> &str {
        "No description available"
    }
}

/// A component with a fixed weight
#[derive(Debug, Clone)]
pub struct BasicComponent {
    /// Name of the component
    name: String,
    
    /// Weight of the component
    weight: Mass,
    
    /// Power requirement of the component
    power: Option<Power>,
    
    /// Technology level
    tech_level: TechLevel,
    
    /// Description
    description: Option<String>,
}

impl BasicComponent {
    /// Create a new BasicComponent
    pub fn new(
        name: impl Into<String>,
        weight: Mass,
        power: Option<Power>,
        tech_level: TechLevel,
    ) -> Self {
        Self {
            name: name.into(),
            weight,
            power,
            tech_level,
            description: None,
        }
    }
    
    /// Set the description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl Component for BasicComponent {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn weight(&self) -> Mass {
        self.weight
    }
    
    fn power_requirement(&self) -> Option<Power> {
        self.power
    }
    
    fn tech_level(&self) -> TechLevel {
        self.tech_level
    }
    
    fn description(&self) -> &str {
        self.description.as_deref().unwrap_or("No description available")
    }
} 