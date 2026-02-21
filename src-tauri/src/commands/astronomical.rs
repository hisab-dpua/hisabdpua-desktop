//! Astronomical data command handler

use crate::astronomy::astro_provider::{create_provider, EngineType, ProviderPosition};
use crate::{GeoLocation, GregorianDate};

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct AstronomicalDataResponse {
    pub observation_date: GregorianDate,
    pub location: GeoLocation,
    pub sun_position: ProviderPosition,
    pub moon_position: ProviderPosition,
    pub moon_phase: f64,       // 0-1 (0=new, 0.5=full, 1=new)
    pub moon_age_hours: f64,   // Jam sejak new moon
    pub moon_altitude: f64,    // Altitude di atas horizon
    pub moon_distance_km: f64, // Distance ke bumi
    pub sunset_time: f64,      // Waktu maghrib dalam jam
    pub day_name: String,      // Hari + Pasaran (e.g. "Senin Legi")
    pub timestamp: String,
}

/// Get astronomical data untuk lokasi dan tanggal tertentu
#[tauri::command]
pub fn get_astronomical_data_command(
    location: GeoLocation,
    year: i32,
    month: u8,
    day: u8,
    hour: f64,
    minute: f64,
    engine_type: EngineType,
) -> Result<AstronomicalDataResponse, String> {
    // Validate input
    if hour < 0.0 || hour >= 24.0 {
        return Err("Invalid hour (0-23)".to_string());
    }
    if minute < 0.0 || minute >= 60.0 {
        return Err("Invalid minute (0-59)".to_string());
    }

    // Create date dengan waktu
    let observation_date = GregorianDate {
        year,
        month,
        day: day as f64 + (hour / 24.0) + (minute / 1440.0),
    };

    // Convert to Julian Day
    let jd = crate::calendar::gregorian_to_jd(&observation_date);

    // Create provider based on requested engine
    let provider = create_provider(&engine_type);

    // Get celestial positions using Provider
    let sun_pos = provider
        .get_sun_position(jd, &location)
        .map_err(|e| format!("Failed calculating sun position: {}", e))?;
    let moon_pos = provider
        .get_moon_position(jd, &location)
        .map_err(|e| format!("Failed calculating moon position: {}", e))?;

    // Get lunar information
    let moon_phase = provider
        .get_moon_phase(jd)
        .map_err(|e| format!("Failed calculating moon phase: {}", e))?;

    // Fallback age since new moon & altitude until traits are expanded or calculating manually
    // MeeusProvider returns precise distance in km, while EngineProvider varies.
    // Provider trait already standardizes distance to km for moon.
    let moon_age_hours = crate::astronomy::age_since_new_moon(jd);

    // Get sunset time
    let sunset_hour = provider
        .calculate_sunset(&location, &observation_date)
        .map_err(|e| format!("Failed calculating sunset: {}", e))?;

    // Get moon altitude at observation time (fallback to classic temporarily)
    let moon_altitude = crate::astronomy::altitude_at_sunset(&location, &observation_date, false);

    // Moon distance (provider returns direct distances)
    let moon_distance_km = moon_pos.distance;

    Ok(AstronomicalDataResponse {
        observation_date,
        location,
        sun_position: sun_pos,
        moon_position: moon_pos,
        moon_phase,
        moon_age_hours,
        moon_altitude,
        moon_distance_km,
        sunset_time: sunset_hour,
        day_name: crate::calendar::javanese::get_full_day_name(jd),
        timestamp: chrono::Local::now().to_rfc3339(),
    })
}

/// Get astronomical data menggunakan tanggal Hijriah
#[tauri::command]
pub fn get_astronomical_data_hijri_command(
    location: GeoLocation,
    hijri_year: i32,
    hijri_month: u8,
    hijri_day: u8,
    hour: f64,
    minute: f64,
    engine_type: EngineType,
) -> Result<AstronomicalDataResponse, String> {
    // Validate time input
    if hour < 0.0 || hour >= 24.0 {
        return Err("Invalid hour (0-23)".to_string());
    }
    if minute < 0.0 || minute >= 60.0 {
        return Err("Invalid minute (0-59)".to_string());
    }

    // Convert Hijri to Gregorian
    let hijri_date = crate::calendar::HijriDate::new(hijri_year, hijri_month, hijri_day);
    let gregorian_date = crate::calendar::hijri_to_gregorian(&hijri_date);

    // Call the Gregorian version with the converted date
    get_astronomical_data_command(
        location,
        gregorian_date.year,
        gregorian_date.month,
        gregorian_date.day as u8,
        hour,
        minute,
        engine_type,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invalid_hour() {
        let location = GeoLocation {
            name: None,
            latitude: -6.2,
            longitude: 106.8,
            elevation: 0.0,
            timezone: 7.0,
        };

        let result =
            get_astronomical_data_command(location, 2024, 1, 15, 25.0, 0.0, EngineType::Meeus);
        assert!(result.is_err());
    }

    #[test]
    fn test_valid_input() {
        let location = GeoLocation {
            name: None,
            latitude: -6.2,
            longitude: 106.8,
            elevation: 0.0,
            timezone: 7.0,
        };

        let result =
            get_astronomical_data_command(location, 2024, 1, 15, 12.0, 0.0, EngineType::Meeus);
        assert!(result.is_ok());
    }
}
