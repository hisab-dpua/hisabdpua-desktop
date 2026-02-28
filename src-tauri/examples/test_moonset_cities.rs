// Test moonset calculation for multiple cities and compare with ADATA HISAB reference

use tauri_app_lib::astronomy::ephemeris_utils::calculate_moonset;
use tauri_app_lib::{GeoLocation, GregorianDate};

fn main() {
    println!("╔════════════════════════════════════════════════════════════════════════╗");
    println!("║    VALIDASI MOONSET - BEBERAPA KOTA (19 Maret 2026)                    ║");
    println!("╚════════════════════════════════════════════════════════════════════════╝\n");

    let date = GregorianDate {
        year: 2026,
        month: 3,
        day: 19.0,
    };

    // Data kota dari ADATA HISAB
    let cities = vec![
        ("Serang", -6.1725, 106.1591, 7.0, "18:19:03", "18:08:03"),
        ("Jakarta", -6.1699, 106.8309, 7.0, "18:15:15", "18:04:28"),
        ("Bandung", -6.9147, 107.6098, 7.0, "18:11:35", "18:03:51"),
        ("Semarang", -6.9667, 110.4167, 7.0, "18:00:28", "17:51:05"),
        ("Surabaya", -7.2504, 112.7688, 7.0, "17:48:27", "17:38:40"),
        ("Makassar", -5.1477, 119.4327, 8.0, "18:16:28", "18:07:18"),
    ];

    println!(
        "{:<12} {:>12} {:>12} {:>12} {:>12}",
        "KOTA", "SUNSET", "MOONSET", "EXP MOONSET", "LAG"
    );
    println!("{}", "-".repeat(70));

    for (name, lat, lon, tz, exp_moonset, exp_sunset) in cities {
        let location = GeoLocation {
            name: Some(name.to_string()),
            latitude: lat,
            longitude: lon,
            elevation: 10.0,
            timezone: tz,
        };

        let moonset = calculate_moonset(&location, &date);

        // Parse expected times (HH:MM:SS)
        let exp_moonset_h: f64 = exp_moonset.split(':').next().unwrap().parse().unwrap();
        let exp_moonset_m: f64 = exp_moonset.split(':').nth(1).unwrap().parse().unwrap();
        let exp_moonset_s: f64 = exp_moonset.split(':').nth(2).unwrap().parse().unwrap();
        let exp_moonset_decimal = exp_moonset_h + exp_moonset_m / 60.0 + exp_moonset_s / 3600.0;

        let exp_sunset_h: f64 = exp_sunset.split(':').next().unwrap().parse().unwrap();
        let exp_sunset_m: f64 = exp_sunset.split(':').nth(1).unwrap().parse().unwrap();
        let exp_sunset_s: f64 = exp_sunset.split(':').nth(2).unwrap().parse().unwrap();
        let exp_sunset_decimal = exp_sunset_h + exp_sunset_m / 60.0 + exp_sunset_s / 3600.0;

        let exp_lag = exp_moonset_decimal - exp_sunset_decimal;
        let actual_lag = moonset - exp_sunset_decimal;

        let moonset_h = moonset as i32;
        let moonset_m = ((moonset - moonset_h as f64) * 60.0) as i32;
        let moonset_s = ((moonset - moonset_h as f64 - moonset_m as f64 / 60.0) * 3600.0) as i32;

        println!(
            "{:<12} {:>12} {:>12} {:>12} {:>12}",
            name,
            exp_sunset,
            format!("{:02}:{:02}:{:02}", moonset_h, moonset_m, moonset_s),
            exp_moonset,
            format!("{:.1}m", actual_lag * 60.0)
        );

        let diff_minutes = (moonset - exp_moonset_decimal) * 60.0;
        if diff_minutes.abs() > 5.0 {
            println!("  ⚠️  Selisih: {:.1} menit", diff_minutes);
        }
    }

    println!("\n{}", "-".repeat(70));
    println!("Catatan: Data referensi dari ADATA HISAB 1 SYAWAL 1447 H.txt");
}
