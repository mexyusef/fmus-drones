//! Performance specifications for drones

use crate::utils::units::{Speed, Altitude, AltitudeUnit, Distance};

/// Performance characteristics of a drone
#[derive(Debug, Clone)]
pub struct Performance {
    /// Maximum speed
    pub max_speed: Speed,

    /// Cruise speed
    pub cruise_speed: Speed,

    /// Stall speed (for fixed-wing aircraft)
    pub stall_speed: Option<Speed>,

    /// Maximum operating altitude
    pub service_ceiling: Altitude,

    /// Absolute ceiling
    pub absolute_ceiling: Option<Altitude>,

    /// Rate of climb
    pub climb_rate: f64, // meters per second

    /// Maximum range
    pub max_range: Distance,

    /// Ferry range (maximum range without payload)
    pub ferry_range: Option<Distance>,

    /// Combat radius
    pub combat_radius: Option<Distance>,

    /// Maximum G-force tolerance
    pub max_g_force: f64,

    /// Turn radius at cruise speed
    pub turn_radius: Option<Distance>,

    /// Takeoff distance
    pub takeoff_distance: Option<Distance>,

    /// Landing distance
    pub landing_distance: Option<Distance>,
}

impl Performance {
    /// Create a new performance specification
    pub fn new(
        max_speed: Speed,
        cruise_speed: Speed,
        service_ceiling: Altitude,
        climb_rate: f64,
        max_range: Distance,
        max_g_force: f64,
    ) -> Self {
        Self {
            max_speed,
            cruise_speed,
            stall_speed: None,
            service_ceiling,
            absolute_ceiling: None,
            climb_rate,
            max_range,
            ferry_range: None,
            combat_radius: None,
            max_g_force,
            turn_radius: None,
            takeoff_distance: None,
            landing_distance: None,
        }
    }

    /// Set stall speed
    pub fn with_stall_speed(mut self, stall_speed: Speed) -> Self {
        self.stall_speed = Some(stall_speed);
        self
    }

    /// Set absolute ceiling
    pub fn with_absolute_ceiling(mut self, absolute_ceiling: Altitude) -> Self {
        self.absolute_ceiling = Some(absolute_ceiling);
        self
    }

    /// Set ferry range
    pub fn with_ferry_range(mut self, ferry_range: Distance) -> Self {
        self.ferry_range = Some(ferry_range);
        self
    }

    /// Set combat radius
    pub fn with_combat_radius(mut self, combat_radius: Distance) -> Self {
        self.combat_radius = Some(combat_radius);
        self
    }

    /// Set turn radius
    pub fn with_turn_radius(mut self, turn_radius: Distance) -> Self {
        self.turn_radius = Some(turn_radius);
        self
    }

    /// Set takeoff distance
    pub fn with_takeoff_distance(mut self, takeoff_distance: Distance) -> Self {
        self.takeoff_distance = Some(takeoff_distance);
        self
    }

    /// Set landing distance
    pub fn with_landing_distance(mut self, landing_distance: Distance) -> Self {
        self.landing_distance = Some(landing_distance);
        self
    }

    /// Calculate performance score (0-100)
    pub fn performance_score(&self) -> u8 {
        let speed_score = (self.max_speed.as_kph().min(1000.0) / 1000.0 * 25.0) as u8;
        let altitude_score = (self.service_ceiling.as_meters().min(20000.0) / 20000.0 * 25.0) as u8;
        let range_score = (self.max_range.as_kilometers().min(5000.0) / 5000.0 * 25.0) as u8;
        let agility_score = (self.max_g_force.min(10.0) / 10.0 * 25.0) as u8;

        (speed_score + altitude_score + range_score + agility_score).min(100)
    }

    /// Check if drone is high-performance
    pub fn is_high_performance(&self) -> bool {
        self.performance_score() > 70
    }

    /// Check if drone can operate at high altitude
    pub fn is_high_altitude_capable(&self) -> bool {
        self.service_ceiling.as_meters() > 10000.0
    }

    /// Check if drone is long-range
    pub fn is_long_range(&self) -> bool {
        self.max_range.as_kilometers() > 1000.0
    }
}

impl Default for Performance {
    fn default() -> Self {
        Self::new(
            Speed::new(100.0), // 100 km/h
            Speed::new(80.0),  // 80 km/h
            Altitude::new(3000.0, AltitudeUnit::Meter), // 3000 meters
            5.0, // 5 m/s climb rate
            Distance::new(100.0), // 100 km range
            2.0, // 2G max
        )
    }
}