# Phase 1: Core Abstraction & Trait Definition - v2.1.2

## Overview

This branch implements the core abstraction layer that decouples astronomical calculations from command handlers. By introducing a trait-based system, we enable multiple calculation engines (Meeus and Astronomy-Engine) to coexist while maintaining backward compatibility.

## Objectives

1. Define `AstroProvider` trait with standardized astronomical calculation methods
2. Implement core data structures for celestial positions and locations
3. Refactor existing Meeus algorithms to implement the trait
4. Add comprehensive error handling types
5. Create unit tests for all Meeus methods
6. Maintain backward compatibility with existing calculations

## Key Deliverables

### 1. AstroProvider Trait
- **File**: `src-tauri/src/astronomy/astro_provider.rs`
- Define trait with methods for:
  - Sun/Moon positions
  - Rise/Set events
  - Moon phases
  - Celestial coordinate conversions

### 2. Core Data Structures
- `CelestialPosition` - Right ascension, declination, distance, azimuth, altitude
- `GeoLocation` - Latitude, longitude, altitude, timezone
- `GregorianDate` - Year, month, day, hour, minute, second
- `Body` enum - Sun, Moon, Planets
- `RiseSetTimes` - Rise time, set time, transit time
- `MoonPhase` - Phase angle, illumination fraction, age

### 3. MeeusProvider Implementation
- **File**: `src-tauri/src/astronomy/meeus_provider.rs`
- Refactor existing Meeus algorithms
- Implement `AstroProvider` trait
- Maintain all existing calculation logic
- Add comprehensive documentation

### 4. Error Handling
- `AstroError` enum for all astronomical calculation errors
- Error types: InvalidDate, OutOfRange, CalculationFailed, etc.
- Error messages in multiple languages (ID, EN, AR)

### 5. Testing Suite
- Unit tests for all Meeus algorithms
- Integration tests for trait implementation
- Regression tests against existing v2.1.1 results
- Performance benchmarks

## Technical Details

### AstroProvider Trait Definition

```rust
pub trait AstroProvider {
    /// Calculate sun position at given Julian Date
    fn get_sun_position(&self, jd: f64) -> Result<CelestialPosition, AstroError>;
    
    /// Calculate moon position at given Julian Date
    fn get_moon_position(&self, jd: f64) -> Result<CelestialPosition, AstroError>;
    
    /// Find rise/set times for celestial body
    fn find_rise_set(
        &self,
        body: Body,
        location: &GeoLocation,
        date: &GregorianDate,
    ) -> Result<RiseSetTimes, AstroError>;
    
    /// Calculate moon phase at given Julian Date
    fn get_moon_phase(&self, jd: f64) -> Result<MoonPhase, AstroError>;
    
    /// Calculate elongation between sun and moon
    fn get_elongation(&self, jd: f64) -> Result<f64, AstroError>;
    
    /// Calculate altitude/azimuth for celestial body
    fn get_horizontal_coords(
        &self,
        body: Body,
        location: &GeoLocation,
        jd: f64,
    ) -> Result<(azimuth: f64, altitude: f64), AstroError>;
}
```

### Data Structures

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CelestialPosition {
    pub right_ascension: f64,  // in radians
    pub declination: f64,      // in radians
    pub distance: f64,          // in AU
    pub azimuth: f64,           // in radians
    pub altitude: f64,          // in radians
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoLocation {
    pub latitude: f64,   // in degrees, positive for north
    pub longitude: f64,  // in degrees, positive for east
    pub altitude: f64,    // in meters above sea level
    pub timezone: f64,    // in hours from UTC
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GregorianDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: f64,
}

pub enum Body {
    Sun,
    Moon,
    Mercury,
    Venus,
    Mars,
    Jupiter,
    Saturn,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiseSetTimes {
    pub rise: Option<f64>,    // Julian Date
    pub set: Option<f64>,      // Julian Date
    pub transit: Option<f64>,   // Julian Date
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoonPhase {
    pub phase_angle: f64,       // in radians (0-2π)
    pub illumination: f64,       // fraction (0-1)
    pub age: f64,              // days since new moon
}
```

### Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum AstroError {
    #[error("Invalid date: {0}")]
    InvalidDate(String),
    
    #[error("Value out of range: {0} must be between {1} and {2}")]
    OutOfRange(String, f64, f64),
    
    #[error("Calculation failed: {0}")]
    CalculationFailed(String),
    
    #[error("Cannot find rise/set for this date")]
    NoRiseSet,
    
    #[error("Invalid geographic coordinates")]
    InvalidLocation,
}
```

### MeeusProvider Implementation

```rust
pub struct MeeusProvider {
    // Configuration parameters
    precision: f64,
}

impl MeeusProvider {
    pub fn new() -> Self {
        Self {
            precision: 1e-10,  // High precision for falak calculations
        }
    }
}

impl AstroProvider for MeeusProvider {
    fn get_sun_position(&self, jd: f64) -> Result<CelestialPosition, AstroError> {
        // Implement Jean Meeus algorithm from "Astronomical Algorithms" 2nd Ed.
        // Chapter 25: Position of the Sun
        let T = (jd - 2451545.0) / 36525.0;
        // ... calculation logic ...
    }
    
    fn get_moon_position(&self, jd: f64) -> Result<CelestialPosition, AstroError> {
        // Implement Jean Meeus algorithm
        // Chapter 47: Position of the Moon
        // ... calculation logic ...
    }
    
    // ... other trait methods
}
```

## Refactoring Strategy

### 1. Extract Calculation Logic
- Move calculation functions from command handlers to provider methods
- Maintain same algorithm implementations
- Add error handling and validation

### 2. Update Commands
- Change commands to use `AstroProvider` trait
- Pass provider instance to calculation functions
- Return standardized error types

### 3. Maintain Compatibility
- Ensure all floating-point calculations use f64
- Preserve existing result formats
- Add conversion functions if needed

## Testing Requirements

### Unit Tests
- Test all Meeus algorithms against known values
- Verify coordinate conversions
- Test edge cases (poles, date ranges, etc.)
- Validate error handling

### Regression Tests
- Compare new results with v2.1.1 calculations
- Test all existing use cases
- Verify prayer times, hilal calculations, etc.

### Performance Tests
- Benchmark all calculation methods
- Ensure no significant performance degradation
- Identify optimization opportunities

## Integration Points

### With Existing Code
- Commands in `src-tauri/src/commands/`
- Existing calculation functions
- Error handling patterns
- Data serialization/deserialization

### With Future Phases
- Phase 2 will add `EngineProvider` implementing same trait
- Phase 3 will integrate engine selection in commands
- All phases will use same data structures

## Known Challenges

1. **Breaking Changes**: Refactoring may affect existing code
   - **Mitigation**: Maintain backward compatibility, add deprecation warnings

2. **Precision**: Ensuring consistent precision across calculations
   - **Mitigation**: Use f64 consistently, add epsilon comparisons

3. **Error Handling**: Converting existing error patterns to new system
   - **Mitigation**: Create error conversion utilities, maintain error messages

4. **Testing Coverage**: Achieving sufficient test coverage for legacy code
   - **Mitigation**: Incremental testing, prioritize critical paths

## Success Criteria

- [ ] All automated tests passing
- [ ] MeeusProvider implements all trait methods
- [ ] Regression tests show no changes in results
- [ ] Performance benchmarks acceptable (< 5% overhead)
- [ ] Code review completed
- [ ] Documentation updated

## Next Steps

After completing this phase:
1. Merge to `feature/hybrid-engine-v2.1.7`
2. Tag version `v2.1.2`
3. Create branch `phase2-astronomy-engine`
4. Begin Phase 2 implementation

## References

- [Implementation Plan v2.1.7](../implementation_plan_v2.1.7.md)
- [Jean Meeus - Astronomical Algorithms 2nd Edition](https://www.willbell.com/mathematic.htm)
- [Rust Trait Documentation](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [thiserror Crate](https://docs.rs/thiserror/)

## Notes

- This is the foundation phase - all subsequent phases depend on this
- Default engine remains Meeus (backward compatible)
- No changes to user-facing functionality in this phase
- Focus on internal architecture improvements
- Consider adding telemetry for tracking calculation performance
