//! Types module containing enums for drone classification
//!
//! This module defines the various drone types and classifications.

use std::fmt;

/// Classification of drones by primary purpose
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DroneType {
    /// Reconnaissance/Intelligence drone
    Recon,
    
    /// Unmanned Combat Aerial Vehicle
    UCAV,
    
    /// Loitering munition / kamikaze drone
    Loitering,
    
    /// Logistics and cargo drone
    Cargo,
    
    /// Maritime/naval drone
    Naval,
    
    /// Multi-role drone (can perform multiple mission types)
    MultiRole,
    
    /// Experimental drone
    Experimental,
    
    /// Custom drone type
    Custom(String),
}

impl fmt::Display for DroneType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DroneType::Recon => write!(f, "Reconnaissance"),
            DroneType::UCAV => write!(f, "UCAV"),
            DroneType::Loitering => write!(f, "Loitering Munition"),
            DroneType::Cargo => write!(f, "Cargo"),
            DroneType::Naval => write!(f, "Naval"),
            DroneType::MultiRole => write!(f, "Multi-Role"),
            DroneType::Experimental => write!(f, "Experimental"),
            DroneType::Custom(s) => write!(f, "{}", s),
        }
    }
}

// TODO: Implement these submodules
// pub mod recon;
// pub mod ucav;
// pub mod loitering;
// pub mod cargo;
// pub mod naval; 