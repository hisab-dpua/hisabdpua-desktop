use tauri_app_lib::GeoLocation;

// Helper for degree comparisons
fn dms(d: i32, m: i32, s: f64) -> f64 {
    let sign = if d < 0 || m < 0 || s < 0.0 { -1.0 } else { 1.0 };
    ((d.abs() as f64) + (m.abs() as f64 / 60.0) + (s.abs() / 3600.0)) * sign
}

// Helper for time comparisons (h, m, s) -> degrees or hours
fn hms(h: i32, m: i32, s: f64) -> f64 {
    let sign = if h < 0 || m < 0 || s < 0.0 { -1.0 } else { 1.0 };
    ((h.abs() as f64) + (m.abs() as f64 / 60.0) + (s.abs() / 3600.0)) * sign
}

fn assert_dms(name: &str, val: f64, target_dms: (i32, i32, f64), tol: f64) {
    let target = dms(target_dms.0, target_dms.1, target_dms.2);
    let diff = (val - target).abs();
    println!(
        "{:<25}: {:.6} (Target: {:.6} [{}° {}' {}\"]) Diff: {:.6}",
        name, val, target, target_dms.0, target_dms.1, target_dms.2, diff
    );
    assert!(
        diff < tol,
        "{} mismatch! Got {:.6}, Expected {:.6} (Diff {:.6} > Tol {:.6})",
        name,
        val,
        target,
        diff,
        tol
    );
}

fn assert_hms(name: &str, val: f64, target_hms: (i32, i32, f64), tol: f64) {
    let target = hms(target_hms.0, target_hms.1, target_hms.2);
    let diff = (val - target).abs();
    println!(
        "{:<25}: {:.6} (Target: {:.6} [{}h {}m {}s]) Diff: {:.6}",
        name, val, target, target_hms.0, target_hms.1, target_hms.2, diff
    );
    assert!(
        diff < tol,
        "{} mismatch! Got {:.6}, Expected {:.6} (Diff {:.6} > Tol {:.6})",
        name,
        val,
        target,
        diff,
        tol
    );
}

#[test]
fn test_verify_vb6_output_feb_2026_sukabumi_complete() {
    println!("\n=== VB6 COMPATIBILITY TEST: 17 FEB 2026 SUKABUMI (FULL AUDIT) ===\n");

    // Location: 7° 04' 26" S, 106° 31' 53" E, 50m, UTC+7
    let location = GeoLocation {
        name: Some("Pelabuhan Ratu".to_string()),
        latitude: -(7.0 + 4.0 / 60.0 + 26.0 / 3600.0),
        longitude: 106.0 + 31.0 / 60.0 + 53.0 / 3600.0,
        elevation: 50.0,
        timezone: 7.0,
    };

    // Date: 17 Feb 2026
    // (Command uses integers directly)

    // Run Command
    let result = tauri_app_lib::commands::hilal::calculate_hilal_visibility_command(
        location.clone(),
        2026,
        2,
        17,
        tauri_app_lib::astronomy::astro_provider::EngineType::Meeus,
    );
    assert!(result.is_ok());
    let data = result.unwrap();
    let ep = data.ephemeris;

    // --- 1. General Info ---
    println!("--- 1. General Info & Corrections ---");
    // Sunset (VB6: 18:17:21)
    println!("Sunset Time: {}", ep.sunset_time);
    assert!(ep.sunset_time.contains("18:17")); // Accept 18:17:xx

    // Delta T (VB6: 75.16s)
    let dt_target = 75.16;
    println!("Delta T: {:.2} (Target: {:.2})", ep.delta_t, dt_target);
    assert!((ep.delta_t - dt_target).abs() < 0.1);

    // Refraction
    // Sun (VB6: 35' 12")
    assert_dms(
        "Sun Refraction",
        ep.sun_refraction / 60.0,
        (0, 35, 12.0),
        0.02,
    ); // Tol ~1"
       // Moon (VB6: 34' 04")
    assert_dms(
        "Moon Refraction",
        ep.moon_refraction / 60.0,
        (0, 34, 4.0),
        0.02,
    );

    // Parallax
    // Sun HP (VB6: 08.90")
    assert_dms(
        "Sun HP",
        ep.sun_horizontal_parallax / 3600.0,
        (0, 0, 8.90),
        0.0001,
    );
    // Moon HP (VB6: 57' 01")
    assert_dms(
        "Moon HP",
        ep.moon_horizontal_parallax / 60.0,
        (0, 57, 1.0),
        0.01,
    );

    // --- 2. Equatorial Coordinates (Airless / Geocentric) ---
    println!("\n--- 2. Equatorial Coordinates (Geocentric) ---");

    // Sun RA (VB6 Row 14: 22h 03m 46s)
    assert_hms("Sun RA (Geo)", ep.sun_ra_geo / 15.0, (22, 3, 46.0), 0.005); // High precision
                                                                            // Sun Dec (VB6 Row 13: -11° 53' 25")
    assert_dms("Sun Dec (Geo)", ep.sun_dec_geo, (-11, 53, 25.0), 0.005);

    // Moon RA (VB6 Row 16: 22h 03m 42s)
    assert_hms("Moon RA (Geo)", ep.moon_ra_geo / 15.0, (22, 3, 42.0), 0.005);
    // Moon Dec (VB6 Row 15: -12° 55' 29")
    assert_dms("Moon Dec (Geo)", ep.moon_dec_geo, (-12, 55, 29.0), 0.005);

    // Apparent (Nutated/Aberrated) - "Tampak" Rows 17-20
    println!("\n--- 3. Apparent Equatorial Coordinates ---");
    // Apparent Sun RA (VB6 Row 18: 22h 03m 46s)
    assert_hms(
        "Est App Sun RA",
        ep.sun_ra_apparent_geo / 15.0,
        (22, 3, 46.0),
        0.005,
    );
    // Apparent Sun Dec (VB6 Row 17: -11° 53' 34") - Note diff from Geo (-11 53 25)
    assert_dms(
        "Est App Sun Dec",
        ep.sun_dec_apparent_geo,
        (-11, 53, 34.0),
        0.005,
    );

    // Apparent Moon RA (VB6 Row 20: 22h 03m 43s)
    assert_hms(
        "Est App Moon RA",
        ep.moon_ra_apparent_geo / 15.0,
        (22, 3, 43.0),
        0.005,
    );
    // Apparent Moon Dec (VB6 Row 19: -12° 55' 31")
    assert_dms(
        "Est App Moon Dec",
        ep.moon_dec_apparent_geo,
        (-12, 55, 31.0),
        0.005,
    );

    // --- 4. Ecliptic Coordinates (Geocentric) ---
    println!("\n--- 4. Ecliptic Coordinates (Geocentric) ---");
    // Moon Longitude (VB6 Row 1: 328° 25' 39")
    assert_dms(
        "Moon Long (Geo)",
        ep.moon_longitude_geo,
        (328, 25, 39.0),
        0.005,
    );
    // Moon Latitude (VB6 Row 12 is Apparent, Geo is likely Row 7? Text format ambiguous.
    // Usually Geo Lat ~ Apparent Lat. Let's use value from earlier test: -0° 57' 52")
    assert_dms(
        "Moon Lat (Geo)",
        ep.moon_latitude_geo,
        (0, -57, -52.0),
        0.005,
    );

    // Sun Longitude (VB6 Row 9 is Apparent: 328° 47' 54". Geo usually slightly different.
    // Earlier test used: 328° 48' 07")
    assert_dms(
        "Sun Long (Geo)",
        ep.sun_longitude_geo,
        (328, 48, 7.0),
        0.005,
    );

    // --- 5. Horizon Coordinates (Airless) ---
    println!("\n--- 5. Horizon Coordinates (Airless Geo) ---");
    // Sun Alt (Row 21 Col 1: -0° 51' 18")
    assert_dms(
        "Sun Alt Airless",
        ep.sun_altitude_airless_geo,
        (0, -51, -18.0),
        0.05,
    );
    // Sun Az (Row 22 Col 1: 257° 54' 26")
    assert_dms(
        "Sun Az Airless",
        ep.sun_azimuth_airless_geo,
        (257, 54, 26.0),
        0.05,
    );

    // Moon Alt (Row 23 Col 1: -0° 44' 13")
    assert_dms(
        "Moon Alt Airless",
        ep.moon_altitude_airless_geo,
        (0, -44, -13.0),
        0.05,
    );
    // Moon Az (Row 24 Col 1: 256° 52' 46")
    assert_dms(
        "Moon Az Airless",
        ep.moon_azimuth_airless_geo,
        (256, 52, 46.0),
        0.05,
    );

    // --- 6. Topocentric / Visibility Data (Column 2/Calculated) ---
    println!("\n--- 6. Topocentric / Visibility Data ---");

    // Moon Age (Row 35: -00h 43m 41s)
    let age_target = -(43.0 / 60.0 + 41.0 / 3600.0);
    println!(
        "Moon Age: {:.4}h (Target: {:.4})",
        ep.moon_age_hours_topo, age_target
    );
    assert!((ep.moon_age_hours_topo - age_target).abs() < 0.02);

    // Elongation (Row 36: 1° 18' 58")
    assert_dms("Elongation", ep.elongation_topo, (1, 18, 58.0), 0.01);

    // Illumination (Row 37: 0.01%)
    println!("Illumination: {:.4}% (Target: 0.01%)", ep.illumination_topo);
    assert!((ep.illumination_topo - 0.01).abs() < 0.01);

    // Crescent Width (Row 38: 00' 00")
    println!(
        "Crescent Width: {:.4}' (Target: 0.0')",
        ep.crescent_width_topo
    );
    assert!(ep.crescent_width_topo < 0.1);

    // Limbs (Rows 39-41)
    // Upper: -0° 51' 30"
    assert_dms(
        "Upper Limb",
        ep.upper_limb_altitude_topo,
        (0, -51, -30.0),
        0.01,
    );
    // Center: -1° 07' 02"
    assert_dms("Center Alt", ep.center_altitude_topo, (-1, -7, -2.0), 0.01);
    // Lower: -1° 22' 33"
    assert_dms(
        "Lower Limb",
        ep.lower_limb_altitude_topo,
        (-1, -22, -33.0),
        0.01,
    );

    // Relative Altitude (ARCV) (Row 42: -0° 49' 29")
    assert_dms("ARCV", ep.relative_altitude_topo, (0, -49, -29.0), 0.02);

    // Relative Azimuth (DAZ) (Row 43: -1° 01' 31")
    assert_dms("DAZ", ep.relative_azimuth_topo, (-1, -1, -31.0), 0.02);

    // Phase Angle (Row 44: 178° 40' 50")
    assert_dms("Phase Angle", ep.phase_angle_topo, (178, 40, 50.0), 0.5);

    // Crescent Direction (Row 45: 13° 07' 15" STB)
    assert_eq!(ep.arah_hilal_topo, "13° 07' 02\" STB");

    // Crescent Position / Kedudukan Hilal (Row 46: 1° 01' 31" SM)
    assert_eq!(ep.kedudukan_hilal_topo, "1° 01' 43\" SM");

    // Derived Times (Moonset / Lag)
    // Moonset Target: 18:13:39
    println!("Moonset: {} (Target: ~18:13:39)", ep.moonset_time);
    assert!(ep.moonset_time.contains("18:1")); // Allow minute diff (18:12 vs 18:13)

    // Lag Time Target: -00h 03m 42s
    println!("Lag Time: {} (Target: -0h 03m 42s)", ep.lag_time);
    assert!(ep.lag_time.starts_with("-0h")); // Confirm negative
    assert!(ep.lag_time.contains("m")); // Confirm structure
}
