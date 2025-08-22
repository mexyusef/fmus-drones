//! Stealth capabilities for drones

use crate::core::component::TechLevel;
use crate::core::capability::Capability;

/// Stealth capability of a drone
#[derive(Debug, Clone)]
pub struct StealthCapability {
    /// Radar cross section reduction level
    pub radar_reduction: StealthLevel,
    
    /// Infrared signature reduction level
    pub ir_reduction: StealthLevel,
    
    /// Visual signature reduction level
    pub visual_reduction: StealthLevel,
    
    /// Acoustic signature reduction level
    pub acoustic_reduction: StealthLevel,
    
    /// Technology level of stealth systems
    pub tech_level: TechLevel,
}

/// Level of stealth capability
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StealthLevel {
    /// No stealth features
    None,
    
    /// Basic stealth features
    Basic,
    
    /// Moderate stealth features
    Moderate,
    
    /// Advanced stealth features
    Advanced,
    
    /// Cutting-edge stealth technology
    CuttingEdge,
}

impl StealthCapability {
    /// Create a new stealth capability
    pub fn new(
        radar_reduction: StealthLevel,
        ir_reduction: StealthLevel,
        visual_reduction: StealthLevel,
        acoustic_reduction: StealthLevel,
        tech_level: TechLevel,
    ) -> Self {
        Self {
            radar_reduction,
            ir_reduction,
            visual_reduction,
            acoustic_reduction,
            tech_level,
        }
    }
    
    /// Get overall stealth rating (0-100)
    pub fn overall_rating(&self) -> u8 {
        let radar_score = self.radar_reduction as u8 * 25;
        let ir_score = self.ir_reduction as u8 * 20;
        let visual_score = self.visual_reduction as u8 * 15;
        let acoustic_score = self.acoustic_reduction as u8 * 10;
        
        (radar_score + ir_score + visual_score + acoustic_score).min(100)
    }
    
    /// Check if drone has significant stealth capability
    pub fn is_stealthy(&self) -> bool {
        self.overall_rating() > 30
    }
}

impl Capability for StealthCapability {
    fn name(&self) -> &str {
        "Stealth"
    }
    
    fn description(&self) -> &str {
        "Reduces detectability across multiple signature domains"
    }
    
    fn tech_level(&self) -> TechLevel {
        self.tech_level
    }
}

impl Default for StealthCapability {
    fn default() -> Self {
        Self::new(
            StealthLevel::None,
            StealthLevel::None,
            StealthLevel::None,
            StealthLevel::None,
            TechLevel::Basic,
        )
    }
}
