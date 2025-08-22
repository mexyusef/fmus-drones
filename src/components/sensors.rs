use std::fmt;
use crate::core::component::{Component, TechLevel};
use crate::utils::units::{Mass, Power, PowerUnit};

/// Types of sensors used on drones
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SensorType {
    /// Electro-optical / infrared camera
    ElectroOptical,
    
    /// Radar system
    Radar,
    
    /// LiDAR system
    LiDAR,
    
    /// Signals intelligence
    SIGINT,
    
    /// Electronic intelligence
    ELINT,
    
    /// Synthetic aperture radar
    SAR,
    
    /// Multi-spectral imaging
    MultiSpectral,
    
    /// Hyperspectral imaging
    HyperSpectral,
    
    /// Other sensor type
    Custom(String),
}

impl fmt::Display for SensorType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SensorType::ElectroOptical => write!(f, "Electro-Optical/IR"),
            SensorType::Radar => write!(f, "Radar"),
            SensorType::LiDAR => write!(f, "LiDAR"),
            SensorType::SIGINT => write!(f, "SIGINT"),
            SensorType::ELINT => write!(f, "ELINT"),
            SensorType::SAR => write!(f, "Synthetic Aperture Radar"),
            SensorType::MultiSpectral => write!(f, "Multi-spectral Imaging"),
            SensorType::HyperSpectral => write!(f, "Hyper-spectral Imaging"),
            SensorType::Custom(s) => write!(f, "{}", s),
        }
    }
}

/// Sensor component of a drone
#[derive(Debug, Clone)]
pub struct Sensor {
    /// Name of the sensor
    name: String,
    
    /// Sensor type
    sensor_type: SensorType,
    
    /// Weight of the sensor
    weight: Mass,
    
    /// Power consumption
    power: Power,
    
    /// Technology level
    tech_level: TechLevel,
    
    /// Description
    description: Option<String>,
}

impl Sensor {
    /// Create a new Sensor
    pub fn new(
        name: impl Into<String>,
        sensor_type: SensorType,
        weight: Mass,
        power: Power,
        tech_level: TechLevel,
    ) -> Self {
        Self {
            name: name.into(),
            sensor_type,
            weight,
            power,
            tech_level,
            description: None,
        }
    }
    
    /// Create an electro-optical sensor
    pub fn electro_optical(name: impl Into<String>) -> Self {
        Self::new(
            name,
            SensorType::ElectroOptical,
            Mass::new(5.0), // 5 kg, typical weight
            Power::new(50.0, PowerUnit::Watt),
            TechLevel::Standard,
        )
    }
    
    /// Create a radar sensor
    pub fn radar(name: impl Into<String>) -> Self {
        Self::new(
            name,
            SensorType::Radar,
            Mass::new(20.0), // 20 kg, typical weight
            Power::new(200.0, PowerUnit::Watt),
            TechLevel::Advanced,
        )
    }
    
    /// Create a LiDAR sensor
    pub fn lidar(name: impl Into<String>) -> Self {
        Self::new(
            name,
            SensorType::LiDAR,
            Mass::new(15.0), // 15 kg, typical weight
            Power::new(120.0, PowerUnit::Watt),
            TechLevel::Advanced,
        )
    }
    
    /// Set the description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
    
    /// Get the sensor type
    pub fn sensor_type(&self) -> &SensorType {
        &self.sensor_type
    }
}

impl Component for Sensor {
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