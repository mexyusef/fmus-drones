//! Prelude module that re-exports commonly used types and functions
//!
//! Users can import everything from this module with:
//! ```
//! use fmus_drones::prelude::*;
//! ```

// Re-export core types
pub use crate::core::drone::{Drone, GenericDrone, DroneComponents, DroneCapabilities, DroneSpecifications, Range};
pub use crate::core::builder::DroneBuilder;
pub use crate::core::component::Component;
pub use crate::core::capability::Capability;

// Re-export common enums
pub use crate::types::DroneType;
pub use crate::components::engine::EngineType;
pub use crate::capabilities::control::ControlMethod;
pub use crate::capabilities::autonomy::AutonomyLevel;
pub use crate::capabilities::mission::MissionType;

// Re-export registry
pub use crate::catalog::registry::DroneRegistry;

// Re-export error types
pub use crate::error::{DroneError, DroneResult};

// Re-export units
pub use crate::utils::units::{
    Distance, Mass, Speed, Duration, Power, Altitude, Area, Volume, 
    DistanceUnit, MassUnit, SpeedUnit, DurationUnit, PowerUnit, AltitudeUnit,
};

// Re-export country enum
pub use crate::utils::geo::Country;

// Re-export builder helpers
pub use crate::components::sensors::Sensor;
pub use crate::components::weapons::Weapon;
pub use crate::components::engine::Engine;
pub use crate::components::airframe::Airframe;
pub use crate::components::communication::CommunicationSystem;
pub use crate::specs::dimensions::Dimensions;

// Re-export search and analysis
pub use crate::catalog::search::{SearchCriteria, search};
pub use crate::catalog::classification::{SizeClass, PurposeClass, classify_by_size, classify_by_purpose, generate_tags};
pub use crate::analysis::{Analyzer, AnalysisResult, default_analyzer};

// Re-export simulation utilities
#[cfg(feature = "simulation")]
pub use crate::simulation::{
    Simulation, Environment, Scenario, Coordinates, TelemetryRecord,
    default_environment, reconnaissance_scenario, patrol_scenario
};

// Re-export utility functions
pub use crate::init;