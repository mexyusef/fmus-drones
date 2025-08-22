//! Analysis example for the fmus-drones library

use fmus_drones::prelude::*;
use fmus_drones::error::DroneResult;

fn main() -> DroneResult<()> {
    // Initialize the library
    fmus_drones::init()?;
    
    println!("=== FMUS Drones Library - Analysis Examples ===\n");
    
    // Example 1: Performance analysis
    example_performance_analysis()?;
    
    // Example 2: Mission effectiveness analysis
    example_mission_effectiveness()?;
    
    // Example 3: Comparative analysis
    example_comparative_analysis()?;
    
    // Example 4: Fleet analysis
    example_fleet_analysis()?;
    
    Ok(())
}

fn example_performance_analysis() -> DroneResult<()> {
    println!("1. Individual Drone Performance Analysis:");
    
    let criteria = SearchCriteria::new()
        .with_name_pattern("Bayraktar TB2");
    
    let results = search(&criteria)?;
    
    if let Some(drone) = results.first() {
        let analyzer = default_analyzer();
        let analysis = analyzer.analyze_performance(drone.as_ref())?;
        
        println!("  === {} ===", analysis.title);
        println!("  Summary: {}", analysis.summary);
        
        // Display key metrics
        for (metric, value) in &analysis.metrics {
            match metric.as_str() {
                "performance_score" => println!("  Overall Score: {:.1}/100", value),
                "range_km" => println!("  Range: {:.0} km", value),
                "payload_kg" => println!("  Payload: {:.0} kg", value),
                "payload_fraction" => println!("  Payload Fraction: {:.3}", value),
                _ => {}
            }
        }
        
        // Display classifications
        for (detail, value) in &analysis.details {
            match detail.as_str() {
                "range_class" => println!("  Range Class: {}", value),
                "payload_class" => println!("  Payload Class: {}", value),
                "endurance_class" => println!("  Endurance Class: {}", value),
                _ => {}
            }
        }
    }
    
    println!();
    Ok(())
}

fn example_mission_effectiveness() -> DroneResult<()> {
    println!("2. Mission Effectiveness Analysis:");
    
    let criteria = SearchCriteria::new()
        .with_name_pattern("MQ-9 Reaper");
    
    let results = search(&criteria)?;
    
    if let Some(drone) = results.first() {
        let analyzer = default_analyzer();
        
        // Analyze for different mission types
        let missions = vec!["reconnaissance", "combat", "surveillance", "transport"];
        
        for mission in missions {
            let analysis = analyzer.analyze_mission_effectiveness(drone.as_ref(), mission)?;
            
            if let Some(effectiveness) = analysis.metrics.get("mission_effectiveness") {
                if let Some(suitability) = analysis.details.get("suitability") {
                    println!("  {}: {:.1}/100 ({})", 
                             mission.to_uppercase(), effectiveness, suitability);
                }
            }
        }
    }
    
    println!();
    Ok(())
}

fn example_comparative_analysis() -> DroneResult<()> {
    println!("3. Comparative Analysis - US vs Turkish UCAVs:");
    
    // Get US UCAVs
    let us_criteria = SearchCriteria::new()
        .with_countries(vec![Country::USA])
        .with_drone_types(vec![DroneType::UCAV]);
    
    let us_drones = search(&us_criteria)?;
    
    // Get Turkish UCAVs
    let tr_criteria = SearchCriteria::new()
        .with_countries(vec![Country::Turkiye])
        .with_drone_types(vec![DroneType::UCAV]);
    
    let tr_drones = search(&tr_criteria)?;
    
    let analyzer = default_analyzer();
    
    if !us_drones.is_empty() {
        let us_analysis = analyzer.compare_drones(&us_drones)?;
        println!("  US UCAVs:");
        println!("    Count: {}", us_analysis.details.get("total_drones").unwrap_or(&"0".to_string()));
        
        if let Some(avg_range) = us_analysis.metrics.get("avg_range_km") {
            println!("    Average Range: {:.0} km", avg_range);
        }
        
        if let Some(avg_payload) = us_analysis.metrics.get("avg_payload_kg") {
            println!("    Average Payload: {:.0} kg", avg_payload);
        }
    }
    
    if !tr_drones.is_empty() {
        let tr_analysis = analyzer.compare_drones(&tr_drones)?;
        println!("  Turkish UCAVs:");
        println!("    Count: {}", tr_analysis.details.get("total_drones").unwrap_or(&"0".to_string()));
        
        if let Some(avg_range) = tr_analysis.metrics.get("avg_range_km") {
            println!("    Average Range: {:.0} km", avg_range);
        }
        
        if let Some(avg_payload) = tr_analysis.metrics.get("avg_payload_kg") {
            println!("    Average Payload: {:.0} kg", avg_payload);
        }
    }
    
    println!();
    Ok(())
}

fn example_fleet_analysis() -> DroneResult<()> {
    println!("4. Fleet Composition Analysis:");
    
    // Analyze all drones by type
    let all_criteria = SearchCriteria::new();
    let all_drones = search(&all_criteria)?;
    
    let mut type_counts = std::collections::HashMap::new();
    let mut country_counts = std::collections::HashMap::new();
    
    for drone in &all_drones {
        *type_counts.entry(format!("{:?}", drone.drone_type())).or_insert(0) += 1;
        *country_counts.entry(format!("{:?}", drone.country_of_origin())).or_insert(0) += 1;
    }
    
    println!("  Total drones in database: {}", all_drones.len());
    
    println!("  By Type:");
    for (drone_type, count) in &type_counts {
        println!("    {}: {}", drone_type, count);
    }
    
    println!("  By Country:");
    for (country, count) in &country_counts {
        println!("    {}: {}", country, count);
    }
    
    // Find most capable drones
    let analyzer = default_analyzer();
    let mut scored_drones = Vec::new();
    
    for drone in all_drones.iter().take(10) { // Analyze top 10 for performance
        let analysis = analyzer.analyze_performance(drone.as_ref())?;
        if let Some(score) = analysis.metrics.get("performance_score") {
            scored_drones.push((drone.name().to_string(), *score));
        }
    }
    
    scored_drones.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    
    println!("  Top Performers (by overall score):");
    for (name, score) in scored_drones.iter().take(5) {
        println!("    {}: {:.1}/100", name, score);
    }
    
    println!();
    Ok(())
}
