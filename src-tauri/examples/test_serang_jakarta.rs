// Test Serang vs Jakarta moonset calculation
// Date: March 19, 2026

use tauri_app_lib::astronomy::ephemeris_utils::calculate_moonset;
use tauri_app_lib::astronomy::sun::calculate_sunset;
use tauri_app_lib::{GeoLocation, GregorianDate};

fn main() {
    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║   Test: Serang vs Jakarta Moonset - March 19, 2026             ║");
    println!("╚════════════════════════════════════════════════════════════════╝\n");

    // Serang: 106.1591°E
    let serang = GeoLocation {
        name: Some("Serang".to_string()),
        latitude: -6.1725,
        longitude: 106.1591,
        elevation: 10.0,
        timezone: 7.0,
    };

    // Jakarta: 106.8309°E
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

    println!(
        "Serang:  Latitude: {:.4}°, Longitude: {:.4}°",
        serang.latitude, serang.longitude
    );
    println!(
        "Jakarta: Latitude: {:.4}°, Longitude: {:.4}°",
        jakarta.latitude, jakarta.longitude
    );
    println!(
        "Longitude difference: {:.2}° (~{:.1} minutes time)\n",
        jakarta.longitude - serang.longitude,
        (jakarta.longitude - serang.longitude) * 4.0 // 1 degree = 4 minutes
    );

    // Calculate for Serang
    let serang_sunset = calculate_sunset(&serang, &date);
    let serang_moonset = calculate_moonset(&serang, &date);
    let serang_lag = serang_moonset - serang_sunset;

    // Calculate for Jakarta
    let jakarta_sunset = calculate_sunset(&jakarta, &date);
    let jakarta_moonset = calculate_moonset(&jakarta, &date);
    let jakarta_lag = jakarta_moonset - jakarta_sunset;

    // Debug raw values
    println!("\nDEBUG RAW VALUES:");
    println!("  Serang moonset raw: {:.4} hours", serang_moonset);
    println!("  Jakarta moonset raw: {:.4} hours", jakarta_moonset);

    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║ SERANG                                                         ║");
    println!("╠════════════════════════════════════════════════════════════════╣");
    println!(
        "  Sunset:  {:.4} hours = {:02}:{:02}:{:02}",
        serang_sunset,
        serang_sunset as i32,
        ((serang_sunset - serang_sunset.floor()) * 60.0) as i32,
        (((serang_sunset - serang_sunset.floor()) * 60.0
            - ((serang_sunset - serang_sunset.floor()) * 60.0).floor())
            * 60.0) as i32
    );
    println!(
        "  Moonset: {:.4} hours = {:02}:{:02}:{:02}",
        serang_moonset,
        serang_moonset as i32,
        ((serang_moonset - serang_moonset.floor()) * 60.0) as i32,
        (((serang_moonset - serang_moonset.floor()) * 60.0
            - ((serang_moonset - serang_moonset.floor()) * 60.0).floor())
            * 60.0) as i32
    );
    println!(
        "  Lag:     {:.4} hours = {:.1} hours {:.0} minutes",
        serang_lag,
        serang_lag.floor(),
        (serang_lag - serang_lag.floor()) * 60.0
    );

    println!("\n╔════════════════════════════════════════════════════════════════╗");
    println!("║ JAKARTA                                                        ║");
    println!("╠════════════════════════════════════════════════════════════════╣");
    println!(
        "  Sunset:  {:.4} hours = {:02}:{:02}:{:02}",
        jakarta_sunset,
        jakarta_sunset as i32,
        ((jakarta_sunset - jakarta_sunset.floor()) * 60.0) as i32,
        (((jakarta_sunset - jakarta_sunset.floor()) * 60.0
            - ((jakarta_sunset - jakarta_sunset.floor()) * 60.0).floor())
            * 60.0) as i32
    );
    println!(
        "  Moonset: {:.4} hours = {:02}:{:02}:{:02}",
        jakarta_moonset,
        jakarta_moonset as i32,
        ((jakarta_moonset - jakarta_moonset.floor()) * 60.0) as i32,
        (((jakarta_moonset - jakarta_moonset.floor()) * 60.0
            - ((jakarta_moonset - jakarta_moonset.floor()) * 60.0).floor())
            * 60.0) as i32
    );
    println!(
        "  Lag:     {:.4} hours = {:.1} hours {:.0} minutes",
        jakarta_lag,
        jakarta_lag.floor(),
        (jakarta_lag - jakarta_lag.floor()) * 60.0
    );

    println!("\n╔════════════════════════════════════════════════════════════════╗");
    println!("║ COMPARISON                                                     ║");
    println!("╠════════════════════════════════════════════════════════════════╣");
    println!(
        "  Sunset difference:   {:.4} hours = {:.1} minutes",
        serang_sunset - jakarta_sunset,
        (serang_sunset - jakarta_sunset) * 60.0
    );
    println!(
        "  Moonset difference:  {:.4} hours = {:.1} minutes",
        serang_moonset - jakarta_moonset,
        (serang_moonset - jakarta_moonset) * 60.0
    );
    println!(
        "  Lag difference:      {:.4} hours = {:.1} minutes",
        serang_lag - jakarta_lag,
        (serang_lag - jakarta_lag) * 60.0
    );

    // Check if Jakarta moonset is on next day (bug indicator)
    if jakarta_moonset > 24.0 {
        println!(
            "\n  ⚠️  BUG DETECTED: Jakarta moonset > 24 hours ({:.2})",
            jakarta_moonset
        );
        println!("      This means moonset is calculated for NEXT DAY instead of same day!");
    }

    // Expected behavior
    println!("\n╔════════════════════════════════════════════════════════════════╗");
    println!("║ EXPECTED BEHAVIOR                                              ║");
    println!("╠════════════════════════════════════════════════════════════════╣");
    println!("  For cities ~75 km apart with ~0.67° longitude difference:");
    println!("  - Sunset difference should be ~2-3 minutes");
    println!("  - Moonset difference should be ~2-3 minutes");
    println!("  - Lag time should be nearly identical");
    println!(
        "\n  Current result: Moonset differs by {:.1} hours (BUG!)",
        (serang_moonset - jakarta_moonset).abs()
    );

    println!("\n╚════════════════════════════════════════════════════════════════╝");
}
