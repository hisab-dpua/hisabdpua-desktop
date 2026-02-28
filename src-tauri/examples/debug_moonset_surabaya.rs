//! Debug script untuk menganalisis perhitungan moonset di Surabaya dan Palangkaraya

use tauri_app_lib::astronomy::ephemeris_utils::calculate_moonset;
use tauri_app_lib::{GeoLocation, GregorianDate};

fn main() {
    println!("╔════════════════════════════════════════════════════════════════════════════════╗");
    println!("║           DEBUG MOONSET - SURABAYA vs PALANGKARAYA                            ║");
    println!("║           Tanggal: 19 Maret 2026                                              ║");
    println!(
        "╚════════════════════════════════════════════════════════════════════════════════╝\n"
    );

    let cities = vec![
        ("Surabaya", -7.25, 112.75, 7.0),
        ("Palangkaraya", -2.21, 113.91, 7.0),
        ("Jakarta", -6.18, 106.83, 7.0), // Reference for comparison
    ];

    let date = GregorianDate {
        year: 2026,
        month: 3,
        day: 19.0,
    };

    for (name, lat, lon, tz) in &cities {
        let location = GeoLocation {
            name: Some(name.to_string()),
            latitude: *lat,
            longitude: *lon,
            elevation: 10.0,
            timezone: *tz,
        };

        println!("═══════════════════════════════════════════════════════════════════════════════");
        println!("  Kota: {}", name);
        println!("  Koordinat: {:.4}°, {:.4}° | TZ: UTC{}", lat, lon, tz);
        println!("═══════════════════════════════════════════════════════════════════════════════");

        // Calculate moonset
        let moonset_hour = calculate_moonset(&location, &date);

        // Calculate sunset for reference
        let sunset_hour = tauri_app_lib::astronomy::calculate_sunset(&location, &date);

        println!(
            "  Sunset:  {:02}:{:02}:{:02} LT",
            sunset_hour as i32,
            ((sunset_hour - sunset_hour.floor()) * 60.0) as i32,
            (((sunset_hour - sunset_hour.floor()) * 60.0
                - ((sunset_hour - sunset_hour.floor()) * 60.0).floor())
                * 60.0) as i32
        );

        println!(
            "  Moonset: {:02}:{:02}:{:02} LT",
            moonset_hour as i32,
            ((moonset_hour - moonset_hour.floor()) * 60.0) as i32,
            (((moonset_hour - moonset_hour.floor()) * 60.0
                - ((moonset_hour - moonset_hour.floor()) * 60.0).floor())
                * 60.0) as i32
        );

        let lag_time = (moonset_hour - sunset_hour) * 60.0;
        println!("  Lag Time: {:.1} menit", lag_time);

        // Convert to UT and JD for debugging
        let moonset_ut = moonset_hour - tz;
        let jd = tauri_app_lib::calendar::gregorian_to_jd(&date);
        let moonset_jd = jd + (moonset_ut / 24.0);

        println!("  Moonset UT: {:.4} hours", moonset_ut);
        println!("  Moonset JD: {:.6}", moonset_jd);
        println!();
    }

    // Additional debug: Check moon altitude at sunset for each city
    println!("═══════════════════════════════════════════════════════════════════════════════");
    println!("                    MOON ALTITUDE AT SUNSET (TOPOCENTRIC)                      ");
    println!("═══════════════════════════════════════════════════════════════════════════════\n");

    for (name, lat, lon, tz) in &cities {
        let location = GeoLocation {
            name: Some(name.to_string()),
            latitude: *lat,
            longitude: *lon,
            elevation: 10.0,
            timezone: *tz,
        };

        let sunset_hour = tauri_app_lib::astronomy::calculate_sunset(&location, &date);
        let sunset_ut = sunset_hour - tz;
        let jd = tauri_app_lib::calendar::gregorian_to_jd(&date);
        let sunset_jd = jd + (sunset_ut / 24.0);

        let altitude =
            tauri_app_lib::astronomy::topocentric::moon_altitude_topocentric(&location, sunset_jd);

        println!("  {}: Altitude at sunset = {:.4}°", name, altitude);
    }
    println!();
}
