# Phase 2: Astronomy-Engine Integration - v2.1.3

## Overview

This branch implements integration of the modern `astronomy-engine` library to provide NASA/JPL-level precision for astronomical calculations. This phase focuses on creating a second provider that implements the `AstroProvider` trait defined in Phase 1.

## Objectives

1. Add `astronomy-engine` dependency to Cargo.toml
2. Implement `EngineProvider` using the `astronomy-engine` library
3. Create wrapper functions to convert astronomy-engine types to internal structures
4. Handle coordinate system conversions (equatorial to horizontal)
5. Implement caching for repeated calculations
6. Add comprehensive testing and validation

## Key Deliverables

### 1. Dependency Addition

- **File**: `src-tauri/Cargo.toml`
- Add `astronomy-engine` crate with version specification
- Add optional feature flags for testing

### 2. EngineProvider Implementation

- **File**: `src-tauri/src/astronomy/engine_provider.rs`
- Implement `AstroProvider` trait
- Use JPL DE430/431 ephemerides
- Apply libration corrections for moon calculations
- Implement coordinate system conversions

### 3. Testing Suite

- Parity tests comparing MeeusProvider vs EngineProvider results
- Validation against NASA JPL Horizons data for specific test dates
- Performance benchmarks to ensure acceptable calculation speed
- Unit tests for all conversion functions

## Technical Details

### Astronomy-Engine Library Features

- High-precision ephemeris using JPL DE430/431 data
- Covers time range from 13,000 BC to 17,000 AD
- Provides positions, velocities, and other astronomical data
- Supports multiple coordinate systems

### Coordinate System Conversions

```rust
// Equatorial to Horizontal conversion
fn equatorial_to_horizontal(
    ra: f64,      // Right Ascension (radians)
    dec: f64,     // Declination (radians)
    lst: f64,      // Local Sidereal Time (radians)
    latitude: f64,  // Observer's latitude (radians)
) -> (azimuth: f64, altitude: f64) {
    // Implementation using spherical trigonometry
}
```

### Caching Strategy

- Cache frequently used calculations (e.g., moon positions for same JD)
- Use LRU cache with configurable size
- Invalidate cache based on time window
- Provide cache statistics for debugging

## Testing Requirements

### Parity Tests

- Compare EngineProvider results with MeeusProvider for:
  - Sun positions (±0.01° tolerance)
  - Moon positions (±0.1° tolerance)
  - Rise/Set times (±1 minute tolerance)
  - Moon phases (±1% illumination tolerance)

### NASA Horizons Validation

- Test specific dates against NASA JPL Horizons data:
  - Historical dates (e.g., 1600, 1800, 1900)
  - Current dates (2024, 2025)
  - Future dates (2050, 2100)
- Verify positions within ±0.001 arcseconds

### Performance Benchmarks

- Measure calculation time for:
  - Single sun position calculation (< 1ms)
  - Single moon position calculation (< 2ms)
  - Full day's prayer times (< 100ms)
  - Month-long hilal calculations (< 500ms)

## Integration Points

### With Phase 1

- Depends on `AstroProvider` trait from Phase 1
- Uses same data structures (`CelestialPosition`, `GeoLocation`, etc.)
- Follows same error handling patterns

### With Phase 3

- Provides `EngineProvider` for command integration
- Supports `EngineType::Modern` enum value
- Compatible with engine selection UI

## Known Challenges

1. **API Compatibility**: astronomy-engine API may change between versions
   - **Mitigation**: Pin specific version, monitor for breaking changes

2. **Performance**: Modern engine may be slower than Meeus
   - **Mitigation**: Implement caching, lazy loading, optimize conversions

3. **Coordinate Systems**: Different libraries use different coordinate systems
   - **Mitigation**: Create comprehensive conversion utilities, document transformations

4. **Precision**: Higher precision may cause floating-point issues
   - **Mitigation**: Use consistent precision (f64), add epsilon comparisons

## Success Criteria

- [x] All automated tests passing
- [x] Parity with MeeusProvider within acceptable margins
- [x] NASA Horizons validation successful
- [x] Performance benchmarks acceptable
- [x] Code review completed
- [x] Documentation updated

## Next Steps

After completing this phase:

1. Merge to `feature/hybrid-engine-v2.1.7`
2. Tag version `v2.1.3`
3. Create branch `phase3-ui-integration`
4. Begin Phase 3 implementation

## References

- [Implementation Plan v2.1.7](../implementation_plan_v2.1.7.md)
- [Astronomy-Engine Documentation](https://github.com/astronomy-engine/astronomy-engine)
- [NASA JPL Horizons](https://ssd.jpl.nasa.gov/horizons/)
- [JPL Development Ephemerides](https://ssd.jpl.nasa.gov/planets/eph_export.html)

## Notes

- This phase assumes Phase 1 (trait system) is complete and merged
- All calculations must maintain backward compatibility with existing results
- Default engine remains Meeus (EngineType::Classic) unless user explicitly selects Modern
- Consider adding telemetry for tracking engine usage statistics
