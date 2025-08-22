//! US drone catalog

use crate::core::builder::DroneBuilder;
use crate::core::drone::GenericDrone;
use crate::types::DroneType;
use crate::utils::geo::Country;
use crate::utils::units::{Distance, Mass, Speed, Altitude, AltitudeUnit, Power, PowerUnit};
use crate::specs::dimensions::Dimensions;
use crate::utils::units::{Length, LengthUnit};
use crate::components::sensors::Sensor;
use crate::components::weapons::Weapon;
use crate::error::DroneResult;

/// Create MQ-9 Reaper drone
pub fn mq9_reaper() -> DroneResult<GenericDrone> {
    let mut drone = DroneBuilder::new("MQ-9 Reaper")
        .manufacturer("General Atomics")
        .country(Country::USA)
        .drone_type(DroneType::UCAV)
        .max_range(Distance::new(1850.0))
        .payload_capacity(Mass::new(1700.0))
        .dimensions(Dimensions::new(
            Length::new(11.0, LengthUnit::Meter),
            Length::new(20.0, LengthUnit::Meter),
            Length::new(3.8, LengthUnit::Meter),
        ))
        .add_tag("long-endurance")
        .add_tag("combat-proven")
        .add_tag("multi-role")
        .build()?;

    // Update specifications with correct values
    drone.specifications.mass = 4760.0; // 4,760 kg empty weight
    drone.specifications.ceiling = 15240.0; // 50,000 feet
    drone.specifications.endurance_hours = 14.0; // 14 hours endurance

    Ok(drone)
}

/// Create MQ-1 Predator drone
pub fn mq1_predator() -> DroneResult<GenericDrone> {
    DroneBuilder::new("MQ-1 Predator")
        .manufacturer("General Atomics")
        .country(Country::USA)
        .drone_type(DroneType::UCAV)
        .max_range(Distance::new(1100.0))
        .payload_capacity(Mass::new(200.0))
        .dimensions(Dimensions::new(
            Length::new(8.2, LengthUnit::Meter),
            Length::new(16.8, LengthUnit::Meter),
            Length::new(2.1, LengthUnit::Meter),
        ))
        .add_tag("combat-proven")
        .add_tag("predecessor")
        .build()
}

/// Create RQ-4 Global Hawk drone
pub fn rq4_global_hawk() -> DroneResult<GenericDrone> {
    let mut drone = DroneBuilder::new("RQ-4 Global Hawk")
        .manufacturer("Northrop Grumman")
        .country(Country::USA)
        .drone_type(DroneType::Recon)
        .max_range(Distance::new(22780.0))
        .payload_capacity(Mass::new(1360.0))
        .dimensions(Dimensions::new(
            Length::new(14.5, LengthUnit::Meter),
            Length::new(39.9, LengthUnit::Meter),
            Length::new(4.6, LengthUnit::Meter),
        ))
        .add_tag("high-altitude")
        .add_tag("long-endurance")
        .add_tag("strategic")
        .build()?;

    // Update specifications with correct values
    drone.specifications.ceiling = 18288.0; // 60,000 feet
    drone.specifications.endurance_hours = 32.0; // 32+ hours endurance

    Ok(drone)
}

/// Create X-47B drone
pub fn x47b() -> DroneResult<GenericDrone> {
    DroneBuilder::new("X-47B")
        .manufacturer("Northrop Grumman")
        .country(Country::USA)
        .drone_type(DroneType::Experimental)
        .max_range(Distance::new(3890.0))
        .payload_capacity(Mass::new(2040.0))
        .dimensions(Dimensions::new(
            Length::new(11.6, LengthUnit::Meter),
            Length::new(18.9, LengthUnit::Meter),
            Length::new(3.1, LengthUnit::Meter),
        ))
        .add_tag("carrier-capable")
        .add_tag("stealth")
        .add_tag("experimental")
        .build()
}

/// Create MQ-8 Fire Scout drone
pub fn mq8_fire_scout() -> DroneResult<GenericDrone> {
    DroneBuilder::new("MQ-8 Fire Scout")
        .manufacturer("Northrop Grumman")
        .country(Country::USA)
        .drone_type(DroneType::Naval)
        .max_range(Distance::new(200.0))
        .payload_capacity(Mass::new(272.0))
        .dimensions(Dimensions::new(
            Length::new(7.3, LengthUnit::Meter),
            Length::new(8.4, LengthUnit::Meter),
            Length::new(2.9, LengthUnit::Meter),
        ))
        .add_tag("helicopter")
        .add_tag("ship-based")
        .add_tag("vtol")
        .build()
}

/// Create Switchblade 300 loitering munition
pub fn switchblade_300() -> DroneResult<GenericDrone> {
    DroneBuilder::new("Switchblade 300")
        .manufacturer("AeroVironment")
        .country(Country::USA)
        .drone_type(DroneType::Loitering)
        .max_range(Distance::new(10.0))
        .payload_capacity(Mass::new(0.3))
        .dimensions(Dimensions::new(
            Length::new(0.6, LengthUnit::Meter),
            Length::new(1.2, LengthUnit::Meter),
            Length::new(0.1, LengthUnit::Meter),
        ))
        .add_tag("man-portable")
        .add_tag("tube-launched")
        .add_tag("expendable")
        .build()
}

/// Create Switchblade 600 loitering munition
pub fn switchblade_600() -> DroneResult<GenericDrone> {
    DroneBuilder::new("Switchblade 600")
        .manufacturer("AeroVironment")
        .country(Country::USA)
        .drone_type(DroneType::Loitering)
        .max_range(Distance::new(40.0))
        .payload_capacity(Mass::new(15.0))
        .dimensions(Dimensions::new(
            Length::new(1.3, LengthUnit::Meter),
            Length::new(2.0, LengthUnit::Meter),
            Length::new(0.2, LengthUnit::Meter),
        ))
        .add_tag("anti-armor")
        .add_tag("tube-launched")
        .add_tag("expendable")
        .build()
}

/// Get all US drones
pub fn all_us_drones() -> DroneResult<Vec<GenericDrone>> {
    Ok(vec![
        mq9_reaper()?,
        mq1_predator()?,
        rq4_global_hawk()?,
        x47b()?,
        mq8_fire_scout()?,
        switchblade_300()?,
        switchblade_600()?,
    ])
}
