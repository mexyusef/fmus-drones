//! Core module containing fundamental traits and data structures
//!
//! This module defines the central abstractions and interfaces used throughout
//! the library, including the `Drone` trait and related concepts.

pub mod drone;
pub mod component;
pub mod capability;
pub mod builder;

// Re-exports
pub use drone::{Drone, DroneComponents, DroneCapabilities, DroneSpecifications, GenericDrone};
pub use component::Component;
pub use capability::Capability;
pub use builder::DroneBuilder; 