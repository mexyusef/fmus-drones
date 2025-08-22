//! Chinese drone catalog

use crate::core::builder::DroneBuilder;
use crate::core::drone::GenericDrone;
use crate::types::DroneType;
use crate::utils::geo::Country;
use crate::utils::units::{Distance, Mass};
use crate::specs::dimensions::Dimensions;
use crate::utils::units::{Length, LengthUnit};
use crate::error::DroneResult;

/// Create Wing Loong II drone
pub fn wing_loong_ii() -> DroneResult<GenericDrone> {
    DroneBuilder::new("Wing Loong II")
        .manufacturer("AVIC")
        .country(Country::China)
        .drone_type(DroneType::UCAV)
        .max_range(Distance::new(4000.0))
        .payload_capacity(Mass::new(480.0))
        .dimensions(Dimensions::new(
            Length::new(11.0, LengthUnit::Meter),
            Length::new(20.5, LengthUnit::Meter),
            Length::new(4.1, LengthUnit::Meter),
        ))
        .add_tag("export-variant")
        .add_tag("long-endurance")
        .build()
}

/// Create CH-4 Rainbow drone
pub fn ch4_rainbow() -> DroneResult<GenericDrone> {
    DroneBuilder::new("CH-4 Rainbow")
        .manufacturer("CASC")
        .country(Country::China)
        .drone_type(DroneType::UCAV)
        .max_range(Distance::new(3500.0))
        .payload_capacity(Mass::new(345.0))
        .dimensions(Dimensions::new(
            Length::new(8.5, LengthUnit::Meter),
            Length::new(18.0, LengthUnit::Meter),
            Length::new(3.3, LengthUnit::Meter),
        ))
        .add_tag("export-success")
        .add_tag("combat-proven")
        .build()
}

/// Create CH-5 Rainbow drone
pub fn ch5_rainbow() -> DroneResult<GenericDrone> {
    DroneBuilder::new("CH-5 Rainbow")
        .manufacturer("CASC")
        .country(Country::China)
        .drone_type(DroneType::UCAV)
        .max_range(Distance::new(6500.0))
        .payload_capacity(Mass::new(1000.0))
        .dimensions(Dimensions::new(
            Length::new(11.0, LengthUnit::Meter),
            Length::new(21.0, LengthUnit::Meter),
            Length::new(4.4, LengthUnit::Meter),
        ))
        .add_tag("heavy-class")
        .add_tag("multi-role")
        .build()
}

/// Create GJ-11 Sharp Sword drone
pub fn gj11_sharp_sword() -> DroneResult<GenericDrone> {
    DroneBuilder::new("GJ-11 Sharp Sword")
        .manufacturer("Hongdu")
        .country(Country::China)
        .drone_type(DroneType::Experimental)
        .max_range(Distance::new(4000.0))
        .payload_capacity(Mass::new(1000.0))
        .dimensions(Dimensions::new(
            Length::new(10.0, LengthUnit::Meter),
            Length::new(14.0, LengthUnit::Meter),
            Length::new(2.5, LengthUnit::Meter),
        ))
        .add_tag("stealth")
        .add_tag("flying-wing")
        .add_tag("subsonic")
        .build()
}

/// Create Divine Eagle drone
pub fn divine_eagle() -> DroneResult<GenericDrone> {
    DroneBuilder::new("Divine Eagle")
        .manufacturer("AVIC")
        .country(Country::China)
        .drone_type(DroneType::Recon)
        .max_range(Distance::new(6000.0))
        .payload_capacity(Mass::new(2000.0))
        .dimensions(Dimensions::new(
            Length::new(18.0, LengthUnit::Meter),
            Length::new(50.0, LengthUnit::Meter),
            Length::new(5.4, LengthUnit::Meter),
        ))
        .add_tag("high-altitude")
        .add_tag("anti-stealth")
        .add_tag("strategic")
        .build()
}

/// Create TB-001 Scorpion drone
pub fn tb001_scorpion() -> DroneResult<GenericDrone> {
    DroneBuilder::new("TB-001 Scorpion")
        .manufacturer("Tengden")
        .country(Country::China)
        .drone_type(DroneType::UCAV)
        .max_range(Distance::new(6000.0))
        .payload_capacity(Mass::new(1000.0))
        .dimensions(Dimensions::new(
            Length::new(10.0, LengthUnit::Meter),
            Length::new(20.0, LengthUnit::Meter),
            Length::new(3.3, LengthUnit::Meter),
        ))
        .add_tag("twin-engine")
        .add_tag("high-altitude")
        .build()
}

/// Create WZ-8 supersonic drone
pub fn wz8_supersonic() -> DroneResult<GenericDrone> {
    DroneBuilder::new("WZ-8")
        .manufacturer("AVIC")
        .country(Country::China)
        .drone_type(DroneType::Recon)
        .max_range(Distance::new(2000.0))
        .payload_capacity(Mass::new(500.0))
        .dimensions(Dimensions::new(
            Length::new(12.0, LengthUnit::Meter),
            Length::new(8.0, LengthUnit::Meter),
            Length::new(3.0, LengthUnit::Meter),
        ))
        .add_tag("supersonic")
        .add_tag("rocket-powered")
        .add_tag("high-speed")
        .build()
}

/// Get all Chinese drones
pub fn all_chinese_drones() -> DroneResult<Vec<GenericDrone>> {
    Ok(vec![
        wing_loong_ii()?,
        ch4_rainbow()?,
        ch5_rainbow()?,
        gj11_sharp_sword()?,
        divine_eagle()?,
        tb001_scorpion()?,
        wz8_supersonic()?,
    ])
}
