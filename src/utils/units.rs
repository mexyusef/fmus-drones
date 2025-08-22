//! Units module for handling physical quantities with units
//!
//! This is a simplified version for the initial implementation.
//! A full implementation would use the `uom` crate for complete unit support.

/// Represents a distance
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Distance {
    /// Value in kilometers
    value: f64,
}

impl Distance {
    /// Create a new Distance from kilometers
    pub fn new(value: f64) -> Self {
        Self { value }
    }
    
    /// Get the value in kilometers
    pub fn as_kilometers(&self) -> f64 {
        self.value
    }
    
    /// Get the value in miles
    pub fn as_miles(&self) -> f64 {
        self.value * 0.621371
    }
    
    /// Get the value in nautical miles
    pub fn as_nautical_miles(&self) -> f64 {
        self.value * 0.539957
    }
    
    /// Get the raw value in kilometers
    pub fn value(&self) -> f64 {
        self.value
    }
}

impl std::ops::Div<f64> for Distance {
    type Output = Distance;
    
    fn div(self, rhs: f64) -> Self::Output {
        Self::new(self.value / rhs)
    }
}

/// Distance unit
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistanceUnit {
    /// Meters
    Meter,
    
    /// Kilometers
    Kilometer,
    
    /// Miles
    Mile,
    
    /// Nautical miles
    NauticalMile,
    
    /// Feet
    Foot,
}

/// Represents a length (for dimensions)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Length {
    /// Value in meters
    value: f64,
}

impl Length {
    /// Create a new Length
    pub fn new(value: f64, unit: LengthUnit) -> Self {
        match unit {
            LengthUnit::Meter => Self { value },
            LengthUnit::Foot => Self { value: value * 0.3048 },
            LengthUnit::Inch => Self { value: value * 0.0254 },
        }
    }
    
    /// Get the value in meters
    pub fn as_meters(&self) -> f64 {
        self.value
    }
    
    /// Get the value in feet
    pub fn as_feet(&self) -> f64 {
        self.value / 0.3048
    }
    
    /// Get the value in inches
    pub fn as_inches(&self) -> f64 {
        self.value / 0.0254
    }
}

/// Length unit
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LengthUnit {
    /// Meters
    Meter,
    
    /// Feet
    Foot,
    
    /// Inches
    Inch,
}

/// Represents a mass
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mass {
    /// Value in kilograms
    value: f64,
}

impl Mass {
    /// Create a new Mass from kilograms
    pub fn new(value: f64) -> Self {
        Self { value }
    }
    
    /// Get the value in kilograms
    pub fn as_kilograms(&self) -> f64 {
        self.value
    }
    
    /// Get the value in pounds
    pub fn as_pounds(&self) -> f64 {
        self.value * 2.20462
    }
    
    /// Get the raw value
    pub fn value(&self) -> f64 {
        self.value
    }
}

impl Default for Mass {
    fn default() -> Self {
        Self::new(0.0)
    }
}

/// Mass unit
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MassUnit {
    /// Grams
    Gram,
    
    /// Kilograms
    Kilogram,
    
    /// Pounds
    Pound,
}

/// Represents a speed
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Speed {
    /// Value in kilometers per hour
    value: f64,
}

impl Speed {
    /// Create a new Speed
    pub fn new(value: f64) -> Self {
        Self { value }
    }
    
    /// Get the value in kilometers per hour
    pub fn as_kph(&self) -> f64 {
        self.value
    }
    
    /// Get the value in miles per hour
    pub fn as_mph(&self) -> f64 {
        self.value * 0.621371
    }
    
    /// Get the value in knots (nautical miles per hour)
    pub fn as_knots(&self) -> f64 {
        self.value * 0.539957
    }
}

/// Speed unit
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeedUnit {
    /// Kilometers per hour
    KilometersPerHour,
    
    /// Miles per hour
    MilesPerHour,
    
    /// Knots (nautical miles per hour)
    Knot,
    
    /// Meters per second
    MetersPerSecond,
}

/// Represents a duration
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Duration {
    /// Value in hours
    value: f64,
}

impl Duration {
    /// Create a new Duration
    pub fn new(value: f64) -> Self {
        Self { value }
    }
    
    /// Get the value in hours
    pub fn as_hours(&self) -> f64 {
        self.value
    }
    
    /// Get the value in minutes
    pub fn as_minutes(&self) -> f64 {
        self.value * 60.0
    }
    
    /// Get the value in seconds
    pub fn as_seconds(&self) -> f64 {
        self.value * 3600.0
    }
}

/// Duration unit
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DurationUnit {
    /// Hours
    Hour,
    
    /// Minutes
    Minute,
    
    /// Seconds
    Second,
    
    /// Days
    Day,
}

/// Represents a power value
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Power {
    /// Value in kilowatts
    value: f64,
}

impl Power {
    /// Create a new Power
    pub fn new(value: f64, unit: PowerUnit) -> Self {
        match unit {
            PowerUnit::Watt => Self { value: value / 1000.0 },
            PowerUnit::Kilowatt => Self { value },
            PowerUnit::Horsepower => Self { value: value * 0.7457 },
        }
    }
    
    /// Get the value in kilowatts
    pub fn as_kilowatts(&self) -> f64 {
        self.value
    }
    
    /// Get the value in watts
    pub fn as_watts(&self) -> f64 {
        self.value * 1000.0
    }
    
    /// Get the value in horsepower
    pub fn as_horsepower(&self) -> f64 {
        self.value / 0.7457
    }
}

/// Power unit
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerUnit {
    /// Watts
    Watt,
    
    /// Kilowatts
    Kilowatt,
    
    /// Horsepower
    Horsepower,
}

/// Represents an altitude
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Altitude {
    /// Value in meters
    value: f64,
}

impl Altitude {
    /// Create a new Altitude
    pub fn new(value: f64, unit: AltitudeUnit) -> Self {
        match unit {
            AltitudeUnit::Meter => Self { value },
            AltitudeUnit::Foot => Self { value: value * 0.3048 },
            AltitudeUnit::Kilometer => Self { value: value * 1000.0 },
        }
    }
    
    /// Get the value in meters
    pub fn as_meters(&self) -> f64 {
        self.value
    }
    
    /// Get the value in feet
    pub fn as_feet(&self) -> f64 {
        self.value / 0.3048
    }
    
    /// Get the value in kilometers
    pub fn as_kilometers(&self) -> f64 {
        self.value / 1000.0
    }
}

/// Altitude unit
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AltitudeUnit {
    /// Meters
    Meter,
    
    /// Feet
    Foot,
    
    /// Kilometers
    Kilometer,
}

/// Represents an area
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    /// Value in square meters
    value: f64,
}

/// Represents a volume
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Volume {
    /// Value in cubic meters
    value: f64,
} 