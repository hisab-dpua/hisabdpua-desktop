// Test corrected moonset calculation
use tauri_app_lib::astronomy::moonrise_moonset::calculate_moonset_corrected;
use tauri_app_lib::*;

fn main() {
    let location = GeoLocation {
        name: None,
        latitude: -7.0 - 4.0 / 60.0 - 26.0 / 3600.0, // 7°04'26" S
        longitude: 106.0 + 31.0 / 60.0 + 53.0 / 3600.0, // 106°31'53" E
        elevation: 0.0,
        timezone: 7.0,
    };

    let date = GregorianDate {
        year: 2026,
        month: 2,
        day: 17.0,
    };

    println!("=== TESTING CORRECTED MOONSET CALCULATION ===\n");

    // VB6 Reference values
    let vb6_moonset: f64 = 18.2275; // hours (18:13:39)
    let vb6_sunset: f64 = 18.2877; // hours (18:17:21)
    let vb6_lag: f64 = -0.0617; // hours (-00h 03m 42s)

    // Calculate using corrected method
    let moonset_corrected = calculate_moonset_corrected(&location, &date);
    let sunset = astronomy::sun::calculate_sunset(&location, &date);
    let lag_corrected = moonset_corrected - sunset;

    println!("VB6 REFERENCE:");
    println!(
        "  Sunset:  {:.4} hours = {:02}:{:02}:{:02}",
        vb6_sunset,
        vb6_sunset.floor() as i32,
        ((vb6_sunset - vb6_sunset.floor()) * 60.0).floor() as i32,
        (((vb6_sunset - vb6_sunset.floor()) * 60.0
            - ((vb6_sunset - vb6_sunset.floor()) * 60.0).floor())
            * 60.0)
            .round() as i32
    );
    println!(
        "  Moonset: {:.4} hours = {:02}:{:02}:{:02}",
        vb6_moonset,
        vb6_moonset.floor() as i32,
        ((vb6_moonset - vb6_moonset.floor()) * 60.0).floor() as i32,
        (((vb6_moonset - vb6_moonset.floor()) * 60.0
            - ((vb6_moonset - vb6_moonset.floor()) * 60.0).floor())
            * 60.0)
            .round() as i32
    );
    println!(
        "  Lag:     {:.4} hours = {}h {}m {}s\n",
        vb6_lag,
        vb6_lag.abs().floor() as i32,
        ((vb6_lag.abs() - vb6_lag.abs().floor()) * 60.0).floor() as i32,
        (((vb6_lag.abs() - vb6_lag.abs().floor()) * 60.0
            - ((vb6_lag.abs() - vb6_lag.abs().floor()) * 60.0).floor())
            * 60.0)
            .round() as i32
    );

    println!("CORRECTED CALCULATION:");
    println!(
        "  Sunset:  {:.4} hours = {:02}:{:02}:{:02}",
        sunset,
        sunset.floor() as i32,
        ((sunset - sunset.floor()) * 60.0).floor() as i32,
        (((sunset - sunset.floor()) * 60.0 - ((sunset - sunset.floor()) * 60.0).floor()) * 60.0)
            .round() as i32
    );
    println!(
        "  Moonset: {:.4} hours = {:02}:{:02}:{:02}",
        moonset_corrected,
        moonset_corrected.floor() as i32,
        ((moonset_corrected - moonset_corrected.floor()) * 60.0).floor() as i32,
        (((moonset_corrected - moonset_corrected.floor()) * 60.0
            - ((moonset_corrected - moonset_corrected.floor()) * 60.0).floor())
            * 60.0)
            .round() as i32
    );
    println!(
        "  Lag:     {:.4} hours = {}h {}m {}s\n",
        lag_corrected,
        lag_corrected.abs().floor() as i32,
        ((lag_corrected.abs() - lag_corrected.abs().floor()) * 60.0).floor() as i32,
        (((lag_corrected.abs() - lag_corrected.abs().floor()) * 60.0
            - ((lag_corrected.abs() - lag_corrected.abs().floor()) * 60.0).floor())
            * 60.0)
            .round() as i32
    );

    // Check differences
    let moonset_diff = (moonset_corrected - vb6_moonset).abs();
    let lag_diff = (lag_corrected - vb6_lag).abs();

    println!("DIFFERENCES:");
    println!(
        "  Moonset difference: {:.4} hours = {:.1} minutes",
        moonset_diff,
        moonset_diff * 60.0
    );
    println!(
        "  Lag difference:     {:.4} hours = {:.1} seconds\n",
        lag_diff,
        lag_diff * 3600.0
    );

    // Pass/Fail criteria
    let moonset_ok = moonset_diff < 0.01; // < 0.01 hours = < 36 seconds
    let lag_ok = lag_diff < 0.01; // < 0.01 hours = < 36 seconds

    println!("VERIFICATION:");
    println!(
        "  Moonset: {} ({:.3} hours diff)",
        if moonset_ok { "✓ PASS" } else { "✗ FAIL" },
        moonset_diff
    );
    println!(
        "  Lag:     {} ({:.3} hours diff)",
        if lag_ok { "✓ PASS" } else { "✗ FAIL" },
        lag_diff
    );

    if moonset_ok && lag_ok {
        println!("\n🎉 ALL TESTS PASSED! Moonset calculation is now VB6-compatible.");
    } else {
        println!("\n⚠️  Some tests failed. Further investigation needed.");
    }
}
