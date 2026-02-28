// Debug moon altitude at Mx=0

use tauri_app_lib::astronomy::ephemeris_utils::{
    get_moon_position_data, refraction_apparent_altitude, ymd_to_jd,
};
use tauri_app_lib::astronomy::sun_vb6::delta_t;
use tauri_app_lib::{GeoLocation, GregorianDate};

fn main() {
    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║   DEBUG: Altitude at Mx=0 (0h UT on March 19)                ║");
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

    println!("Date: {}-{}-{} (d = {})", y, m, d, d);
    println!("dL = d + tz/24 = {} + {}/24 = {}", d, tz, d_l);
    println!("Location: lat={}°, lon={}°", l, b);
    println!();

    // At Mx = 0, get_moon_position_data is called with d_l + 0 = d_l
    println!(
        "=== At Mx = 0 (calling get_moon_position_data with dL = {}) ===",
        d_l
    );

    let moon = get_moon_position_data(&serang, y, m, d_l, tz);

    println!("Moon position from get_moon_position_data:");
    println!("  RA = {}°", moon.ra);
    println!("  Dec = {}°", moon.dec);
    println!("  GMST = {}°", moon.gmst);
    println!("  Parallax = {}°", moon.parallax);

    // Calculate altitude
    let theta = moon.gmst;
    let ha_deg = theta + b - moon.ra;
    let ha_rad = ha_deg.to_radians();
    let dec_rad = moon.dec.to_radians();
    let sin_alt = la.sin() * dec_rad.sin() + la.cos() * dec_rad.cos() * ha_rad.cos();
    let alt = sin_alt.asin().to_degrees();

    println!("\nAltitude calculation:");
    println!("  theta (GMST) = {}°", theta);
    println!(
        "  HA = theta + lon - RA = {} + {} - {} = {}°",
        theta, b, moon.ra, ha_deg
    );
    println!("  sin(alt) = {} -> alt = {}°", sin_alt, alt);

    // Calculate hset
    let refraction = refraction_apparent_altitude(0.0, 1010.0, 10.0) / 60.0;
    let hset = 0.7275 * moon.parallax - refraction;
    println!("\n  hset = {}°", hset);
    println!("  alt - hset = {}°", alt - hset);

    // Compare with reference data
    println!("\n=== Reference Data from serang.txt ===");
    println!("At 18:06:39 local (sunset time):");
    println!("  Moon Alt (Airless) Geocentric: 2 deg 38' 27\"");
    println!("  Moon Alt (Airless) Topocentric: 1 deg 39' 31\"");

    // Our Mx=0 corresponds to 7:00 local time (0h UT + 7h timezone)
    // Sunset is at 18:06:39 local
    // So Mx for sunset = (18.11 - 7) / 24 = 0.463 days
    let mx_sunset = (18.0 + 6.0 / 60.0 + 39.0 / 3600.0 - tz) / 24.0;
    println!("\n=== At Sunset (Mx ≈ {}) ===", mx_sunset);

    let moon_sunset = get_moon_position_data(&serang, y, m, d_l + mx_sunset, tz);
    let theta_sunset = moon_sunset.gmst;
    let ha_sunset = theta_sunset + b - moon_sunset.ra;
    let alt_sunset = (la.sin() * moon_sunset.dec.to_radians().sin()
        + la.cos() * moon_sunset.dec.to_radians().cos() * ha_sunset.to_radians().cos())
    .asin()
    .to_degrees();

    println!("Moon position at sunset:");
    println!("  RA = {}°", moon_sunset.ra);
    println!("  Dec = {}°", moon_sunset.dec);
    println!("  GMST = {}°", moon_sunset.gmst);
    println!("  Altitude = {}°", alt_sunset);
    println!("\nExpected from reference: ~2.64° geocentric, ~1.66° topocentric");
}
