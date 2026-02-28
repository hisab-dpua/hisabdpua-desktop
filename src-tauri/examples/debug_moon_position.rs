// Debug moon position calculation at specific times

use tauri_app_lib::astronomy::ephemeris_utils::{
    get_moon_position_data, refraction_apparent_altitude, ymd_to_jd,
};
use tauri_app_lib::astronomy::sun_vb6::delta_t;
use tauri_app_lib::{GeoLocation, GregorianDate};

fn main() {
    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║   DEBUG: Moon Position at Specific Times                      ║");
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

    println!("Date: {}-{}-{} (d = {})", y, m, d, d);
    println!("dL = d + tz/24 = {}", d_l);
    println!("Location: lat={}, lon={}", l, b);
    println!();

    // Test at 12h UT on March 19 (Mx = 0.5)
    let mx_test = 0.5;
    println!("=== Test at Mx = {} (12h UT on March 19) ===", mx_test);

    let moon = get_moon_position_data(&serang, y, m, d_l + mx_test, tz);
    println!("Moon position:");
    println!("  RA = {}°", moon.ra);
    println!("  Dec = {}°", moon.dec);
    println!("  GMST = {}°", moon.gmst);
    println!("  Parallax = {}°", moon.parallax);

    // Calculate GMST using the same formula
    let jd = ymd_to_jd(y, m, d);
    let jd_at_mx = jd + mx_test;
    let t = (jd_at_mx - 2451545.0) / 36525.0;
    let gmst_calc = 280.46061837 + 360.98564736629 * (jd_at_mx - 2451545.0) + 0.000387933 * t * t
        - t * t * t / 38710000.0;
    let gmst_calc = gmst_calc.rem_euclid(360.0);

    println!("\nGMST calculation:");
    println!("  JD at 0h UT = {}", jd);
    println!("  JD at Mx={} = {}", mx_test, jd_at_mx);
    println!("  GMST from moon data = {}°", moon.gmst);
    println!("  GMST calculated = {}°", gmst_calc);

    // Calculate altitude
    let theta = moon.gmst + 360.985647 * mx_test;
    let ha_deg = theta + b - moon.ra;
    let ha_rad = ha_deg.to_radians();
    let dec_rad = moon.dec.to_radians();
    let sin_alt = la.sin() * dec_rad.sin() + la.cos() * dec_rad.cos() * ha_rad.cos();
    let alt = sin_alt.asin().to_degrees();

    println!("\nAltitude calculation:");
    println!(
        "  theta = GMST + 360.985647 * Mx = {} + {} = {}°",
        moon.gmst,
        360.985647 * mx_test,
        theta
    );
    println!(
        "  HA = theta + lon - RA = {} + {} - {} = {}°",
        theta, b, moon.ra, ha_deg
    );
    println!("  sin(alt) = sin(lat)*sin(dec) + cos(lat)*cos(dec)*cos(HA)");
    println!(
        "           = {}*{} + {}*{}*{} = {}",
        la.sin(),
        dec_rad.sin(),
        la.cos(),
        dec_rad.cos(),
        ha_rad.cos(),
        sin_alt
    );
    println!("  alt = {}°", alt);

    // Check against the altitude table from previous debug
    println!("\nFrom previous debug, altitude at Mx=0.50 should be ~-10.2°");
    println!("Our calculation: {}°", alt);
    println!("Difference: {}°", alt - (-10.1944));
}
