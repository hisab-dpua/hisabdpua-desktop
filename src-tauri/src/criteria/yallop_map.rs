// Module untuk kriteria visibilitas Yallop khusus untuk Map Generation
// Berbeda dari yallop.rs yang digunakan untuk Calculate menu
// Map generation menggunakan longitude offset, bukan timezone

use crate::map::color::VisibilityCode;
use crate::{GeoLocation, GregorianDate};

/// Evaluasi Yallop khusus untuk map generation (tanpa timezone)
/// Menggunakan longitude offset seperti referensi project
pub fn evaluate_yallop_for_map(
    location: &GeoLocation,
    date: &GregorianDate,
    is_evening: bool,
    conj_jd: f64,
) -> (VisibilityCode, f64) {
    // Base JD at noon UT (matching reference: AstroTime::from_utc(year, month, day, 12, 0, 0.0))
    let base_jd = crate::calendar::gregorian_to_jd(date) + 0.5;

    // Adjust time based on longitude (matching reference: -longitude/360.0)
    // This converts UT to local solar time
    let adjusted_jd = base_jd - (location.longitude / 360.0);

    // Convert adjusted JD back to date for sunset calculation
    let adjusted_date = crate::calendar::jd_to_gregorian(adjusted_jd);

    // Create location with ZERO timezone AND ZERO longitude
    // This is critical: we've already adjusted the time, so we don't want
    // calculate_sunset to apply any additional timezone or longitude correction
    let map_location = GeoLocation {
        name: None,
        latitude: location.latitude,
        longitude: 0.0, // CRITICAL: Zero longitude to prevent kwd correction
        elevation: 0.0,
        timezone: 0.0, // CRITICAL: Zero timezone
    };

    // Calculate sunset/moonset at this adjusted time
    let (sun_hour, moon_hour) = if is_evening {
        let sunset = crate::astronomy::sun::calculate_sunset(&map_location, &adjusted_date);
        let moonset =
            crate::astronomy::ephemeris_utils::calculate_moonset(&map_location, &adjusted_date);
        (sunset, moonset)
    } else {
        let sunrise = crate::astronomy::sun::calculate_sunrise(&map_location, &adjusted_date);
        let moonrise =
            crate::astronomy::ephemeris_utils::calculate_moonrise(&map_location, &adjusted_date);
        (sunrise, moonrise)
    };

    // Check for geometric impossibility
    if sun_hour > 900.0 || moon_hour > 900.0 || sun_hour.is_nan() || moon_hour.is_nan() {
        return (VisibilityCode::H, adjusted_jd);
    }

    // Calculate lag time
    let mut lag_time = if is_evening {
        moon_hour - sun_hour
    } else {
        sun_hour - moon_hour
    };

    // Handle day wrapping
    if lag_time < -12.0 {
        lag_time += 24.0;
    } else if lag_time > 12.0 {
        lag_time -= 24.0;
    }

    // Convert sun_hour to JD for conjunction check
    let sun_jd = adjusted_jd + (sun_hour / 24.0);

    // Check if before new moon
    let before_new_moon = if is_evening {
        sun_jd < conj_jd
    } else {
        sun_jd > conj_jd
    };

    // Check for negative conditions (matching reference logic)
    if lag_time < 0.0 && before_new_moon {
        return (VisibilityCode::J, sun_jd); // Both conditions
    }
    if lag_time < 0.0 {
        return (VisibilityCode::I, sun_jd); // Moonset before sunset
    }
    if before_new_moon {
        return (VisibilityCode::G, sun_jd); // Before new moon
    }

    // Calculate best time (4/9 of lag time after sunset)
    let best_time_offset = if is_evening {
        lag_time * 4.0 / 9.0
    } else {
        -(lag_time * 4.0 / 9.0)
    };

    let best_time_hour = sun_hour + best_time_offset;
    let best_time_jd = adjusted_jd + (best_time_hour / 24.0);

    // Use the existing yallop evaluation for the rest of the calculation
    // by creating a temporary location with the original coordinates
    let temp_location = GeoLocation {
        name: None,
        latitude: location.latitude,
        longitude: location.longitude,
        elevation: 0.0,
        timezone: 0.0,
    };

    let result =
        crate::criteria::yallop::evaluate_yallop(&temp_location, date, is_evening, conj_jd);

    // Return the visibility code from yallop but use our calculated observation time
    (result.visibility_code, best_time_jd)
}
