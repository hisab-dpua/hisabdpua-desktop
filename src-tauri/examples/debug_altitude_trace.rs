// Trace moon altitude around sunset and expected moonset times

use tauri_app_lib::astronomy::ephemeris_utils::{
    get_moon_position_data, refraction_apparent_altitude, ymd_to_jd,
};
use tauri_app_lib::astronomy::sun_vb6::delta_t;
use tauri_app_lib::{GeoLocation, GregorianDate};

fn main() {
    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║   DEBUG: Altitude Trace Around Sunset and Moonset              ║");
    println!("╚════════════════════════════════════════════════════════════════╝\n");

    let serang = GeoLocation {
        name: Some("Serang".to_string()),
        latitude: -6.1725,
        longitude: 106.1591,
        elevation: 10.0,
        timezone: 7.0,
    };

    let date = GregorianDate {
        year: 2026,
        month: 3,
        day: 19.0,
    };

    let y = date.year;
    let m = date.month as u8;
    let d = date.day;
    let tz = serang.timezone;
    let l = serang.latitude;
    let b = serang.longitude;
    let la = l.to_radians();

    let d_l = d + tz / 24.0;

    // Calculate hset
    let moon0 = get_moon_position_data(&serang, y, m, d_l, tz);
    let refraction = refraction_apparent_altitude(0.0, 1010.0, 10.0) / 60.0;
    let hset = 0.7275 * moon0.parallax - refraction;

    println!("hset = {} degrees (moon sets when altitude = hset)", hset);
    println!();

    // Key times:
    // Sunset: 18:06:39 local = 11:06:39 UT (Mx = 11.11/24 = 0.463)
    // Expected moonset: 23:47:56 local = 16:47:56 UT (Mx = 16.80/24 = 0.700)

    let sunset_mx = (18.0 + 6.0 / 60.0 + 39.0 / 3600.0 - tz) / 24.0;
    let expected_moonset_mx = (23.0 + 47.0 / 60.0 + 56.0 / 3600.0 - tz) / 24.0;

    println!(
        "Sunset: Mx = {} (local = {}h)",
        sunset_mx,
        sunset_mx * 24.0 + tz
    );
    println!(
        "Expected moonset: Mx = {} (local = {}h)",
        expected_moonset_mx,
        expected_moonset_mx * 24.0 + tz
    );
    println!();

    // Calculate altitude helper
    let moon_altitude = |mx: f64| -> f64 {
        let moon = get_moon_position_data(&serang, y, m, d_l + mx, tz);
        let theta = moon.gmst;
        let ha_deg = theta + b - moon.ra;
        let ha_rad = ha_deg.to_radians();
        let dec_rad = moon.dec.to_radians();
        let sin_alt = la.sin() * dec_rad.sin() + la.cos() * dec_rad.cos() * ha_rad.cos();
        sin_alt.asin().to_degrees()
    };

    println!("Altitude table:");
    println!(
        "{:>8} {:>12} {:>12} {:>12}",
        "Mx", "Local(h)", "Alt(deg)", "vs hset"
    );
    println!("{:-<50}", "");

    // Check around the expected times
    for mx in [
        0.3, 0.35, 0.4, 0.45, 0.5, 0.55, 0.6, 0.65, 0.7, 0.75, 0.8, 0.85, 0.9,
    ]
    .iter()
    {
        let alt = moon_altitude(*mx);
        let local_h = mx * 24.0 + tz;
        let marker = if (alt - hset).abs() < 1.0 {
            " <- near moonset?"
        } else {
            ""
        };
        println!(
            "{:>8.4} {:>12.2} {:>12.4} {:>12.4}{}",
            mx,
            local_h,
            alt,
            alt - hset,
            marker
        );
    }

    println!();
    println!("Looking for where alt crosses hset ({})", hset);

    // Binary search to find actual moonset
    let mut low = 0.0;
    let mut high = 1.0;

    for i in 0..30 {
        let mid = (low + high) / 2.0;
        let alt_low = moon_altitude(low);
        let alt_mid = moon_altitude(mid);
        let alt_high = moon_altitude(high);

        println!(
            "Iter {}: low={:.6} alt={:.4} | mid={:.6} alt={:.4} | high={:.6} alt={:.4}",
            i, low, alt_low, mid, alt_mid, high, alt_high
        );

        // Check if moonset happens between low and mid
        if alt_low > hset && alt_mid < hset {
            high = mid;
        } else if alt_mid > hset && alt_high < hset {
            low = mid;
        } else if alt_mid > hset {
            // Above horizon, search later
            low = mid;
        } else {
            // Below horizon, search earlier
            high = mid;
        }

        if (high - low) < 1e-8 {
            break;
        }
    }

    let final_mx = (low + high) / 2.0;
    let final_local = final_mx * 24.0 + tz;
    let final_h = final_local as i32;
    let final_m = ((final_local - final_h as f64) * 60.0) as i32;
    let final_s = ((final_local - final_h as f64 - final_m as f64 / 60.0) * 3600.0) as i32;

    println!();
    println!("Found moonset at Mx = {}", final_mx);
    println!(
        "Local time: {}h = {:02}:{:02}:{:02}",
        final_local, final_h, final_m, final_s
    );
    println!("Expected: 23:47:56");
}
