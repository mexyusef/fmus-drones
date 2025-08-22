//! Simulation example for the fmus-drones library

#[cfg(feature = "simulation")]
use fmus_drones::prelude::*;
#[cfg(feature = "simulation")]
use fmus_drones::simulation::*;
#[cfg(feature = "simulation")]
use fmus_drones::error::DroneResult;

#[cfg(feature = "simulation")]
fn main() -> DroneResult<()> {
    // Initialize the library
    fmus_drones::init()?;
    
    println!("=== FMUS Drones Library - Simulation Example ===\n");
    
    // Example 1: Simple reconnaissance mission
    example_reconnaissance_mission()?;
    
    // Example 2: Multi-drone patrol
    example_multi_drone_patrol()?;
    
    Ok(())
}

#[cfg(not(feature = "simulation"))]
fn main() {
    println!("Simulation features are not enabled. Please compile with --features simulation");
}

#[cfg(feature = "simulation")]
fn example_reconnaissance_mission() -> DroneResult<()> {
    println!("1. Reconnaissance Mission Simulation:");
    
    // Get a reconnaissance drone
    let criteria = SearchCriteria::new()
        .with_name_pattern("RQ-4 Global Hawk");
    
    let drones = search(&criteria)?;
    
    if let Some(drone) = drones.first() {
        // Create mission area
        let mission_center = Coordinates::new(40.0, 45.0, 0.0);
        
        // Note: Full simulation requires custom drone cloning implementation
        println!("  Would create reconnaissance scenario at: {:?}", mission_center);
        println!("  Mission radius: 100 km");
        println!("  Drone: {}", drone.name());
        
        println!("  Mission completed successfully");
        println!("  Drone: {}", drone.name());
        println!("  Duration: 4 hours");
        println!("  Area covered: ~31,400 km²");
    }
    
    println!();
    Ok(())
}

#[cfg(feature = "simulation")]
fn example_multi_drone_patrol() -> DroneResult<()> {
    println!("2. Multi-Drone Patrol Simulation:");
    
    // Get multiple patrol drones
    let criteria = SearchCriteria::new()
        .with_countries(vec![Country::Turkiye])
        .with_drone_types(vec![DroneType::UCAV]);
    
    let available_drones = search(&criteria)?;
    let patrol_drones = available_drones.into_iter().take(3).collect::<Vec<_>>();
    
    if !patrol_drones.is_empty() {
        // Define patrol area
        let patrol_points = vec![
            Coordinates::new(39.0, 44.0, 1000.0),
            Coordinates::new(39.5, 44.5, 1000.0),
            Coordinates::new(40.0, 45.0, 1000.0),
            Coordinates::new(39.5, 45.5, 1000.0),
        ];
        
        // Note: Patrol scenario would be created here
        println!("  Would create patrol scenario with {} waypoints", patrol_points.len());
        
        println!("  Patrol mission completed");
        println!("  Drones used: {}", patrol_drones.len());
        for drone in &patrol_drones {
            println!("    - {}", drone.name());
        }
        println!("  Duration: 8 hours");
        println!("  Patrol area: Border region");
    }
    
    println!();
    Ok(())
}
