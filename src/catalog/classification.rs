//! Classification system for categorizing drones
//!
//! This module provides various classification schemes for drones based on
//! their capabilities, size, purpose, and other characteristics.

use crate::core::drone::Drone;
use crate::types::DroneType;
use crate::capabilities::autonomy::AutonomyLevel;
use std::fmt;

/// Classification of drones by size
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SizeClass {
    /// Micro drones (< 2kg)
    Micro,
    /// Small drones (2-20kg)
    Small,
    /// Medium drones (20-150kg)
    Medium,
    /// Large drones (150-600kg)
    Large,
    /// Heavy drones (> 600kg)
    Heavy,
}

impl fmt::Display for SizeClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SizeClass::Micro => write!(f, "Micro"),
            SizeClass::Small => write!(f, "Small"),
            SizeClass::Medium => write!(f, "Medium"),
            SizeClass::Large => write!(f, "Large"),
            SizeClass::Heavy => write!(f, "Heavy"),
        }
    }
}

/// Classification of drones by their primary purpose
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PurposeClass {
    /// Intelligence, Surveillance, and Reconnaissance
    ISR,
    /// Combat operations
    Combat,
    /// Electronic warfare
    ElectronicWarfare,
    /// Logistics and supply
    Logistics,
    /// Communications relay
    Communications,
    /// Search and rescue operations
    SearchAndRescue,
    /// Training purposes
    Training,
    /// Multi-purpose platforms
    MultiPurpose,
}

impl fmt::Display for PurposeClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PurposeClass::ISR => write!(f, "ISR"),
            PurposeClass::Combat => write!(f, "Combat"),
            PurposeClass::ElectronicWarfare => write!(f, "Electronic Warfare"),
            PurposeClass::Logistics => write!(f, "Logistics"),
            PurposeClass::Communications => write!(f, "Communications"),
            PurposeClass::SearchAndRescue => write!(f, "Search and Rescue"),
            PurposeClass::Training => write!(f, "Training"),
            PurposeClass::MultiPurpose => write!(f, "Multi-Purpose"),
        }
    }
}

/// Determine the size class of a drone based on its mass
pub fn classify_by_size(drone: &dyn Drone) -> SizeClass {
    let mass = drone.specifications().mass_kg();
    
    match mass {
        m if m < 2.0 => SizeClass::Micro,
        m if m < 20.0 => SizeClass::Small,
        m if m < 150.0 => SizeClass::Medium,
        m if m < 5000.0 => SizeClass::Large, // Increased threshold to include MQ-9 class drones
        _ => SizeClass::Heavy,
    }
}

/// Determine the primary purpose of a drone based on its capabilities
pub fn classify_by_purpose(drone: &dyn Drone) -> PurposeClass {
    // Check drone type first for obvious classifications
    match drone.drone_type() {
        DroneType::UCAV => PurposeClass::Combat,
        DroneType::Recon => PurposeClass::ISR,
        DroneType::Cargo => PurposeClass::Logistics,
        DroneType::Naval => PurposeClass::MultiPurpose,
        DroneType::Loitering => PurposeClass::Combat,
        DroneType::MultiRole => PurposeClass::MultiPurpose,
        DroneType::Experimental => PurposeClass::MultiPurpose,
        DroneType::Custom(_) => PurposeClass::MultiPurpose,
    }
}

/// Full classification record for a drone
pub struct DroneClassification {
    pub drone_id: String,
    pub drone_type: DroneType,
    pub size_class: SizeClass,
    pub purpose_class: PurposeClass,
    pub autonomy_level: AutonomyLevel,
    pub generation: u8,
    pub tags: Vec<String>,
}

impl DroneClassification {
    /// Create a new classification record for a drone
    pub fn new(drone: &impl Drone) -> Self {
        Self {
            drone_id: drone.id().to_string(),
            drone_type: drone.drone_type().clone(),
            size_class: classify_by_size(drone),
            purpose_class: classify_by_purpose(drone),
            autonomy_level: match drone.capabilities().autonomy_level() {
                0 => AutonomyLevel::Manual,
                1 => AutonomyLevel::SemiAutonomous,
                2 => AutonomyLevel::HighlyAutonomous,
                _ => AutonomyLevel::FullyAutonomous,
            },
            generation: determine_generation(drone),
            tags: generate_tags(drone),
        }
    }
}

/// Determine the technological generation of a drone
fn determine_generation(drone: &impl Drone) -> u8 {
    // This is a simplified implementation
    // A real implementation would use more sophisticated criteria
    
    let autonomy = drone.capabilities().autonomy_level() as u8;
    let year = drone.specifications().introduction_year();
    
    match (year, autonomy) {
        (y, _) if y >= 2020 => 5,
        (y, a) if y >= 2010 && a >= 3 => 4,
        (y, _) if y >= 2000 => 3,
        (y, _) if y >= 1990 => 2,
        _ => 1,
    }
}

/// Generate classification tags for a drone
pub fn generate_tags(drone: &dyn Drone) -> Vec<String> {
    let mut tags = Vec::new();
    
    // Add tags based on drone characteristics
    if drone.has_stealth_capability() {
        tags.push("stealth".to_string());
    }
    
    if drone.specifications().endurance_hours() > 24.0 {
        tags.push("long-endurance".to_string());
    }
    
    if drone.specifications().ceiling_m() > 15000.0 {
        tags.push("high-altitude".to_string());
    }
    
    // Add more tags based on other characteristics
    
    tags
} 