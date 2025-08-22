//! Turkish drone catalog

use crate::core::builder::DroneBuilder;
use crate::core::drone::GenericDrone;
use crate::types::DroneType;
use crate::utils::geo::Country;
use crate::utils::units::{Distance, Mass};
use crate::specs::dimensions::Dimensions;
use crate::utils::units::{Length, LengthUnit};
use crate::error::DroneResult;

/// Create Bayraktar TB2 drone
pub fn bayraktar_tb2() -> DroneResult<GenericDrone> {
    DroneBuilder::new("Bayraktar TB2")
        .manufacturer("Baykar")
        .country(Country::Turkiye)
        .drone_type(DroneType::UCAV)
        .max_range(Distance::new(150.0))
        .payload_capacity(Mass::new(55.0))
        .dimensions(Dimensions::new(
            Length::new(6.5, LengthUnit::Meter),
            Length::new(12.0, LengthUnit::Meter),
            Length::new(2.2, LengthUnit::Meter),
        ))
        .add_tag("combat-proven")
        .add_tag("export-success")
        .add_tag("cost-effective")
        .build()
}

/// Create Bayraktar Akinci drone
pub fn bayraktar_akinci() -> DroneResult<GenericDrone> {
    DroneBuilder::new("Bayraktar Akinci")
        .manufacturer("Baykar")
        .country(Country::Turkiye)
        .drone_type(DroneType::UCAV)
        .max_range(Distance::new(7500.0))
        .payload_capacity(Mass::new(1350.0))
        .dimensions(Dimensions::new(
            Length::new(12.3, LengthUnit::Meter),
            Length::new(20.0, LengthUnit::Meter),
            Length::new(4.1, LengthUnit::Meter),
        ))
        .add_tag("heavy-class")
        .add_tag("long-endurance")
        .add_tag("multi-role")
        .build()
}

/// Create ANKA drone
pub fn anka() -> DroneResult<GenericDrone> {
    DroneBuilder::new("ANKA")
        .manufacturer("TAI")
        .country(Country::Turkiye)
        .drone_type(DroneType::Recon)
        .max_range(Distance::new(200.0))
        .payload_capacity(Mass::new(200.0))
        .dimensions(Dimensions::new(
            Length::new(8.0, LengthUnit::Meter),
            Length::new(17.3, LengthUnit::Meter),
            Length::new(3.4, LengthUnit::Meter),
        ))
        .add_tag("indigenous")
        .add_tag("surveillance")
        .build()
}

/// Create ANKA-S drone
pub fn anka_s() -> DroneResult<GenericDrone> {
    DroneBuilder::new("ANKA-S")
        .manufacturer("TAI")
        .country(Country::Turkiye)
        .drone_type(DroneType::UCAV)
        .max_range(Distance::new(200.0))
        .payload_capacity(Mass::new(200.0))
        .dimensions(Dimensions::new(
            Length::new(8.0, LengthUnit::Meter),
            Length::new(17.3, LengthUnit::Meter),
            Length::new(3.4, LengthUnit::Meter),
        ))
        .add_tag("armed-variant")
        .add_tag("satellite-control")
        .build()
}

/// Create Kargu-2 loitering munition
pub fn kargu_2() -> DroneResult<GenericDrone> {
    DroneBuilder::new("Kargu-2")
        .manufacturer("STM")
        .country(Country::Turkiye)
        .drone_type(DroneType::Loitering)
        .max_range(Distance::new(5.0))
        .payload_capacity(Mass::new(1.5))
        .dimensions(Dimensions::new(
            Length::new(0.6, LengthUnit::Meter),
            Length::new(1.2, LengthUnit::Meter),
            Length::new(0.2, LengthUnit::Meter),
        ))
        .add_tag("autonomous")
        .add_tag("swarm-capable")
        .add_tag("ai-powered")
        .build()
}

/// Create Alpagu loitering munition
pub fn alpagu() -> DroneResult<GenericDrone> {
    DroneBuilder::new("Alpagu")
        .manufacturer("STM")
        .country(Country::Turkiye)
        .drone_type(DroneType::Loitering)
        .max_range(Distance::new(5.0))
        .payload_capacity(Mass::new(1.0))
        .dimensions(Dimensions::new(
            Length::new(0.5, LengthUnit::Meter),
            Length::new(1.0, LengthUnit::Meter),
            Length::new(0.15, LengthUnit::Meter),
        ))
        .add_tag("micro-munition")
        .add_tag("precision-strike")
        .build()
}

/// Create Kizilelma drone
pub fn kizilelma() -> DroneResult<GenericDrone> {
    DroneBuilder::new("Kizilelma")
        .manufacturer("Baykar")
        .country(Country::Turkiye)
        .drone_type(DroneType::Experimental)
        .max_range(Distance::new(930.0))
        .payload_capacity(Mass::new(1500.0))
        .dimensions(Dimensions::new(
            Length::new(14.0, LengthUnit::Meter),
            Length::new(14.0, LengthUnit::Meter),
            Length::new(4.0, LengthUnit::Meter),
        ))
        .add_tag("jet-powered")
        .add_tag("fighter-like")
        .add_tag("supersonic")
        .build()
}

/// Get all Turkish drones
pub fn all_turkish_drones() -> DroneResult<Vec<GenericDrone>> {
    Ok(vec![
        bayraktar_tb2()?,
        bayraktar_akinci()?,
        anka()?,
        anka_s()?,
        kargu_2()?,
        alpagu()?,
        kizilelma()?,
    ])
}
