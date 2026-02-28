// Debug moonset calculation v3 - Trace calculate_moonset behavior
// Date: March 19, 2026

use tauri_app_lib::astronomy::ephemeris_utils::{
    calculate_moonset, get_moon_position_data, modulus_vb6, refraction_apparent_altitude, ymd_to_jd,
};
use tauri_app_lib::astronomy::sun_vb6::delta_t;
use tauri_app_lib::{GeoLocation, GregorianDate};

fn trace_calculate_moonset(location: &GeoLocation, date: &GregorianDate) -> f64 {
    let l = location.latitude;
    let b = location.longitude;
    let tz = location.timezone;
    let y = date.year;
    let m = date.month as u8;
    let d = date.day;

    let la = l.to_radians();

    let dt = delta_t(y, m, d) / 86400.0;
    let jde = ymd_to_jd(y, m, d);
    let d_l = d + tz / 24.0;

    println!(
        "  Input: y={}, m={}, d={}, tz={}, lat={}, lon={}",
        y, m, d, tz, l, b
    );
    println!("  dL = d + tz/24 = {}", d_l);
    println!("  JDE = {}", jde);
    println!("  Delta T (days) = {}", dt);

    // Get moon positions for M-1, M, M+1
    let moon0 = get_moon_position_data(location, y, m, d_l, tz);
    let moon1 = get_moon_position_data(location, y, m, d_l - 1.0, tz);
    let moon2 = get_moon_position_data(location, y, m, d_l + 1.0, tz);

    println!("\n  Moon positions:");
    println!(
        "    M-1 (dL-1): RA={:.4}°, Dec={:.4}°, GMST={:.4}°",
        moon1.ra, moon1.dec, moon1.gmst
    );
    println!(
        "    M   (dL):   RA={:.4}°, Dec={:.4}°, GMST={:.4}°, Parallax={:.4}°",
        moon0.ra, moon0.dec, moon0.gmst, moon0.parallax
    );
    println!(
        "    M+1 (dL+1): RA={:.4}°, Dec={:.4}°, GMST={:.4}°",
        moon2.ra, moon2.dec, moon2.gmst
    );

    // Calculate hset (altitude at which moon sets)
    let refraction = refraction_apparent_altitude(0.0, 1010.0, 10.0) / 60.0;
    let hset = 0.7275 * moon0.parallax - refraction;
    println!(
        "\n  hset = 0.7275 * {} - {} = {}°",
        moon0.parallax, refraction, hset
    );

    // Calculate h0
    let dec0_rad = moon0.dec.to_radians();
    let cos_h0 =
        (hset.to_radians().sin() - la.sin() * dec0_rad.sin()) / (la.cos() * dec0_rad.cos());
    let cos_h0 = cos_h0.clamp(-1.0, 1.0);
    let h0 = cos_h0.acos();
    println!("  cos(h0) = {}", cos_h0);
    println!("  h0 = {} rad = {}°", h0, h0.to_degrees());

    // Interpolation coefficients
    let mut a1 = modulus_vb6(moon0.dec - moon1.dec, 360.0);
    if a1 > 100.0 {
        a1 -= 360.0;
    }
    let mut b1 = modulus_vb6(moon2.dec - moon0.dec, 360.0);
    if b1 > 100.0 {
        b1 -= 360.0;
    }
    let mut c1 = modulus_vb6(b1 - a1, 360.0);
    if c1 > 100.0 {
        c1 -= 360.0;
    }

    let mut a2 = modulus_vb6(moon0.ra - moon1.ra, 360.0);
    if a2 > 100.0 {
        a2 -= 360.0;
    }
    let mut b2 = modulus_vb6(moon2.ra - moon0.ra, 360.0);
    if b2 > 100.0 {
        b2 -= 360.0;
    }
    let mut c2 = modulus_vb6(b2 - a2, 360.0);
    if c2 > 100.0 {
        c2 -= 360.0;
    }

    println!("\n  Interpolation coefficients (declination):");
    println!("    a1 = {}, b1 = {}, c1 = {}", a1, b1, c1);
    println!("  Interpolation coefficients (RA):");
    println!("    a2 = {}, b2 = {}, c2 = {}", a2, b2, c2);

    // Calculate M0 and Mx
    let m0 = modulus_vb6((moon0.ra - b - moon0.gmst) / 360.0, 1.0);
    let mut mx = m0 + h0.to_degrees() / 360.0;

    println!("\n  M0 = {} (initial meridian transit estimate)", m0);
    println!(
        "  Mx = M0 + h0/360 = {} + {} = {} days from 0h UT",
        m0,
        h0.to_degrees() / 360.0,
        mx
    );
    println!("  This corresponds to {}h UT", mx * 24.0);
    println!("  In local time: {}h", mx * 24.0 + tz);

    // Iterative correction
    let mut dm: f64 = 1.0;
    let mut iteration = 0;
    while dm > 0.0000001 {
        iteration += 1;
        let theta = moon0.gmst + 360.985647 * mx;
        let n = mx + dt / 86400.0;
        let dx = (moon0.dec + 0.5 * n * (a1 + b1 + n * c1)).to_radians();
        let h = (theta + b - (moon0.ra + 0.5 * n * (a2 + b2 + n * c2))).to_radians();
        let sin_alt = la.sin() * dx.sin() + la.cos() * dx.cos() * h.cos();
        let hh = sin_alt.asin().to_degrees();
        let denominator = 360.0 * la.cos() * dx.cos() * h.sin();

        if denominator.abs() < 1e-10 {
            println!("    Iter {}: denominator too small, breaking", iteration);
            break;
        }
        dm = (hh - hset) / denominator;
        mx += dm;

        if iteration <= 5 || dm.abs() > 0.001 {
            println!(
                "    Iter {}: dm={}, mx={}, hh={}, hset={}",
                iteration, dm, mx, hh, hset
            );
        }
    }

    println!("\n  Final dm = {}", dm);
    println!("  Final Mx = {} days from 0h UT", mx);

    if dm < 0.0 {
        println!("\n  *** dm < 0, recalculating with M+1 day ***");

        let moon1_next = get_moon_position_data(location, y, m, d_l, tz);
        let moon0_next = get_moon_position_data(location, y, m, d_l + 1.0, tz);
        let moon2_next = get_moon_position_data(location, y, m, d_l + 2.0, tz);

        println!("\n  Moon positions (M+1 day):");
        println!(
            "    M   (dL):   RA={:.4}°, Dec={:.4}°",
            moon1_next.ra, moon1_next.dec
        );
        println!(
            "    M+1 (dL+1): RA={:.4}°, Dec={:.4}°, Parallax={:.4}°",
            moon0_next.ra, moon0_next.dec, moon0_next.parallax
        );
        println!(
            "    M+2 (dL+2): RA={:.4}°, Dec={:.4}°",
            moon2_next.ra, moon2_next.dec
        );

        let mut a1_next = modulus_vb6(moon0_next.dec - moon1_next.dec, 360.0);
        if a1_next > 100.0 {
            a1_next -= 360.0;
        }
        let mut b1_next = modulus_vb6(moon2_next.dec - moon0_next.dec, 360.0);
        if b1_next > 100.0 {
            b1_next -= 360.0;
        }
        let mut c1_next = modulus_vb6(b1_next - a1_next, 360.0);
        if c1_next > 100.0 {
            c1_next -= 360.0;
        }

        let mut a2_next = modulus_vb6(moon0_next.ra - moon1_next.ra, 360.0);
        if a2_next > 100.0 {
            a2_next -= 360.0;
        }
        let mut b2_next = modulus_vb6(moon2_next.ra - moon0_next.ra, 360.0);
        if b2_next > 100.0 {
            b2_next -= 360.0;
        }
        let mut c2_next = modulus_vb6(b2_next - a2_next, 360.0);
        if c2_next > 100.0 {
            c2_next -= 360.0;
        }

        let m0_next = modulus_vb6((moon0_next.ra - b - moon0_next.gmst) / 360.0, 1.0);

        let dec0_next_rad = moon0_next.dec.to_radians();
        let cos_h0_next = (hset.to_radians().sin() - la.sin() * dec0_next_rad.sin())
            / (la.cos() * dec0_next_rad.cos());
        let cos_h0_next = cos_h0_next.clamp(-1.0, 1.0);
        let h0_next = cos_h0_next.acos();

        mx = m0_next + h0_next.to_degrees() / 360.0;
        println!("\n  New M0_next = {}", m0_next);
        println!("  New Mx (relative to M+1 0h) = {}", mx);
        println!("  This corresponds to {}h UT on M+1", mx * 24.0);

        dm = 1.0;
        iteration = 0;
        while dm > 0.0000001 {
            iteration += 1;
            let theta = moon0_next.gmst + 360.985647 * mx;
            let n = mx + dt / 86400.0;
            let dx = (moon0_next.dec + 0.5 * n * (a1_next + b1_next + n * c1_next)).to_radians();
            let h = (theta + b - (moon0_next.ra + 0.5 * n * (a2_next + b2_next + n * c2_next)))
                .to_radians();
            let sin_alt = la.sin() * dx.sin() + la.cos() * dx.cos() * h.cos();
            let hh = sin_alt.asin().to_degrees();
            let denominator = 360.0 * la.cos() * dx.cos() * h.sin();

            if denominator.abs() < 1e-10 {
                break;
            }
            dm = (hh - hset) / denominator;
            mx += dm;

            if iteration <= 5 || dm.abs() > 0.001 {
                println!(
                    "    Iter {}: dm={}, mx={}, hh={}, hset={}",
                    iteration, dm, mx, hh, hset
                );
            }
        }

        println!("\n  After recalculation:");
        println!("  Final dm = {}", dm);
        println!("  Final Mx (relative to M+1 0h) = {}", mx);
        mx += 1.0;
        println!("  Final Mx + 1 = {} days from original M 0h", mx);
        println!("  This corresponds to {}h UT on M+1", (mx - 1.0) * 24.0);
    }

    // Convert to hours
    let jd_result = jde + mx + tz / 24.0 - dt;
    let jd_start_of_day = ymd_to_jd(y, m, d.floor());
    let moonset_hours = (jd_result - jd_start_of_day) * 24.0;

    println!("\n  Conversion to local hours:");
    println!("  JDE = {}", jde);
    println!(
        "  JD_result = JDE + Mx + tz/24 - dt = {} + {} + {} - {} = {}",
        jde,
        mx,
        tz / 24.0,
        dt,
        jd_result
    );
    println!("  JD_start_of_day = {}", jd_start_of_day);
    println!(
        "  Moonset hours = ({} - {}) * 24 = {} hours",
        jd_result, jd_start_of_day, moonset_hours
    );

    moonset_hours
}

fn main() {
    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║   DEBUG: calculate_moonset Trace - March 19, 2026            ║");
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

    println!("=== SERANG ===\n");
    let serang_moonset = trace_calculate_moonset(&serang, &date);
    let serang_moonset_h = serang_moonset as i32;
    let serang_moonset_m = ((serang_moonset - serang_moonset_h as f64) * 60.0) as i32;
    let serang_moonset_s =
        ((serang_moonset - serang_moonset_h as f64 - serang_moonset_m as f64 / 60.0) * 3600.0)
            as i32;
    println!(
        "\n  *** RESULT: Moonset at {}h = {:02}:{:02}:{:02} local time ***",
        serang_moonset, serang_moonset_h, serang_moonset_m, serang_moonset_s
    );
    println!("  Expected: 23:47:56");

    println!("\n\n=== JAKARTA ===\n");
    let jakarta_moonset = trace_calculate_moonset(&jakarta, &date);
    let jakarta_moonset_h = jakarta_moonset as i32;
    let jakarta_moonset_m = ((jakarta_moonset - jakarta_moonset_h as f64) * 60.0) as i32;
    let jakarta_moonset_s =
        ((jakarta_moonset - jakarta_moonset_h as f64 - jakarta_moonset_m as f64 / 60.0) * 3600.0)
            as i32;
    println!(
        "\n  *** RESULT: Moonset at {}h = {:02}:{:02}:{:02} local time ***",
        jakarta_moonset, jakarta_moonset_h, jakarta_moonset_m, jakarta_moonset_s
    );
    if jakarta_moonset > 24.0 {
        println!(
            "  (which is {:02}:{:02}:{:02} next day)",
            jakarta_moonset_h - 24,
            jakarta_moonset_m,
            jakarta_moonset_s
        );
    }
    println!("  Expected: 05:45:28 (next day, so ~29.76 hours)");
}
