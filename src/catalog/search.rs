//! Search functionality for the drone catalog
//!
//! This module provides various search capabilities for finding drones based on
//! different criteria such as capabilities, specifications, and classifications.

use crate::core::drone::{Drone, GenericDrone};
use crate::catalog::classification::{SizeClass, PurposeClass};
use crate::types::DroneType;
use crate::capabilities::autonomy::AutonomyLevel;
use crate::error::DroneResult;
use crate::catalog::registry::global_registry;
use crate::utils::geo::Country;

/// Search criteria for finding drones
#[derive(Default, Clone)]
pub struct SearchCriteria {
    /// Name pattern to match (case-insensitive, substring)
    pub name_pattern: Option<String>,
    /// Specific drone types to include
    pub drone_types: Option<Vec<DroneType>>,
    /// Size classes to include
    pub size_classes: Option<Vec<SizeClass>>,
    /// Purpose classes to include
    pub purpose_classes: Option<Vec<PurposeClass>>,
    /// Minimum autonomy level
    pub min_autonomy_level: Option<AutonomyLevel>,
    /// Countries of origin
    pub countries: Option<Vec<Country>>,
    /// Minimum endurance in hours
    pub min_endurance_hours: Option<f64>,
    /// Maximum mass in kg
    pub max_mass_kg: Option<f64>,
    /// Minimum range in km
    pub min_range_km: Option<f64>,
    /// Introduction year range (min, max)
    pub year_range: Option<(u16, u16)>,
    /// Must have weapons capability
    pub has_weapons: Option<bool>,
    /// Must have stealth capability
    pub has_stealth: Option<bool>,
    /// Must have VTOL capability
    pub has_vtol: Option<bool>,
    /// Tags to match (any)
    pub tags: Option<Vec<String>>,
}

impl SearchCriteria {
    /// Create a new empty search criteria
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Set the name pattern to search for
    pub fn with_name_pattern(mut self, pattern: impl Into<String>) -> Self {
        self.name_pattern = Some(pattern.into());
        self
    }
    
    /// Set the drone types to include
    pub fn with_drone_types(mut self, types: Vec<DroneType>) -> Self {
        self.drone_types = Some(types);
        self
    }
    
    /// Set the size classes to include
    pub fn with_size_classes(mut self, sizes: Vec<SizeClass>) -> Self {
        self.size_classes = Some(sizes);
        self
    }
    
    /// Set the purpose classes to include
    pub fn with_purpose_classes(mut self, purposes: Vec<PurposeClass>) -> Self {
        self.purpose_classes = Some(purposes);
        self
    }
    
    /// Set the minimum autonomy level
    pub fn with_min_autonomy_level(mut self, level: AutonomyLevel) -> Self {
        self.min_autonomy_level = Some(level);
        self
    }
    
    /// Set the countries of origin
    pub fn with_countries(mut self, countries: Vec<Country>) -> Self {
        self.countries = Some(countries);
        self
    }
    
    /// Set the minimum endurance in hours
    pub fn with_min_endurance_hours(mut self, hours: f64) -> Self {
        self.min_endurance_hours = Some(hours);
        self
    }
    
    /// Set the maximum mass in kg
    pub fn with_max_mass_kg(mut self, kg: f64) -> Self {
        self.max_mass_kg = Some(kg);
        self
    }
    
    /// Set the minimum range in km
    pub fn with_min_range_km(mut self, km: f64) -> Self {
        self.min_range_km = Some(km);
        self
    }
    
    /// Set the introduction year range
    pub fn with_year_range(mut self, min: u16, max: u16) -> Self {
        self.year_range = Some((min, max));
        self
    }
    
    /// Set whether the drone must have weapons
    pub fn with_weapons(mut self, has_weapons: bool) -> Self {
        self.has_weapons = Some(has_weapons);
        self
    }
    
    /// Set whether the drone must have stealth capability
    pub fn with_stealth(mut self, has_stealth: bool) -> Self {
        self.has_stealth = Some(has_stealth);
        self
    }
    
    /// Set whether the drone must have VTOL capability
    pub fn with_vtol(mut self, has_vtol: bool) -> Self {
        self.has_vtol = Some(has_vtol);
        self
    }
    
    /// Set tags to match
    pub fn with_tags(mut self, tags: Vec<String>) -> Self {
        self.tags = Some(tags);
        self
    }
}

/// Search for drones matching the given criteria
pub fn search(criteria: &SearchCriteria) -> DroneResult<Vec<Box<dyn Drone>>> {
    let registry_guard = global_registry();
    let registry = registry_guard.read().unwrap();
    let all_drones: Vec<GenericDrone> = registry.all().into_iter().cloned().collect();
    drop(registry); // Release the lock early

    let mut results: Vec<Box<dyn Drone>> = Vec::new();

    for drone in &all_drones {
        if matches_criteria(drone, criteria) {
            results.push(Box::new(drone.clone()) as Box<dyn Drone>);
        }
    }
    
    Ok(results)
}

/// Check if a drone matches the search criteria
fn matches_criteria(drone: &dyn Drone, criteria: &SearchCriteria) -> bool {
    // Name pattern matching
    if let Some(ref pattern) = criteria.name_pattern {
        if !drone.name().to_lowercase().contains(&pattern.to_lowercase()) {
            return false;
        }
    }
    
    // Drone type matching
    if let Some(ref types) = criteria.drone_types {
        if !types.contains(&drone.drone_type()) {
            return false;
        }
    }
    
    // Size class matching
    if let Some(ref sizes) = criteria.size_classes {
        let drone_size = crate::catalog::classification::classify_by_size(drone);
        if !sizes.contains(&drone_size) {
            return false;
        }
    }
    
    // Purpose class matching
    if let Some(ref purposes) = criteria.purpose_classes {
        let drone_purpose = crate::catalog::classification::classify_by_purpose(drone);
        if !purposes.contains(&drone_purpose) {
            return false;
        }
    }
    
    // Autonomy level matching
    if let Some(min_level) = criteria.min_autonomy_level {
        if drone.capabilities().autonomy_level() < min_level as u8 {
            return false;
        }
    }
    
    // Country matching
    if let Some(ref countries) = criteria.countries {
        if !countries.contains(&drone.country_of_origin()) {
            return false;
        }
    }
    
    // Endurance matching
    if let Some(min_hours) = criteria.min_endurance_hours {
        if drone.specifications().endurance_hours() < min_hours {
            return false;
        }
    }
    
    // Mass matching
    if let Some(max_kg) = criteria.max_mass_kg {
        if drone.specifications().mass_kg() > max_kg {
            return false;
        }
    }
    
    // Range matching
    if let Some(min_km) = criteria.min_range_km {
        if drone.specifications().range_km() < min_km {
            return false;
        }
    }
    
    // Year range matching
    if let Some((min_year, max_year)) = criteria.year_range {
        let year = drone.specifications().introduction_year();
        if year < min_year || year > max_year {
            return false;
        }
    }
    
    // Weapons capability matching
    if let Some(has_weapons) = criteria.has_weapons {
        if drone.has_weapon_systems() != has_weapons {
            return false;
        }
    }
    
    // Stealth capability matching
    if let Some(has_stealth) = criteria.has_stealth {
        if drone.has_stealth_capability() != has_stealth {
            return false;
        }
    }
    
    // VTOL capability matching
    if let Some(has_vtol) = criteria.has_vtol {
        if drone.has_vtol_capability() != has_vtol {
            return false;
        }
    }
    
    // Tag matching
    if let Some(ref tags) = criteria.tags {
        let drone_tags = crate::catalog::classification::generate_tags(drone);
        let has_matching_tag = tags.iter().any(|tag| drone_tags.contains(tag));
        if !has_matching_tag {
            return false;
        }
    }
    
    // If we made it here, the drone matches all criteria
    true
}

/// Quick search for drones by name (convenience function)
pub fn search_by_name(name_pattern: &str) -> DroneResult<Vec<Box<dyn Drone>>> {
    let criteria = SearchCriteria::new().with_name_pattern(name_pattern);
    search(&criteria)
}

/// Quick search for drones by country (convenience function)
pub fn search_by_country(country: Country) -> DroneResult<Vec<Box<dyn Drone>>> {
    let criteria = SearchCriteria::new().with_countries(vec![country]);
    search(&criteria)
}

/// Quick search for drones by type (convenience function)
pub fn search_by_type(drone_type: DroneType) -> DroneResult<Vec<Box<dyn Drone>>> {
    let criteria = SearchCriteria::new().with_drone_types(vec![drone_type]);
    search(&criteria)
} 