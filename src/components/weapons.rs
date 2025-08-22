use std::fmt;
use crate::core::component::{Component, TechLevel};
use crate::utils::units::{Mass, Power, PowerUnit};

/// Types of weapons used on drones
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WeaponType {
    /// Air-to-ground missile
    AGM,
    
    /// Air-to-air missile
    AAM,
    
    /// Guided bomb
    GuidedBomb,
    
    /// Unguided bomb
    UnGuidedBomb,
    
    /// Machine gun / cannon
    Gun,
    
    /// Rocket pod
    Rocket,
    
    /// Loitering munition (drone itself is a weapon)
    LoiteringMunition,
    
    /// Other weapon type
    Custom(String),
}

impl fmt::Display for WeaponType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WeaponType::AGM => write!(f, "Air-to-Ground Missile"),
            WeaponType::AAM => write!(f, "Air-to-Air Missile"),
            WeaponType::GuidedBomb => write!(f, "Guided Bomb"),
            WeaponType::UnGuidedBomb => write!(f, "Unguided Bomb"),
            WeaponType::Gun => write!(f, "Gun/Cannon"),
            WeaponType::Rocket => write!(f, "Rocket"),
            WeaponType::LoiteringMunition => write!(f, "Loitering Munition"),
            WeaponType::Custom(s) => write!(f, "{}", s),
        }
    }
}

/// Weapon component of a drone
#[derive(Debug, Clone)]
pub struct Weapon {
    /// Name of the weapon
    name: String,
    
    /// Weapon type
    weapon_type: WeaponType,
    
    /// Weight of the weapon
    weight: Mass,
    
    /// Power consumption (for targeting, etc.)
    power: Power,
    
    /// Technology level
    tech_level: TechLevel,
    
    /// Description
    description: Option<String>,
}

impl Weapon {
    /// Create a new Weapon
    pub fn new(
        name: impl Into<String>,
        weapon_type: WeaponType,
        weight: Mass,
        power: Power,
        tech_level: TechLevel,
    ) -> Self {
        Self {
            name: name.into(),
            weapon_type,
            weight,
            power,
            tech_level,
            description: None,
        }
    }
    
    /// Create a missile weapon
    pub fn missile(name: impl Into<String>) -> Self {
        Self::new(
            name,
            WeaponType::AGM,
            Mass::new(50.0), // 50 kg, typical weight
            Power::new(20.0, PowerUnit::Watt),
            TechLevel::Advanced,
        )
    }
    
    /// Create a guided bomb weapon
    pub fn bomb(name: impl Into<String>) -> Self {
        Self::new(
            name,
            WeaponType::GuidedBomb,
            Mass::new(250.0), // 250 kg, typical weight
            Power::new(15.0, PowerUnit::Watt),
            TechLevel::Standard,
        )
    }
    
    /// Set the description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
    
    /// Get the weapon type
    pub fn weapon_type(&self) -> &WeaponType {
        &self.weapon_type
    }
}

impl Component for Weapon {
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