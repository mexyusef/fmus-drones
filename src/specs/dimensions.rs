use crate::utils::units::{Length, LengthUnit};

/// Physical dimensions of a drone
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dimensions {
    /// Length of the drone
    pub length: Length,
    
    /// Wingspan of the drone
    pub wingspan: Length,
    
    /// Height of the drone
    pub height: Length,
}

impl Dimensions {
    /// Create new dimensions
    pub fn new(length: Length, wingspan: Length, height: Length) -> Self {
        Self { length, wingspan, height }
    }
    
    /// Calculate the frontal area of the drone (approximate)
    pub fn frontal_area(&self) -> f64 {
        self.height.as_meters() * self.wingspan.as_meters()
    }
}

impl Default for Dimensions {
    fn default() -> Self {
        Self {
            length: Length::new(0.0, LengthUnit::Meter),
            wingspan: Length::new(0.0, LengthUnit::Meter),
            height: Length::new(0.0, LengthUnit::Meter),
        }
    }
} 