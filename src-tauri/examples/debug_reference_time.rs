// Check altitude at the reference's stated moonset time

use tauri_app_lib::astronomy::ephemeris_utils::{
    get_moon_position_data, refraction_apparent_altitude, ymd_to_jd,
};
use tauri_app_lib::astronomy::sun_vb6::delta_t;
use tauri_app_lib::{GeoLocation, GregorianDate};

fn main() {
    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║   DEBUG: Altitude at Reference Moonset Time                  ║");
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

    println!("hset = {} degrees", hset);
    println!();

    // Altitude calculator
    let moon_altitude = |mx: f64| -> f64 {
        let moon = get_moon_position_data(&serang, y, m, d_l + mx, tz);
        let theta = moon.gmst;
        let ha_deg = theta + b - moon.ra;
        let ha_rad = ha_deg.to_radians();
        let dec_rad = moon.dec.to_radians();
        let sin_alt = la.sin() * dec_rad.sin() + la.cos() * dec_rad.cos() * ha_rad.cos();
        sin_alt.asin().to_degrees()
    };

    // Reference moonset: 23:47:56 local
    // This is 23 + 47/60 + 56/3600 = 23.798888... hours local
    // In UT: 23.798888... - 7 = 16.798888... hours UT
    // Mx = 16.798888... / 24 = 0.6999537...

    let ref_moonset_local = 23.0 + 47.0 / 60.0 + 56.0 / 3600.0;
    let ref_moonset_ut = ref_moonset_local - tz;
    let ref_mx = ref_moonset_ut / 24.0;

    println!("Reference moonset: 23:47:56 local");
    println!("  Local time: {} hours", ref_moonset_local);
    println!("  UT time: {} hours", ref_moonset_ut);
    println!("  Mx: {}", ref_mx);

    let alt_at_ref = moon_altitude(ref_mx);
    println!("  Altitude at this time: {} degrees", alt_at_ref);
    println!("  (Should be close to hset = {} for moonset)", hset);
    println!();

    // Also check what time WOULD give altitude = hset in the evening
    println!("Searching for when altitude = hset in the evening...");
    for mx in [
        0.6, 0.62, 0.64, 0.66, 0.68, 0.70, 0.72, 0.74, 0.76, 0.78, 0.80,
    ]
    .iter()
    {
        let alt = moon_altitude(*mx);
        let local_h = mx * 24.0 + tz;
        println!(
            "  Mx = {:.4} (local = {:.2}h): alt = {:.4} deg",
            mx, local_h, alt
        );
    }

    println!();
    println!(
        "Conclusion: The reference moonset time of 23:47:56 gives altitude = {}°",
        alt_at_ref
    );
    println!(
        "This is far below hset ({}°), meaning the moon would be way below horizon.",
        hset
    );
    println!("Something doesn't match between the reference times and the ephemeris calculations.");
}
