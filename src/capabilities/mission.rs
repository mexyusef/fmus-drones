use std::fmt;

/// Mission types that drones can perform
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MissionType {
    /// Reconnaissance mission
    Reconnaissance,
    
    /// Surveillance mission
    Surveillance,
    
    /// Strike/attack mission
    Strike,
    
    /// Patrol mission
    Patrol,
    
    /// Delivery/logistics mission
    Delivery,
    
    /// Communication relay mission
    Communication,
    
    /// Electronic warfare mission
    ElectronicWarfare,
    
    /// Custom mission
    CustomMission(String),
}

impl fmt::Display for MissionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MissionType::Reconnaissance => write!(f, "Reconnaissance"),
            MissionType::Surveillance => write!(f, "Surveillance"),
            MissionType::Strike => write!(f, "Strike"),
            MissionType::Patrol => write!(f, "Patrol"),
            MissionType::Delivery => write!(f, "Delivery"),
            MissionType::Communication => write!(f, "Communication Relay"),
            MissionType::ElectronicWarfare => write!(f, "Electronic Warfare"),
            MissionType::CustomMission(s) => write!(f, "{}", s),
        }
    }
} 