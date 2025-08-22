//! Geographic utilities and types

use std::fmt;

/// Country of origin for drones
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Country {
    /// United States of America
    USA,
    
    /// Turkey
    Turkiye,
    
    /// Russia
    Russia,
    
    /// China
    China,
    
    /// Ukraine
    Ukraine,
    
    /// Iran
    Iran,
    
    /// Israel
    Israel,
    
    /// France
    France,
    
    /// United Kingdom
    UK,
    
    /// India
    India,
    
    /// South Korea
    SouthKorea,
    
    /// Other country
    Other,
}

impl fmt::Display for Country {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Country::USA => write!(f, "United States"),
            Country::Turkiye => write!(f, "Türkiye"),
            Country::Russia => write!(f, "Russia"),
            Country::China => write!(f, "China"),
            Country::Ukraine => write!(f, "Ukraine"),
            Country::Iran => write!(f, "Iran"),
            Country::Israel => write!(f, "Israel"),
            Country::France => write!(f, "France"),
            Country::UK => write!(f, "United Kingdom"),
            Country::India => write!(f, "India"),
            Country::SouthKorea => write!(f, "South Korea"),
            Country::Other => write!(f, "Other"),
        }
    }
}

/// Geographical coordinates
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coordinates {
    /// Latitude in degrees
    pub latitude: f64,
    
    /// Longitude in degrees
    pub longitude: f64,
}

impl Coordinates {
    /// Create new coordinates
    pub fn new(latitude: f64, longitude: f64) -> Self {
        Self { latitude, longitude }
    }
    
    /// Calculate distance to another set of coordinates (in kilometers)
    pub fn distance_to(&self, other: &Coordinates) -> f64 {
        // Haversine formula for calculating distance between two points on the earth
        const EARTH_RADIUS: f64 = 6371.0; // in km
        
        let lat1 = self.latitude.to_radians();
        let lat2 = other.latitude.to_radians();
        let delta_lat = (other.latitude - self.latitude).to_radians();
        let delta_lon = (other.longitude - self.longitude).to_radians();
        
        let a = (delta_lat / 2.0).sin().powi(2) +
                lat1.cos() * lat2.cos() * (delta_lon / 2.0).sin().powi(2);
        let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
        
        EARTH_RADIUS * c
    }
} 