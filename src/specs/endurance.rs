//! Endurance specifications for drones

use crate::utils::units::Duration;

/// Endurance characteristics of a drone
#[derive(Debug, Clone)]
pub struct Endurance {
    /// Maximum flight time
    pub max_flight_time: Duration,

    /// Typical mission endurance
    pub mission_endurance: Duration,

    /// Loiter time (time spent on station)
    pub loiter_time: Option<Duration>,

    /// Fuel capacity (in liters or equivalent)
    pub fuel_capacity: f64,

    /// Fuel consumption rate (liters per hour or equivalent)
    pub fuel_consumption_rate: f64,

    /// Battery capacity (for electric drones, in kWh)
    pub battery_capacity: Option<f64>,

    /// Power consumption (in kW)
    pub power_consumption: f64,

    /// Solar panel capability (for solar-powered drones, in kW)
    pub solar_capability: Option<f64>,

    /// Can refuel/recharge in flight
    pub air_refuelable: bool,
}

impl Endurance {
    /// Create a new endurance specification
    pub fn new(
        max_flight_time: Duration,
        mission_endurance: Duration,
        fuel_capacity: f64,
        fuel_consumption_rate: f64,
        power_consumption: f64,
    ) -> Self {
        Self {
            max_flight_time,
            mission_endurance,
            loiter_time: None,
            fuel_capacity,
            fuel_consumption_rate,
            battery_capacity: None,
            power_consumption,
            solar_capability: None,
            air_refuelable: false,
        }
    }

    /// Set loiter time
    pub fn with_loiter_time(mut self, loiter_time: Duration) -> Self {
        self.loiter_time = Some(loiter_time);
        self
    }

    /// Set battery capacity (for electric drones)
    pub fn with_battery_capacity(mut self, battery_capacity: f64) -> Self {
        self.battery_capacity = Some(battery_capacity);
        self
    }

    /// Set solar capability
    pub fn with_solar_capability(mut self, solar_capability: f64) -> Self {
        self.solar_capability = Some(solar_capability);
        self
    }

    /// Set air refueling capability
    pub fn with_air_refueling(mut self, air_refuelable: bool) -> Self {
        self.air_refuelable = air_refuelable;
        self
    }

    /// Calculate theoretical maximum endurance based on fuel/battery
    pub fn theoretical_max_endurance(&self) -> Duration {
        if let Some(battery_capacity) = self.battery_capacity {
            // Electric drone
            let hours = battery_capacity / self.power_consumption;
            Duration::new(hours)
        } else {
            // Fuel-powered drone
            let hours = self.fuel_capacity / self.fuel_consumption_rate;
            Duration::new(hours)
        }
    }

    /// Calculate endurance score (0-100)
    pub fn endurance_score(&self) -> u8 {
        let max_hours = self.max_flight_time.as_hours();
        let mission_hours = self.mission_endurance.as_hours();

        let max_score = (max_hours.min(48.0) / 48.0 * 50.0) as u8;
        let mission_score = (mission_hours.min(24.0) / 24.0 * 30.0) as u8;
        let efficiency_score = if self.fuel_consumption_rate > 0.0 {
            ((self.fuel_capacity / self.fuel_consumption_rate).min(48.0) / 48.0 * 20.0) as u8
        } else {
            20
        };

        (max_score + mission_score + efficiency_score).min(100)
    }

    /// Check if drone is long-endurance
    pub fn is_long_endurance(&self) -> bool {
        self.max_flight_time.as_hours() > 12.0
    }

    /// Check if drone is ultra-long-endurance
    pub fn is_ultra_long_endurance(&self) -> bool {
        self.max_flight_time.as_hours() > 24.0
    }

    /// Check if drone is electric-powered
    pub fn is_electric(&self) -> bool {
        self.battery_capacity.is_some()
    }

    /// Check if drone has solar capability
    pub fn has_solar_power(&self) -> bool {
        self.solar_capability.is_some()
    }
}

impl Default for Endurance {
    fn default() -> Self {
        Self::new(
            Duration::new(4.0), // 4 hours max flight time
            Duration::new(2.0), // 2 hours mission endurance
            50.0, // 50 liters fuel capacity
            12.5, // 12.5 L/h consumption rate
            5.0,  // 5 kW power consumption
        )
    }
}