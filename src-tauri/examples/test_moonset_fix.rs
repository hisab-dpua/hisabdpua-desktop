// Test moonset calculation fix for March 19, 2026

use tauri_app_lib::astronomy::ephemeris_utils::calculate_moonset;
use tauri_app_lib::{GeoLocation, GregorianDate};

fn main() {
    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║   TEST: Moonset Fix - March 19, 2026                         ║");
    println!("╚════════════════════════════════════════════════════════════════╝\n");

    let serang = GeoLocation {
        name: Some("Serang".to_string()),
        latitude: -6.1725,
        longitude: 106.1591,
        elevation: 10.0,
        timezone: 7.0,
    };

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

    // Expected moonset times
    let serang_expected = 23.0 + 47.0 / 60.0 + 56.0 / 3600.0; // 23:47:56
    let jakarta_expected = 24.0 + 5.0 + 45.0 / 60.0 + 28.0 / 3600.0; // 05:45:28 next day

    println!("=== SERANG ===");
    println!(
        "  Location: lat={}, lon={}, tz=+{}",
        serang.latitude, serang.longitude, serang.timezone
    );
    println!("  Sunset: {:.4}h = 18:06:39", serang_sunset);

    let serang_moonset = calculate_moonset(&serang, &date);
    let serang_h = serang_moonset as i32;
    let serang_m = ((serang_moonset - serang_h as f64) * 60.0) as i32;
    let serang_s = ((serang_moonset - serang_h as f64 - serang_m as f64 / 60.0) * 3600.0) as i32;

    if serang_moonset > 24.0 {
        println!(
            "  Moonset: {:.4}h = {:02}:{:02}:{:02} (next day)",
            serang_moonset,
            serang_h - 24,
            serang_m,
            serang_s
        );
    } else {
        println!(
            "  Moonset: {:.4}h = {:02}:{:02}:{:02}",
            serang_moonset, serang_h, serang_m, serang_s
        );
    }

    let serang_diff = serang_moonset - serang_expected;
    let serang_lag = serang_moonset - serang_sunset;
    let serang_lag_h = serang_lag as i32;
    let serang_lag_m = ((serang_lag - serang_lag_h as f64) * 60.0) as i32;
    let serang_lag_s =
        ((serang_lag - serang_lag_h as f64 - serang_lag_m as f64 / 60.0) * 3600.0) as i32;

    println!("  Expected: 23:47:56");
    println!(
        "  Diff: {:.4} hours ({:.1} minutes)",
        serang_diff,
        serang_diff * 60.0
    );
    println!(
        "  Lag: {}h {:02}m {:02}s",
        serang_lag_h, serang_lag_m, serang_lag_s
    );
    println!("  Expected lag: 5h 41m 17s");

    println!("\n=== JAKARTA ===");
    println!(
        "  Location: lat={}, lon={}, tz=+{}",
        jakarta.latitude, jakarta.longitude, jakarta.timezone
    );
    println!("  Sunset: {:.4}h = 18:03:58", jakarta_sunset);

    let jakarta_moonset = calculate_moonset(&jakarta, &date);
    let jakarta_h = jakarta_moonset as i32;
    let jakarta_m = ((jakarta_moonset - jakarta_h as f64) * 60.0) as i32;
    let jakarta_s =
        ((jakarta_moonset - jakarta_h as f64 - jakarta_m as f64 / 60.0) * 3600.0) as i32;

    if jakarta_moonset > 24.0 {
        println!(
            "  Moonset: {:.4}h = {:02}:{:02}:{:02} (next day)",
            jakarta_moonset,
            jakarta_h - 24,
            jakarta_m,
            jakarta_s
        );
    } else {
        println!(
            "  Moonset: {:.4}h = {:02}:{:02}:{:02}",
            jakarta_moonset, jakarta_h, jakarta_m, jakarta_s
        );
    }

    let jakarta_diff = jakarta_moonset - jakarta_expected;
    let jakarta_lag = jakarta_moonset - jakarta_sunset;
    let jakarta_lag_h = jakarta_lag as i32;
    let jakarta_lag_m = ((jakarta_lag - jakarta_lag_h as f64) * 60.0) as i32;
    let jakarta_lag_s =
        ((jakarta_lag - jakarta_lag_h as f64 - jakarta_lag_m as f64 / 60.0) * 3600.0) as i32;

    println!("  Expected: 05:45:28 (next day, ~29.76 hours)");
    println!(
        "  Diff: {:.4} hours ({:.1} minutes)",
        jakarta_diff,
        jakarta_diff * 60.0
    );
    println!(
        "  Lag: {}h {:02}m {:02}s",
        jakarta_lag_h, jakarta_lag_m, jakarta_lag_s
    );
    println!("  Expected lag: 11h 41m 30s");

    println!("\n=== SUMMARY ===");
    let serang_ok = serang_diff.abs() < 0.1; // Within 6 minutes
    let jakarta_ok = jakarta_diff.abs() < 0.1; // Within 6 minutes

    if serang_ok {
        println!("  ✓ Serang: PASS (diff = {:.1} min)", serang_diff * 60.0);
    } else {
        println!("  ✗ Serang: FAIL (diff = {:.1} min)", serang_diff * 60.0);
    }

    if jakarta_ok {
        println!("  ✓ Jakarta: PASS (diff = {:.1} min)", jakarta_diff * 60.0);
    } else {
        println!("  ✗ Jakarta: FAIL (diff = {:.1} min)", jakarta_diff * 60.0);
    }

    if serang_ok && jakarta_ok {
        println!("\n  🎉 All tests PASSED!");
    } else {
        println!("\n  ⚠️ Some tests FAILED");
    }
}
