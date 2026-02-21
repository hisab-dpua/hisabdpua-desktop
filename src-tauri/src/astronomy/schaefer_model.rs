//! Schaefer's Dynamic Visibility Model
//!
//! This module implements Brad Schaefer's multi-factor visibility model which considers:
//! - Atmospheric extinction coefficient
//! - Physiological contrast threshold of the human eye
//! - Sky brightness at moon position
//! - Moon's apparent magnitude
//!
//! Reference: Brad Schaefer, "Astronomy and the Limits of Vision"
//! and "Atmospheric Extinction and the Lunar Crescent"

use std::f64::consts::PI;

/// Weather conditions for visibility calculation
#[derive(Debug, Clone)]
pub struct WeatherData {
    /// Atmospheric extinction coefficient (k)
    /// Typical values: 0.1-0.5 (clear to hazy)
    pub extinction_coefficient: f64,
    /// Relative humidity (0-100%)
    pub humidity: f64,
    /// Temperature in Celsius
    pub temperature: f64,
    /// Pressure in hPa
    pub pressure: f64,
}

impl Default for WeatherData {
    fn default() -> Self {
        // Standard atmospheric conditions
        Self {
            extinction_coefficient: 0.2, // Typical clear night
            humidity: 50.0,
            temperature: 20.0,
            pressure: 1013.25,
        }
    }
}

/// Result of visibility calculation
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct VisibilityResult {
    /// Whether the crescent is visible
    pub is_visible: bool,
    /// Visibility score (0-1)
    pub visibility_score: f64,
    /// Probability of visibility (0-100%)
    pub probability_percent: f64,
    /// Description of visibility
    pub description: String,
    /// Sky brightness at moon position (nits)
    pub sky_brightness: f64,
    /// Moon apparent magnitude
    pub moon_magnitude: f64,
    /// Contrast ratio (moon/sky)
    pub contrast_ratio: f64,
}

/// Observer configuration
#[derive(Debug, Clone)]
pub struct ObserverConfig {
    /// Observer altitude above sea level (meters)
    pub altitude: f64,
    /// Observer experience level (affects contrast threshold)
    pub experience_level: ExperienceLevel,
}

impl Default for ObserverConfig {
    fn default() -> Self {
        Self {
            altitude: 0.0,
            experience_level: ExperienceLevel::Experienced,
        }
    }
}

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub enum ExperienceLevel {
    Beginner,
    Experienced,
    Expert,
}

impl ExperienceLevel {
    /// Get contrast threshold based on experience level
    /// Typical values: 0.01-0.05 (1-5%)
    fn contrast_threshold(&self) -> f64 {
        match self {
            ExperienceLevel::Beginner => 0.05,     // 5%
            ExperienceLevel::Experienced => 0.025, // 2.5%
            ExperienceLevel::Expert => 0.01,       // 1%
        }
    }
}

/// Schaefer's visibility model
pub struct SchaeferModel {
    weather: WeatherData,
    observer: ObserverConfig,
}

impl SchaeferModel {
    pub fn new(weather: WeatherData, observer: ObserverConfig) -> Self {
        Self { weather, observer }
    }

    pub fn with_default() -> Self {
        Self {
            weather: WeatherData::default(),
            observer: ObserverConfig::default(),
        }
    }

    /// Calculate atmospheric extinction coefficient based on weather
    /// Uses Kasten-Young formula for optical air mass
    pub fn calculate_extinction(&self, altitude_deg: f64) -> f64 {
        // Base extinction from weather conditions
        let k_base = self.weather.extinction_coefficient;

        // Pressure correction (standard pressure = 1013.25 hPa)
        let pressure_factor = self.weather.pressure / 1013.25;

        // Temperature correction (standard = 20°C)
        let temp_factor = 1.0 + 0.003 * (self.weather.temperature - 20.0);

        // Humidity correction (water vapor affects extinction)
        let humidity_factor = 1.0 + 0.001 * (self.weather.humidity - 50.0);

        // Air mass approximation for altitude above horizon
        let z = 90.0 - altitude_deg; // Zenith angle
        let z_rad = z * PI / 180.0;

        // Air mass (approximate)
        let air_mass = if z < 70.0 {
            1.0 / z_rad.cos()
        } else {
            // For large zenith angles, use more accurate formula
            let h = altitude_deg * PI / 180.0;
            let R = 6371000.0; // Earth radius in meters
            let h_obs = self.observer.altitude;
            ((R + h_obs) / R * h.sin()).acos() / z_rad.cos()
        };

        // Calculate effective extinction
        k_base * pressure_factor * temp_factor * humidity_factor * air_mass.max(1.0)
    }

    /// Calculate sky brightness at a given altitude
    /// Returns brightness in nits (candela/m²)
    pub fn calculate_sky_brightness(&self, sun_altitude: f64, moon_altitude: f64) -> f64 {
        // Base sky brightness from astronomical twilight
        let base_brightness = if sun_altitude < -18.0 {
            // Astronomical night
            0.001 // nits
        } else if sun_altitude < -12.0 {
            // Nautical twilight
            0.01
        } else if sun_altitude < -6.0 {
            // Civil twilight
            1.0
        } else {
            // Daytime
            1000.0
        };

        // Moon contribution to sky brightness
        let moon_contribution = if moon_altitude > 0.0 {
            // Approximate moon glow contribution
            let moon_phase = 0.5; // Assume half moon for now
            let moon_factor = moon_phase * moon_altitude / 45.0; // Normalize
            moon_factor * 0.1 // Additional brightness from moon
        } else {
            0.0
        };

        base_brightness + moon_contribution
    }

    /// Calculate moon's apparent magnitude
    /// Based on moon phase and distance
    pub fn calculate_moon_magnitude(&self, phase: f64, distance_au: f64) -> f64 {
        // Full moon magnitude is about -12.74
        // New moon magnitude is much fainter due to dark side

        // Convert phase (0-1) to illumination factor
        let illumination = phase.sin();

        // Distance correction (closer = brighter)
        let distance_correction = -2.5 * (distance_au / 0.00257).log10();

        // Calculate apparent magnitude
        -12.74 + distance_correction + 2.5 * illumination.log10().abs()
    }

    /// Calculate contrast ratio between moon and sky
    pub fn calculate_contrast(
        &self,
        moon_altitude: f64,
        sun_altitude: f64,
        moon_phase: f64,
        moon_distance: f64,
    ) -> f64 {
        // Get sky brightness
        let sky_brightness = self.calculate_sky_brightness(sun_altitude, moon_altitude);

        // Get moon magnitude and convert to apparent brightness
        let moon_mag = self.calculate_moon_magnitude(moon_phase, moon_distance);

        // Convert magnitude to brightness (V-band)
        // B = B_0 * 10^(-0.4*m) where B_0 is reference brightness
        let moon_brightness = 10.0_f64.powf(-0.4 * moon_mag);

        // Contrast ratio
        let contrast = (moon_brightness - sky_brightness) / sky_brightness;

        contrast.abs()
    }

    /// Main visibility calculation
    pub fn calculate_visibility(
        &self,
        sun_altitude: f64,  // Sun altitude (degrees)
        _sun_azimuth: f64,  // Sun azimuth (degrees) - unused for now
        moon_altitude: f64, // Moon altitude (degrees)
        _moon_azimuth: f64, // Moon azimuth (degrees) - unused for now
        moon_phase: f64,    // Moon phase (0-1, 0=new, 0.5=full)
        moon_distance: f64, // Moon distance in AU
    ) -> VisibilityResult {
        // Calculate effective extinction at moon's altitude
        let extinction = self.calculate_extinction(moon_altitude);

        // Get contrast ratio
        let contrast =
            self.calculate_contrast(moon_altitude, sun_altitude, moon_phase, moon_distance);

        // Apply atmospheric extinction to contrast
        // Schaefer's model: contrast reduces with air mass
        let z = (90.0 - moon_altitude) * PI / 180.0;
        let air_mass = 1.0 / z.cos();
        let effective_contrast = contrast * (-extinction * air_mass).exp();

        // Get contrast threshold based on observer experience
        let threshold = self.observer.experience_level.contrast_threshold();

        // Determine visibility
        let is_visible = effective_contrast > threshold;

        // Calculate visibility score (0-1)
        let visibility_score = (effective_contrast / threshold).min(1.0);

        // Probability based on how much above threshold
        let probability_percent = if is_visible {
            ((effective_contrast / threshold - 1.0) * 20.0 + 50.0).min(99.0)
        } else {
            ((effective_contrast / threshold) * 50.0).max(1.0)
        };

        // Generate description
        let description = if probability_percent >= 90.0 {
            "Easily visible to naked eye".to_string()
        } else if probability_percent >= 70.0 {
            "Visible in good conditions".to_string()
        } else if probability_percent >= 50.0 {
            "May be visible with effort".to_string()
        } else if probability_percent >= 30.0 {
            "Difficult to see, requires clear sky".to_string()
        } else {
            "Very unlikely to be visible".to_string()
        };

        VisibilityResult {
            is_visible,
            visibility_score,
            probability_percent,
            description,
            sky_brightness: self.calculate_sky_brightness(sun_altitude, moon_altitude),
            moon_magnitude: self.calculate_moon_magnitude(moon_phase, moon_distance),
            contrast_ratio: effective_contrast,
        }
    }
}

/// Quick visibility check (simplified version for quick calculations)
pub fn quick_visibility_check(moon_altitude: f64, moon_phase: f64, elongation: f64) -> bool {
    // Simplified Schaefer-style check
    // Based on basic criteria from empirical observations

    // Moon must be above horizon
    if moon_altitude <= 0.0 {
        return false;
    }

    // Moon phase must be at least 1% illuminated
    // moon_phase is a fraction (0-1), so multiply by 100 to get percentage
    let illumination_percent = moon_phase * 100.0;
    if illumination_percent < 1.0 {
        return false;
    }

    // Elongation from sun must be sufficient
    if elongation < 5.0 {
        return false;
    }

    // Altitude threshold based on elongation
    let min_altitude = if elongation < 10.0 {
        8.0
    } else if elongation < 15.0 {
        5.0
    } else {
        3.0
    };

    moon_altitude >= min_altitude
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schaefer_model_default() {
        let model = SchaeferModel::with_default();

        // Test extinction at zenith
        let extinction = model.calculate_extinction(45.0);
        assert!(extinction > 0.0);
        println!("Extinction at 45°: {}", extinction);
    }

    #[test]
    fn test_moon_magnitude() {
        let model = SchaeferModel::with_default();

        // Full moon
        let mag = model.calculate_moon_magnitude(0.5, 0.00257);
        println!("Full moon magnitude: {}", mag);

        // New moon
        let mag = model.calculate_moon_magnitude(0.0, 0.00257);
        println!("New moon magnitude: {}", mag);
    }

    #[test]
    fn test_quick_visibility() {
        // Should be visible: moon high enough, good elongation
        assert!(quick_visibility_check(10.0, 0.1, 15.0));

        // Should not be visible: below horizon
        assert!(!quick_visibility_check(-5.0, 0.1, 15.0));

        // Should not be visible: elongation too small
        assert!(!quick_visibility_check(10.0, 0.1, 3.0));
    }
}
