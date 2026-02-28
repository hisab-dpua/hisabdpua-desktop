// Debug moonset calculation v2 - Search for moonset AFTER sunset
// Date: March 19, 2026

use tauri_app_lib::astronomy::ephemeris_utils::{
    get_moon_position_data, modulus_vb6, refraction_apparent_altitude, ymd_to_jd,
};
use tauri_app_lib::astronomy::sun_vb6::delta_t;
use tauri_app_lib::{GeoLocation, GregorianDate};

/// Calculate moon altitude at a given local time
fn calculate_moon_altitude(
    location: &GeoLocation,
    y: i32,
    m: u8,
    d: f64, // Local day with fractional time
    tz: f64,
) -> f64 {
    let l = location.latitude;
    let b = location.longitude;
    let la = l.to_radians();

    // Get moon position at this local time
    let moon = get_moon_position_data(location, y, m, d, tz);

    // Calculate local sidereal time
    // theta = GMST + longitude
    let theta = moon.gmst + b;

    // Hour angle = theta - right ascension
    let ha = theta - moon.ra;

    // Convert to altitude using standard formula
    // sin(alt) = sin(lat)*sin(dec) + cos(lat)*cos(dec)*cos(ha)
    let dec_rad = moon.dec.to_radians();
    let ha_rad = ha.to_radians();
    let lat_rad = la;

    let sin_alt = lat_rad.sin() * dec_rad.sin() + lat_rad.cos() * dec_rad.cos() * ha_rad.cos();

    sin_alt.asin().to_degrees()
}

/// Find moonset after a given start time by searching
fn find_moonset_after(
    location: &GeoLocation,
    date: &GregorianDate,
    start_hour: f64, // Local hours from midnight
) -> f64 {
    let y = date.year;
    let m = date.month as u8;
    let d = date.day;
    let tz = location.timezone;

    // Search in 10-minute intervals starting from start_hour
    let interval = 10.0 / 60.0; // 10 minutes in hours
    let mut prev_alt = calculate_moon_altitude(location, y, m, d + start_hour / 24.0, tz);
    let mut current_hour = start_hour + interval;

    println!(
        "  Searching for moonset after {:.2}h (alt={:.2}°)",
        start_hour, prev_alt
    );

    // Search for up to 24 hours
    while current_hour < start_hour + 24.0 {
        let current_alt = calculate_moon_altitude(location, y, m, d + current_hour / 24.0, tz);

        // Check if moon crossed below horizon (0°)
        // For simplicity, we use 0° as horizon (can add refraction correction later)
        if prev_alt > 0.0 && current_alt <= 0.0 {
            // Found moonset - interpolate for more precision
            let fraction = prev_alt / (prev_alt - current_alt);
            let moonset_hour = current_hour - interval * (1.0 - fraction);
            println!(
                "  Found moonset at {:.2}h (alt: {:.2}° -> {:.2}°)",
                moonset_hour, prev_alt, current_alt
            );
            return moonset_hour;
        }

        prev_alt = current_alt;
        current_hour += interval;
    }

    // No moonset found in 24 hours - this shouldn't happen for young crescent
    println!("  WARNING: No moonset found in 24 hours!");
    -1.0
}

fn main() {
    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║   DEBUG: Moonset After Sunset - March 19, 2026               ║");
    println!("╚════════════════════════════════════════════════════════════════╝\n");

    // Serang
    let serang = GeoLocation {
        name: Some("Serang".to_string()),
        latitude: -6.1725,
        longitude: 106.1591,
        elevation: 10.0,
        timezone: 7.0,
    };

    // Jakarta
    let jakarta = GeoLocation {
        name: Some("Jakarta".to_string()),
        latitude: -6.1699,
        longitude: 106.8309,
        elevation: 10.0,
        timezone: 7.0,
    };

    let date = GregorianDate {
        year: 2026,
        month: 3,
        day: 19.0,
    };

    // Sunset times from reference
    let serang_sunset = 18.0 + 6.0 / 60.0 + 39.0 / 3600.0; // 18:06:39
    let jakarta_sunset = 18.0 + 3.0 / 60.0 + 58.0 / 3600.0; // 18:03:58

    println!("=== SERANG ===");
    println!("  Sunset: {:.4}h = 18:06:39", serang_sunset);
    let serang_moonset = find_moonset_after(&serang, &date, serang_sunset);
    println!(
        "  Moonset: {:.4}h = {:02}:{:02}",
        serang_moonset,
        serang_moonset as i32,
        ((serang_moonset - serang_moonset.floor()) * 60.0) as i32
    );
    let serang_lag = serang_moonset - serang_sunset;
    println!(
        "  Lag: {:.4}h = {:.1}h {:.0}m",
        serang_lag,
        serang_lag.floor(),
        (serang_lag.fract() * 60.0)
    );

    println!("\n=== JAKARTA ===");
    println!("  Sunset: {:.4}h = 18:03:58", jakarta_sunset);
    let jakarta_moonset = find_moonset_after(&jakarta, &date, jakarta_sunset);
    println!(
        "  Moonset: {:.4}h = {:02}:{:02}",
        jakarta_moonset,
        jakarta_moonset as i32,
        ((jakarta_moonset - jakarta_moonset.floor()) * 60.0) as i32
    );
    let jakarta_lag = jakarta_moonset - jakarta_sunset;
    println!(
        "  Lag: {:.4}h = {:.1}h {:.0}m",
        jakarta_lag,
        jakarta_lag.floor(),
        (jakarta_lag.fract() * 60.0)
    );

    println!("\n=== EXPECTED (from reference) ===");
    println!("  Serang: Moonset 23:47:56, Lag 5h 41m");
    println!("  Jakarta: Moonset 05:45:28 (next day), Lag 11h 41m");

    println!("\n=== COMPARISON ===");
    println!(
        "  Serang moonset diff: {:.2} hours",
        serang_moonset - (23.0 + 47.0 / 60.0 + 56.0 / 3600.0)
    );
    println!(
        "  Jakarta moonset diff: {:.2} hours",
        jakarta_moonset - (5.0 + 45.0 / 60.0 + 28.0 / 3600.0 + 24.0)
    ); // Add 24h for next day
}
