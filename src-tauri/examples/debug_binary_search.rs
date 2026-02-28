// Debug binary search for moonset calculation

use tauri_app_lib::astronomy::ephemeris_utils::{
    get_moon_position_data, refraction_apparent_altitude, ymd_to_jd,
};
use tauri_app_lib::astronomy::sun_vb6::delta_t;
use tauri_app_lib::{GeoLocation, GregorianDate};

fn main() {
    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║   DEBUG: Binary Search Altitude Analysis                     ║");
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

    let dt = delta_t(y, m, d) / 86400.0;
    let d_l = d + tz / 24.0;

    // Get moon0 for hset calculation
    let moon0 = get_moon_position_data(&serang, y, m, d_l, tz);
    let refraction = refraction_apparent_altitude(0.0, 1010.0, 10.0) / 60.0;
    let hset = 0.7275 * moon0.parallax - refraction;

    println!("hset = {}° (altitude at which moon sets)", hset);
    println!("moon0.parallax = {}°", moon0.parallax);
    println!("refraction = {}°", refraction);
    println!();

    // Calculate moon altitude at different times
    println!("Moon altitude at different times (relative to 0h UT on March 19):");
    println!(
        "{:>8} {:>12} {:>12} {:>12} {:>12}",
        "Mx(days)", "Local(h)", "UTC(h)", "Alt(deg)", "vs hset"
    );
    println!("{:-<70}", "");

    for i in 0..49 {
        let mx = i as f64 * 0.05; // Every 1.2 hours

        // Get moon position at this time
        let moon = get_moon_position_data(&serang, y, m, d_l + mx, tz);

        // Calculate local sidereal time
        let theta = moon0.gmst + 360.985647 * mx;

        // Hour angle
        let ha_deg = theta + b - moon.ra;
        let ha_rad = ha_deg.to_radians();
        let dec_rad = moon.dec.to_radians();

        // Altitude
        let sin_alt = la.sin() * dec_rad.sin() + la.cos() * dec_rad.cos() * ha_rad.cos();
        let alt = sin_alt.asin().to_degrees();

        let local_h = mx * 24.0 + tz;
        let utc_h = mx * 24.0;

        let marker = if alt > hset && alt < hset + 0.5 {
            " <-- near setting"
        } else if alt < hset && alt > hset - 0.5 {
            " <-- just set"
        } else if alt > 0.0 && alt < 1.0 {
            " *** near horizon"
        } else {
            ""
        };

        println!(
            "{:>8.2} {:>12.2} {:>12.2} {:>12.4} {:>12.4}{}",
            mx,
            local_h,
            utc_h,
            alt,
            alt - hset,
            marker
        );
    }

    // Also check specific expected times
    println!("\n\nExpected moonset times:");
    println!("  Serang moonset: 23:47:56 local = 16:47:56 UT");
    let serang_mx = 16.0 + 47.0 / 60.0 + 56.0 / 3600.0;
    serang_mx / 24.0;
    println!("  => Mx = {} days from 0h UT March 19", serang_mx / 24.0);

    let moon_serang = get_moon_position_data(&serang, y, m, d_l + serang_mx / 24.0, tz);
    let theta_serang = moon0.gmst + 360.985647 * (serang_mx / 24.0);
    let ha_serang = theta_serang + b - moon_serang.ra;
    let alt_serang = (la.sin() * moon_serang.dec.to_radians().sin()
        + la.cos() * moon_serang.dec.to_radians().cos() * ha_serang.to_radians().cos())
    .asin()
    .to_degrees();
    println!("  Altitude at expected moonset: {}°", alt_serang);
    println!("  Should be close to hset = {}°", hset);
}
