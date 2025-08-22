# FMUS Drones Library

A Rust library for modeling, analyzing, and simulating military unmanned systems (drones). This library provides detailed specifications, capabilities analysis, and simulation tools for various drone platforms from around the world.

## Features

### Comprehensive Drone Database
- **US Drones**: MQ-9 Reaper, MQ-1 Predator, RQ-4 Global Hawk, X-47B, MQ-8 Fire Scout, Switchblade series
- **Turkish Drones**: Bayraktar TB2/Akinci, ANKA series, Kargu-2, Alpagu, Kizilelma
- **Chinese Drones**: Wing Loong II, CH-4/CH-5 Rainbow, GJ-11 Sharp Sword, Divine Eagle, TB-001 Scorpion, WZ-8
- **Extensible**: Easy to add new drone platforms

### Core Components
- **Physical Components**: Airframe, engines, sensors, communication systems, weapons, payload
- **Capabilities**: Autonomy levels, control methods, mission types, stealth, swarm coordination
- **Specifications**: Performance metrics, dimensions, range, endurance, signature characteristics

### Advanced Search & Classification
- Search by country, manufacturer, type, capabilities
- Automatic classification by size, purpose, and mission suitability
- Tag-based organization and filtering
- Performance-based ranking

### Analysis Tools
- Individual drone performance analysis
- Comparative analysis between multiple platforms
- Mission effectiveness evaluation
- Fleet composition analysis
- Customizable scoring algorithms

### Simulation Engine (Optional)
- Environment modeling (weather, terrain)
- Multi-drone scenario simulation
- Telemetry data generation
- Mission planning and execution

## Quick Start

Add this to your `Cargo.toml`:

```toml
[dependencies]
fmus-drones = "1.0.0"

# Optional features
fmus-drones = { version = "0.1.0", features = ["simulation"] }
```

### Basic Usage

```rust
use fmus_drones::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize the library
    fmus_drones::init()?;
    
    // Search for US drones
    let criteria = SearchCriteria::new()
        .with_countries(vec![Country::USA])
        .with_drone_types(vec![DroneType::UCAV]);
    
    let us_ucavs = search(&criteria)?;
    
    for drone in &us_ucavs {
        println!("{} - Range: {:.0} km, Payload: {:.0} kg",
                 drone.name(),
                 drone.specifications().range.max_range.as_kilometers(),
                 drone.components().payload_capacity.as_kilograms());
    }
    
    Ok(())
}
```

### Performance Analysis

```rust
use fmus_drones::prelude::*;

fn analyze_drone_performance() -> DroneResult<()> {
    let criteria = SearchCriteria::new()
        .with_name_pattern("Bayraktar TB2");
    
    let results = search(&criteria)?;
    
    if let Some(drone) = results.first() {
        let analyzer = default_analyzer();
        let analysis = analyzer.analyze_performance(drone.as_ref())?;
        
        println!("Performance Score: {:.1}/100", 
                 analysis.metrics.get("performance_score").unwrap_or(&0.0));
    }
    
    Ok(())
}
```

### Building Custom Drones

```rust
use fmus_drones::prelude::*;

fn build_custom_drone() -> DroneResult<()> {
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
        .add_tag("experimental")
        .build()?;
    
    println!("Created: {}", custom_drone.name());
    Ok(())
}
```

## Examples

The library includes comprehensive examples:

- `basic_usage.rs` - Core functionality demonstration
- `analysis_example.rs` - Performance and comparative analysis
- `simulation_example.rs` - Mission simulation (requires `simulation` feature)

Run examples with:
```bash
cargo run --example basic_usage
cargo run --example analysis_example
cargo run --example simulation_example --features simulation
```

## Architecture

### Core Modules
- `core/` - Fundamental traits and data structures
- `components/` - Physical drone components
- `capabilities/` - Functional capabilities
- `specs/` - Technical specifications
- `catalog/` - Drone database and search
- `analysis/` - Performance analysis tools
- `simulation/` - Mission simulation engine
- `utils/` - Utilities (units, geography, etc.)

### Key Traits
- `Drone` - Core drone interface
- `Component` - Physical component interface
- `Capability` - Functional capability interface

## Features

### Default Features
- Core drone modeling
- Search and classification
- Performance analysis
- Basic examples

### Optional Features
- `simulation` - Enable simulation engine
- `plugins` - Plugin system support (future)
- `visualization` - Data visualization tools (future)

## Contributing

Contributions are welcome! Areas where help is needed:

1. **Additional Drone Data** - More platforms from different countries
2. **Enhanced Analysis** - More sophisticated scoring algorithms
3. **Simulation Features** - Advanced physics modeling
4. **Visualization** - Charts and graphs for analysis results
5. **Documentation** - More examples and tutorials

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Status

✅ **COMPLETE**: All core functionality implemented and tested
- 21 drone models across 3 countries (USA, Turkey, China)
- Full search and classification system
- Performance analysis and comparison tools
- Mission effectiveness evaluation
- Comprehensive test suite (12 integration tests passing)
- Working examples and documentation
- Builder pattern for custom drones
- Units system with proper conversions

## Disclaimer

This library is for educational and research purposes. All drone specifications are based on publicly available information and may not reflect actual classified capabilities.
