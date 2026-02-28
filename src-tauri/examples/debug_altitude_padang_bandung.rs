//! Debug script untuk menganalisis perhitungan altitude (irtifa') di Padang dan Bandung

use tauri_app_lib::astronomy::astro_provider::EngineType;
use tauri_app_lib::astronomy::{calculate_sunset, topocentric};
use tauri_app_lib::{GeoLocation, GregorianDate};

fn main() {
    println!("╔════════════════════════════════════════════════════════════════════════════════╗");
    println!("║           DEBUG ALTITUDE (IRTIFA') - PADANG & BANDUNG                         ║");
    println!("║           Tanggal: 19 Maret 2026                                              ║");
    println!(
        "╚════════════════════════════════════════════════════════════════════════════════╝\n"
    );

    let cities = vec![
        (
            "Padang",
            -0.95,
            100.35,
            7.0,
            1.0 + 48.0 / 60.0 + 18.0 / 3600.0,
        ), // Ref: 1°48'18"
        (
            "Bandung",
            -6.91,
            107.60,
            7.0,
            0.0 + 57.0 / 60.0 + 16.0 / 3600.0,
        ), // Ref: 0°57'16"
        (
            "Jakarta",
            -6.18,
            106.83,
            7.0,
            2.0 + 8.0 / 60.0 + 0.0 / 3600.0,
        ), // Ref: ~2°08' (for comparison)
    ];

    let date = GregorianDate {
        year: 2026,
        month: 3,
        day: 19.0,
    };

    for (name, lat, lon, tz, ref_alt) in cities {
        let location = GeoLocation {
            name: Some(name.to_string()),
            latitude: lat,
            longitude: lon,
            elevation: 10.0,
            timezone: tz,
        };

        println!("═══════════════════════════════════════════════════════════════════════════════");
        println!("  Kota: {} ({:.4}°, {:.4}°)", name, lat, lon);
        println!("═══════════════════════════════════════════════════════════════════════════════");

        // Calculate sunset
        let sunset_hour = calculate_sunset(&location, &date);
        let sunset_hour_ut = sunset_hour - tz;
        let jd = tauri_app_lib::calendar::gregorian_to_jd(&date);
        let sunset_jd = jd + (sunset_hour_ut / 24.0);

        println!(
            "  Sunset LT: {:02}:{:02}:{:02}",
            sunset_hour as i32,
            ((sunset_hour - sunset_hour.floor()) * 60.0) as i32,
            (((sunset_hour - sunset_hour.floor()) * 60.0
                - ((sunset_hour - sunset_hour.floor()) * 60.0).floor())
                * 60.0) as i32
        );
        println!("  Sunset JD: {:.6}", sunset_jd);
        println!();

        // Get altitude from calculate_hilal_visibility_command
        match tauri_app_lib::commands::hilal::calculate_hilal_visibility_command(
            location.clone(),
            2026,
            3,
            19,
            EngineType::Meeus,
        ) {
            Ok(result) => {
                let alt_geo = result.ephemeris.moon_altitude_airless_geo;
                let alt_topo = result.ephemeris.moon_altitude_airless_topo;
                let alt_topo_app = result.ephemeris.moon_altitude_apparent_airless_topo;
                let alt_airy = result.ephemeris.moon_altitude_airy_topo;
                let center_alt = result.ephemeris.center_altitude_topo;

                println!("  Altitude Variants:");
                println!(
                    "    - Geo Airless:       {:.4}° (diff: {:+.4}°)",
                    alt_geo,
                    alt_geo - ref_alt
                );
                println!(
                    "    - Topo Airless:      {:.4}° (diff: {:+.4}°)",
                    alt_topo,
                    alt_topo - ref_alt
                );
                println!(
                    "    - Topo Apparent:     {:.4}° (diff: {:+.4}°)",
                    alt_topo_app,
                    alt_topo_app - ref_alt
                );
                println!(
                    "    - Topo Airy:         {:.4}° (diff: {:+.4}°)",
                    alt_airy,
                    alt_airy - ref_alt
                );
                println!(
                    "    - Center Altitude:   {:.4}° (diff: {:+.4}°)",
                    center_alt,
                    center_alt - ref_alt
                );
                println!();

                // Find best match
                let variants = [
                    ("Geo Airless", alt_geo),
                    ("Topo Airless", alt_topo),
                    ("Topo Apparent", alt_topo_app),
                    ("Topo Airy", alt_airy),
                    ("Center Alt", center_alt),
                ];

                let best = variants
                    .iter()
                    .min_by(|a, b| {
                        (a.1 - ref_alt)
                            .abs()
                            .partial_cmp(&(b.1 - ref_alt).abs())
                            .unwrap()
                    })
                    .unwrap();

                println!(
                    "  ✓ Best match: {} = {:.4}° (diff: {:+.4}°)",
                    best.0,
                    best.1,
                    best.1 - ref_alt
                );
                println!();

                // Reference comparison
                println!("  Referensi ADATA HISAB:   {:.4}°", ref_alt);
                println!();

                // Debug moon position
                let moon_pos = tauri_app_lib::astronomy::moon_position(sunset_jd);
                println!("  Moon Position (Geo):");
                println!("    Longitude: {:.4}°", moon_pos.longitude);
                println!("    Latitude:  {:.4}°", moon_pos.latitude);
                println!("    Distance:  {:.2} km", moon_pos.distance);
                println!();

                // Horizontal parallax
                let hp = (6378.14 / moon_pos.distance).asin().to_degrees();
                println!("  Horizontal Parallax: {:.4}°", hp);
                println!();
            }
            Err(e) => {
                println!("  Error: {}", e);
            }
        }
    }
}
