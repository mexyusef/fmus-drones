use std::fmt;

/// Represents the level of autonomy a drone has
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AutonomyLevel {
    /// Manual control only
    Manual,
    
    /// Semi-autonomous operation
    SemiAutonomous,
    
    /// Highly autonomous operation
    HighlyAutonomous,
    
    /// Fully autonomous operation
    FullyAutonomous,
}

impl fmt::Display for AutonomyLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AutonomyLevel::Manual => write!(f, "Manual"),
            AutonomyLevel::SemiAutonomous => write!(f, "Semi-Autonomous"),
            AutonomyLevel::HighlyAutonomous => write!(f, "Highly Autonomous"),
            AutonomyLevel::FullyAutonomous => write!(f, "Fully Autonomous"),
        }
    }
} 