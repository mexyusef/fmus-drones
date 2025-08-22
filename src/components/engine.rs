use std::fmt;
use crate::core::component::{Component, TechLevel};
use crate::utils::units::{Mass, Power, PowerUnit};

/// Engine types for drones
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineType {
    /// Jet engine
    Jet,
    
    /// Turboprop engine
    Turboprop,
    
    /// Propeller engine (e.g., piston engine)
    Propeller,
    
    /// Electric motor
    Electric,
    
    /// Hybrid power system
    Hybrid,
    
    /// Rocket engine
    Rocket,
    
    /// No engine (e.g., glider)
    None,
}

impl fmt::Display for EngineType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineType::Jet => write!(f, "Jet"),
            EngineType::Turboprop => write!(f, "Turboprop"),
            EngineType::Propeller => write!(f, "Propeller"),
            EngineType::Electric => write!(f, "Electric"),
            EngineType::Hybrid => write!(f, "Hybrid"),
            EngineType::Rocket => write!(f, "Rocket"),
            EngineType::None => write!(f, "None"),
        }
    }
}

/// Engine component of a drone
#[derive(Debug, Clone)]
pub struct Engine {
    /// Name of the engine
    name: String,
    
    /// Engine type
    engine_type: EngineType,
    
    /// Power output
    power: Power,
    
    /// Weight of the engine
    weight: Mass,
    
    /// Technology level
    tech_level: TechLevel,
    
    /// Description
    description: Option<String>,
}

impl Engine {
    /// Create a new Engine
    pub fn new(
        name: impl Into<String>,
        engine_type: EngineType,
        power: Power,
        weight: Mass,
        tech_level: TechLevel,
    ) -> Self {
        Self {
            name: name.into(),
            engine_type,
            power,
            weight,
            tech_level,
            description: None,
        }
    }
    
    /// Create a turboprop engine
    pub fn turboprop(name: impl Into<String>, power: Power) -> Self {
        Self::new(
            name,
            EngineType::Turboprop,
            power,
            Mass::new(power.as_kilowatts() * 0.5), // Approximate weight based on power
            TechLevel::Standard,
        )
    }
    
    /// Create an electric engine
    pub fn electric(name: impl Into<String>, power: Power) -> Self {
        Self::new(
            name,
            EngineType::Electric,
            power,
            Mass::new(power.as_kilowatts() * 0.3), // Electric engines are lighter
            TechLevel::Advanced,
        )
    }
    
    /// Create a custom engine
    pub fn custom(name: impl Into<String>) -> Self {
        Self::new(
            name,
            EngineType::Hybrid,
            Power::new(100.0, PowerUnit::Kilowatt),
            Mass::new(50.0),
            TechLevel::Experimental,
        )
    }
    
    /// Set the description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
    
    /// Get the engine type
    pub fn engine_type(&self) -> EngineType {
        self.engine_type
    }
    
    /// Get the power output
    pub fn power(&self) -> Power {
        self.power
    }
}

impl Component for Engine {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn weight(&self) -> Mass {
        self.weight
    }
    
    fn power_requirement(&self) -> Option<Power> {
        None // Engines produce power, they don't consume it
    }
    
    fn tech_level(&self) -> TechLevel {
        self.tech_level
    }
    
    fn description(&self) -> &str {
        self.description.as_deref().unwrap_or("No description available")
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::electric("Generic Electric Motor", Power::new(5.0, PowerUnit::Kilowatt))
    }
}