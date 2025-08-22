use std::fmt;

/// Represents the method of controlling a drone
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ControlMethod {
    /// Line-of-sight control
    LineOfSight,
    
    /// Satellite communication control
    SATCOM,
    
    /// Autonomous control
    Autonomous,
    
    /// Hybrid control (combination of methods)
    Hybrid,
    
    /// Pre-programmed control
    Preprogrammed,
    
    /// Custom control method
    Custom(String),
}

impl fmt::Display for ControlMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ControlMethod::LineOfSight => write!(f, "Line of Sight"),
            ControlMethod::SATCOM => write!(f, "Satellite Communication"),
            ControlMethod::Autonomous => write!(f, "Autonomous"),
            ControlMethod::Hybrid => write!(f, "Hybrid"),
            ControlMethod::Preprogrammed => write!(f, "Pre-programmed"),
            ControlMethod::Custom(s) => write!(f, "{}", s),
        }
    }
} 