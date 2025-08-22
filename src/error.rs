use thiserror::Error;
use std::fmt;

/// Error type for drone operations
#[derive(Error, Debug)]
pub enum DroneError {
    /// Drone not found in registry
    #[error("Drone not found: {0}")]
    NotFound(String),
    
    /// Invalid specification
    #[error("Invalid specification: {0}")]
    InvalidSpecification(String),
    
    /// Error during simulation
    #[error("Simulation error: {0}")]
    SimulationError(String),
    
    /// Missing required component
    #[error("Missing component: {0}")]
    MissingComponent(String),
    
    /// Exceeded capacity
    #[error("Exceeded capacity limit: {limit} {unit}, attempted: {attempted} {unit}")]
    ExceededCapacity {
        limit: f64,
        attempted: f64,
        unit: String,
    },
    
    /// Invalid operation
    #[error("Invalid operation: {0}")]
    InvalidOperation(String),
    
    /// IO error
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    /// Serialization error
    #[error("Serialization error: {0}")]
    Serialization(String),
    
    /// Other errors
    #[error("Error: {0}")]
    Other(Box<dyn std::error::Error + Send + Sync>),
    
    /// Invalid argument provided
    #[error("Invalid argument: {0}")]
    InvalidArgument(String),
    
    /// Entry already exists
    #[error("Entry already exists: {0}")]
    DuplicateEntry(String),
    
    /// Permission denied
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    
    /// Generic error
    #[error("Error: {0}")]
    GenericError(String),
    
    /// Internal error
    #[error("Internal error: {0}")]
    Internal(String),
}

/// Result type for drone operations
pub type DroneResult<T> = Result<T, DroneError>;

/// Struct for reporting validation issues
#[derive(Debug)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.message)
    }
}

/// Helper function to create a not found error
pub fn not_found(name: impl Into<String>) -> DroneError {
    DroneError::NotFound(name.into())
}

/// Helper function to create an invalid specification error
pub fn invalid_spec(message: impl Into<String>) -> DroneError {
    DroneError::InvalidSpecification(message.into())
}

/// Helper function to create a simulation error
pub fn simulation_error(message: impl Into<String>) -> DroneError {
    DroneError::SimulationError(message.into())
} 