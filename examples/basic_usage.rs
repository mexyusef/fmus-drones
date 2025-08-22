//! Basic usage examples for the fmus-drones library

use fmus_drones::prelude::*;
use fmus_drones::error::DroneResult;
use fmus_drones::utils::units::{Length, LengthUnit};

fn main() -> DroneResult<()> {
    // Initialize the library
    fmus_drones::init()?;
    
    println!("=== FMUS Drones Library - Basic Usage Examples ===\n");
    
    // Example 1: Search for drones by country
    example_search_by_country()?;
    
    // Example 2: Compare drones
    example_compare_drones()?;
    
    // Example 3: Analyze drone performance
    example_analyze_performance()?;
    
    // Example 4: Build a custom drone
    example_build_custom_drone()?;
    
    // Example 5: Classification
    example_classification()?;
    
    Ok(())
}

fn example_search_by_country() -> DroneResult<()> {
    println!("1. Searching for US drones:");
    
    let criteria = SearchCriteria::new()
        .with_countries(vec![Country::USA]);
    
    let results = search(&criteria)?;
    
    for drone in &results {
        println!("  - {} by {} (Range: {:.0} km, Payload: {:.0} kg)",
                 drone.name(),
                 drone.manufacturer().unwrap_or("Unknown"),
                 drone.specifications().range.max_range().map_or(0.0, |r| r.as_kilometers()),
                 drone.components().payload_capacity.as_kilograms());
    }
    
    println!("  Found {} US drones\n", results.len());
    Ok(())
}

fn example_compare_drones() -> DroneResult<()> {
    println!("2. Comparing Turkish drones:");
    
    let criteria = SearchCriteria::new()
        .with_countries(vec![Country::Turkiye]);
    
    let drones = search(&criteria)?;
    
    if drones.len() >= 2 {
        let analyzer = default_analyzer();
        let comparison = analyzer.compare_drones(&drones)?;
        
        println!("  {}", comparison.title);
        println!("  {}", comparison.summary);
        
        if let Some(best_range) = comparison.details.get("best_range_drone") {
            println!("  Best range: {}", best_range);
        }
        
        if let Some(best_payload) = comparison.details.get("best_payload_drone") {
            println!("  Best payload: {}", best_payload);
        }
    }
    
    println!();
    Ok(())
}

fn example_analyze_performance() -> DroneResult<()> {
    println!("3. Analyzing MQ-9 Reaper performance:");
    
    let criteria = SearchCriteria::new()
        .with_name_pattern("MQ-9 Reaper");
    
    let results = search(&criteria)?;
    
    if let Some(drone) = results.first() {
        let analyzer = default_analyzer();
        let analysis = analyzer.analyze_performance(drone.as_ref())?;
        
        println!("  {}", analysis.title);
        println!("  {}", analysis.summary);
        
        if let Some(score) = analysis.metrics.get("performance_score") {
            println!("  Performance Score: {:.1}/100", score);
        }
        
        if let Some(range_class) = analysis.details.get("range_class") {
            println!("  Range Classification: {}", range_class);
        }
    }
    
    println!();
    Ok(())
}

fn example_build_custom_drone() -> DroneResult<()> {
    println!("4. Building a custom drone:");
    
    let custom_drone = DroneBuilder::new("Custom Recon Drone")
        .manufacturer("Custom Aerospace")
        .country(Country::USA)
        .drone_type(DroneType::Recon)
        .max_range(Distance::new(500.0))
        .payload_capacity(Mass::new(50.0))
        .dimensions(Dimensions::new(
            Length::new(3.0, LengthUnit::Meter),
            Length::new(6.0, LengthUnit::Meter),
            Length::new(1.0, LengthUnit::Meter),
        ))
        .add_tag("custom")
        .add_tag("experimental")
        .build()?;
    
    println!("  Created: {} by {}", custom_drone.name(), custom_drone.manufacturer().unwrap_or("Unknown"));
    println!("  Type: {:?}", custom_drone.drone_type());
    println!("  Range: {:.0} km", custom_drone.specifications().range.max_range().map_or(0.0, |r| r.as_kilometers()));
    println!("  Payload: {:.0} kg", custom_drone.components().payload_capacity.as_kilograms());
    
    println!();
    Ok(())
}

fn example_classification() -> DroneResult<()> {
    println!("5. Drone classification examples:");
    
    let criteria = SearchCriteria::new()
        .with_drone_types(vec![DroneType::UCAV]);
    
    let ucavs = search(&criteria)?;
    
    for drone in ucavs.iter().take(3) {
        let size_class = classify_by_size(drone.as_ref());
        let purpose_class = classify_by_purpose(drone.as_ref());
        let tags = generate_tags(drone.as_ref());
        
        println!("  {} - Size: {:?}, Purpose: {:?}", 
                 drone.name(), size_class, purpose_class);
        println!("    Tags: {}", tags.join(", "));
    }
    
    println!();
    Ok(())
}
