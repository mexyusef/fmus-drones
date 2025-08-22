//! Swarm capabilities for drones

use crate::core::component::TechLevel;
use crate::core::capability::Capability;

/// Swarm capability of a drone
#[derive(Debug, Clone)]
pub struct SwarmCapability {
    /// Maximum number of drones that can coordinate
    pub max_swarm_size: u32,
    
    /// Communication range for swarm coordination
    pub coordination_range: f64, // in kilometers
    
    /// Swarm intelligence level
    pub intelligence_level: SwarmIntelligence,
    
    /// Technology level of swarm systems
    pub tech_level: TechLevel,
    
    /// Supported swarm behaviors
    pub behaviors: Vec<SwarmBehavior>,
}

/// Level of swarm intelligence
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SwarmIntelligence {
    /// Basic formation flying
    Basic,
    
    /// Coordinated movement patterns
    Coordinated,
    
    /// Adaptive behavior based on environment
    Adaptive,
    
    /// Emergent collective intelligence
    Emergent,
    
    /// AI-driven swarm behavior
    AIDriven,
}

/// Types of swarm behaviors
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwarmBehavior {
    /// Formation flying
    Formation,
    
    /// Distributed search patterns
    DistributedSearch,
    
    /// Coordinated attack
    CoordinatedAttack,
    
    /// Area denial
    AreaDenial,
    
    /// Reconnaissance grid
    ReconGrid,
    
    /// Adaptive clustering
    AdaptiveClustering,
    
    /// Self-healing formation
    SelfHealing,
    
    /// Dynamic role assignment
    DynamicRoles,
}

impl SwarmCapability {
    /// Create a new swarm capability
    pub fn new(
        max_swarm_size: u32,
        coordination_range: f64,
        intelligence_level: SwarmIntelligence,
        tech_level: TechLevel,
        behaviors: Vec<SwarmBehavior>,
    ) -> Self {
        Self {
            max_swarm_size,
            coordination_range,
            intelligence_level,
            tech_level,
            behaviors,
        }
    }
    
    /// Get swarm effectiveness rating (0-100)
    pub fn effectiveness_rating(&self) -> u8 {
        let size_score = (self.max_swarm_size.min(100) as f64 / 100.0 * 30.0) as u8;
        let range_score = (self.coordination_range.min(50.0) / 50.0 * 25.0) as u8;
        let intelligence_score = self.intelligence_level as u8 * 15;
        let behavior_score = (self.behaviors.len().min(8) * 5) as u8;
        
        (size_score + range_score + intelligence_score + behavior_score).min(100)
    }
    
    /// Check if drone can participate in large swarms
    pub fn supports_large_swarms(&self) -> bool {
        self.max_swarm_size >= 10
    }
    
    /// Check if drone has advanced swarm behaviors
    pub fn has_advanced_behaviors(&self) -> bool {
        self.behaviors.contains(&SwarmBehavior::AdaptiveClustering) ||
        self.behaviors.contains(&SwarmBehavior::SelfHealing) ||
        self.behaviors.contains(&SwarmBehavior::DynamicRoles)
    }
}

impl Capability for SwarmCapability {
    fn name(&self) -> &str {
        "Swarm Coordination"
    }
    
    fn description(&self) -> &str {
        "Enables coordination and collective behavior with other drones"
    }
    
    fn tech_level(&self) -> TechLevel {
        self.tech_level
    }
}

impl Default for SwarmCapability {
    fn default() -> Self {
        Self::new(
            1,
            1.0,
            SwarmIntelligence::Basic,
            TechLevel::Basic,
            vec![SwarmBehavior::Formation],
        )
    }
}
