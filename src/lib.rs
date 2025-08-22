//! # FMUS-DRONES
//!
//! A comprehensive, powerful, high-impact Rust library for all drone technology.
//!
//! This library provides tools for modeling, simulating, and analyzing drone technologies
//! from around the world, with a human-oriented, developer-friendly API.

// External crate imports
// Re-export items needed by the implementation

// Core modules
pub mod core;
pub mod types;
pub mod components;
pub mod capabilities;
pub mod specs;
pub mod catalog;
pub mod simulation;
pub mod analysis;
pub mod utils;

// Re-exports for common items
pub mod prelude;

// Error handling
pub mod error;
pub use error::{DroneError, DroneResult};

/// Version of the fmus-drones library
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Initialize the library with default configuration
pub fn init() -> DroneResult<()> {
    // Initialize global registry with known drones
    catalog::registry::initialize_global_registry()?;
    Ok(())
}

/// Register a custom capability provider
#[cfg(feature = "plugins")]
pub fn register_capability_provider(name: &str, provider: Box<dyn core::capability::CapabilityProvider>) {
    // Implementation will be added when plugin system is built
    todo!()
}

/// Register a custom analysis tool
#[cfg(feature = "plugins")]
pub fn register_analysis_tool(name: &str, tool: Box<dyn analysis::AnalysisTool>) {
    // Implementation will be added when plugin system is built
    todo!()
}
