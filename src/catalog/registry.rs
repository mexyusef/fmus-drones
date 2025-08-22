//! Registry for storing and retrieving drone models
//!
//! This module provides a centralized registry for drone models and their metadata

use crate::core::drone::{Drone, GenericDrone};
use crate::error::{DroneError, DroneResult};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// A registry for storing and retrieving drone models
#[derive(Default)]
pub struct DroneRegistry {
    drones: HashMap<String, GenericDrone>,
}

impl DroneRegistry {
    /// Create a new, empty drone registry
    pub fn new() -> Self {
        Self {
            drones: HashMap::new(),
        }
    }
    
    /// Register a drone model with the registry
    pub fn register(&mut self, drone: GenericDrone) -> DroneResult<()> {
        let id = drone.id().to_string();
        // Allow overwriting existing entries for testing purposes
        self.drones.insert(id, drone);
        Ok(())
    }
    
    /// Get a drone model by ID
    pub fn get(&self, id: &str) -> Option<&GenericDrone> {
        self.drones.get(id)
    }
    
    /// Get all registered drones
    pub fn all(&self) -> Vec<&GenericDrone> {
        self.drones.values().collect()
    }
    
    /// Count of registered drones
    pub fn count(&self) -> usize {
        self.drones.len()
    }
    
    /// Remove a drone from the registry
    pub fn remove(&mut self, id: &str) -> Option<GenericDrone> {
        self.drones.remove(id)
    }
}

// Global drone registry
lazy_static::lazy_static! {
    static ref GLOBAL_REGISTRY: Arc<RwLock<DroneRegistry>> = Arc::new(RwLock::new(DroneRegistry::new()));
}

/// Get the global drone registry
pub fn global_registry() -> Arc<RwLock<DroneRegistry>> {
    GLOBAL_REGISTRY.clone()
}

/// Register a drone with the global registry
pub fn register_drone(drone: GenericDrone) -> DroneResult<()> {
    let mut registry = GLOBAL_REGISTRY.write().map_err(|_| DroneError::GenericError("Failed to acquire write lock".to_string()))?;
    registry.register(drone)
}

/// Initialize the global registry with known drones
pub fn initialize_global_registry() -> DroneResult<()> {
    // Register US drones
    for drone in crate::catalog::us::all_us_drones()? {
        register_drone(drone)?;
    }

    // Register Turkish drones
    for drone in crate::catalog::turkiye::all_turkish_drones()? {
        register_drone(drone)?;
    }

    // Register Chinese drones
    for drone in crate::catalog::china::all_chinese_drones()? {
        register_drone(drone)?;
    }

    Ok(())
}