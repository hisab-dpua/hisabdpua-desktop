// Debug moonset calculation to trace intermediate values
// Date: March 19, 2026

use tauri_app_lib::astronomy::ephemeris_utils::{
    get_moon_position_data, modulus_vb6, refraction_apparent_altitude, ymd_to_jd,
};
use tauri_app_lib::astronomy::sun_vb6::delta_t;
use tauri_app_lib::{GeoLocation, GregorianDate};

fn debug_calculate_moonset(location: &GeoLocation, date: &GregorianDate) -> f64 {
    let l = location.latitude;
    let b = location.longitude;
    let tz = location.timezone;
    let y = date.year;
    let m = date.month as u8;
    let d = date.day;

    let la = l.to_radians();

    // Delta T in days
    let dt = delta_t(y, m, d) / 86400.0;
    println!("  dt (delta T in days) = {}", dt);

    // JDE for the date
    let jde = ymd_to_jd(y, m, d);
    println!("  JDE = {}", jde);

    // dL = d + Tz/24
    let d_l = d + tz / 24.0;
    println!("  dL = {} + {}/24 = {}", d, tz, d_l);

    // Get moon positions
    let moon0 = get_moon_position_data(location, y, m, d_l, tz);
    let moon1 = get_moon_position_data(location, y, m, d_l - 1.0, tz);
    let moon2 = get_moon_position_data(location, y, m, d_l + 1.0, tz);

    println!("  Moon0.aD0 (Dec) = {} deg", moon0.dec);
    println!("  Moon0.aR0 (RA) = {} deg", moon0.ra);
    println!("  Moon0.GMST = {} deg", moon0.gmst);
    println!("  Moon0.Parallax = {} deg", moon0.parallax);

    // hset calculation
    let refraction_at_horizon = refraction_apparent_altitude(0.0, 1010.0, 10.0) / 60.0;
    let hset = 0.7275 * moon0.parallax - refraction_at_horizon;
    println!("  refraction_at_horizon = {} deg", refraction_at_horizon);
    println!(
        "  hset = 0.7275 * {} - {} = {} deg",
        moon0.parallax, refraction_at_horizon, hset
    );

    // h0 calculation
    let dec0_rad = moon0.dec.to_radians();
    let cos_h0 =
        (hset.to_radians().sin() - la.sin() * dec0_rad.sin()) / (la.cos() * dec0_rad.cos());
    let cos_h0 = cos_h0.clamp(-1.0, 1.0);
    let h0 = cos_h0.acos();
    println!("  cos(h0) = {} (clamped)", cos_h0);
    println!("  h0 = {} rad = {} deg", h0, h0.to_degrees());

    // Interpolation coefficients for declination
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
    println!("  A1 = {}, b1 = {}, C1 = {}", a1, b1, c1);

    // Interpolation coefficients for right ascension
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
    println!("  A2 = {}, b2 = {}, C2 = {}", a2, b2, c2);

    // M0 calculation
    let m0 = modulus_vb6((moon0.ra - b - moon0.gmst) / 360.0, 1.0);
    println!(
        "  M0 = Modulus(({} - {} - {}) / 360, 1) = {}",
        moon0.ra, b, moon0.gmst, m0
    );

    // Initial Mx
    let mut mx = m0 + h0.to_degrees() / 360.0;
    println!(
        "  Initial Mx = {} + {} = {}",
        m0,
        h0.to_degrees() / 360.0,
        mx
    );

    // Iterative correction
    let mut dm: f64 = 1.0;
    let mut iter = 0;
    while dm > 0.0000001 {
        let theta = moon0.gmst + 360.985647 * mx;
        let n = mx + dt / 86400.0;
        let dx = (moon0.dec + 0.5 * n * (a1 + b1 + n * c1)).to_radians();
        let h = (theta + b - (moon0.ra + 0.5 * n * (a2 + b2 + n * c2))).to_radians();
        let sin_alt = la.sin() * dx.sin() + la.cos() * dx.cos() * h.cos();
        let hh = sin_alt.asin().to_degrees();

        let denominator = 360.0 * la.cos() * dx.cos() * h.sin();
        if denominator.abs() < 1e-10 {
            println!("  Breaking: denominator too small");
            break;
        }
        dm = (hh - hset) / denominator;
        mx += dm;
        iter += 1;
        if iter <= 5 {
            println!("  Iter {}: dm = {}, Mx = {}, hh = {} deg", iter, dm, mx, hh);
        }
    }

    // CRITICAL FIX for Young Crescent (Hilal) calculations:
    // If dm became negative, the calculated moonset is BEFORE 0h UT (previous day).
    // We need to recalculate using M+1 day data for proper interpolation.
    if dm < 0.0 {
        println!("  -> dm < 0 detected! Recalculating for M+1 day");

        // Use M+1 day as the new reference (moon0_next)
        // moon1_next = original M (d_l)
        // moon0_next = M+1 (d_l + 1)
        // moon2_next = M+2 (d_l + 2)
        let moon1_next = get_moon_position_data(location, y, m, d_l, tz);
        let moon0_next = get_moon_position_data(location, y, m, d_l + 1.0, tz);
        let moon2_next = get_moon_position_data(location, y, m, d_l + 2.0, tz);

        // Recalculate interpolation coefficients for next day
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

        println!(
            "  M+1 coeffs: A1={:.4}, b1={:.4}, C1={:.4}",
            a1_next, b1_next, c1_next
        );
        println!(
            "  M+1 coeffs: A2={:.4}, b2={:.4}, C2={:.4}",
            a2_next, b2_next, c2_next
        );

        // Recalculate M0 for next day's moon0
        let m0_next = modulus_vb6((moon0_next.ra - b - moon0_next.gmst) / 360.0, 1.0);

        // Recalculate h0 for next day's declination
        let dec0_next_rad = moon0_next.dec.to_radians();
        let cos_h0_next = (hset.to_radians().sin() - la.sin() * dec0_next_rad.sin())
            / (la.cos() * dec0_next_rad.cos());
        let cos_h0_next = cos_h0_next.clamp(-1.0, 1.0);
        let h0_next = cos_h0_next.acos();

        // New initial estimate for next day (relative to M+1 0h UT)
        mx = m0_next + h0_next.to_degrees() / 360.0;
        println!(
            "  M+1: M0={:.6}, h0={:.4} deg, Initial Mx={:.6}",
            m0_next,
            h0_next.to_degrees(),
            mx
        );

        // Re-run the iterative correction with next day's parameters
        dm = 1.0;
        iter = 0;
        while dm > 0.0000001 {
            let theta = moon0_next.gmst + 360.985647 * mx;
            let n = mx + dt / 86400.0;
            let dx = (moon0_next.dec + 0.5 * n * (a1_next + b1_next + n * c1_next)).to_radians();
            let h = (theta + b - (moon0_next.ra + 0.5 * n * (a2_next + b2_next + n * c2_next)))
                .to_radians();
            let sin_alt = la.sin() * dx.sin() + la.cos() * dx.cos() * h.cos();
            let hh = sin_alt.asin().to_degrees();
            let denominator = 360.0 * la.cos() * dx.cos() * h.sin();
            if denominator.abs() < 1e-10 {
                println!("  Breaking: denominator too small");
                break;
            }
            dm = (hh - hset) / denominator;
            mx += dm;
            iter += 1;
            if iter <= 5 {
                println!(
                    "  M+1 Iter {}: dm = {}, Mx = {}, hh = {} deg",
                    iter, dm, mx, hh
                );
            }
        }

        // Mx is now relative to M+1 day's 0h UT, so the final result needs +1 day
        mx += 1.0;
        println!(
            "  Final Mx (M+1 + 1.0) = {} (after {} iterations)",
            mx, iter
        );
    } else {
        println!("  Final Mx = {} (after {} iterations)", mx, iter);
    }

    // Final calculation
    let jd_result = jde + mx + tz / 24.0 - dt;
    let jd_start_of_day = ymd_to_jd(y, m, d.floor());

    println!(
        "  jd_result = {} + {} + {}/24 - {} = {}",
        jde, mx, tz, dt, jd_result
    );
    println!(
        "  jd_start_of_day = YMD2JD({}, {}, {}) = {}",
        y,
        m,
        d.floor(),
        jd_start_of_day
    );

    let moonset_hours = (jd_result - jd_start_of_day) * 24.0;
    println!(
        "  moonset_hours = ({} - {}) * 24 = {} hours",
        jd_result, jd_start_of_day, moonset_hours
    );

    moonset_hours
}

fn main() {
    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║   DEBUG: Moonset Calculation - March 19, 2026                  ║");
    println!("╚════════════════════════════════════════════════════════════════╝\n");

    // Serang
    let serang = GeoLocation {
        name: Some("Serang".to_string()),
        latitude: -6.1725,
        longitude: 106.1591,
        elevation: 10.0,
        timezone: 7.0,
    };

    // Jakarta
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

    println!("=== SERANG ===");
    println!(
        "Location: Lat={}, Lon={}, TZ={}",
        serang.latitude, serang.longitude, serang.timezone
    );
    let serang_moonset = debug_calculate_moonset(&serang, &date);
    println!(
        "\n  FINAL: Serang moonset = {:.4} hours = {:02}:{:02}",
        serang_moonset,
        serang_moonset as i32,
        ((serang_moonset - serang_moonset.floor()) * 60.0) as i32
    );

    println!("\n\n=== JAKARTA ===");
    println!(
        "Location: Lat={}, Lon={}, TZ={}",
        jakarta.latitude, jakarta.longitude, jakarta.timezone
    );
    let jakarta_moonset = debug_calculate_moonset(&jakarta, &date);
    println!(
        "\n  FINAL: Jakarta moonset = {:.4} hours = {:02}:{:02}",
        jakarta_moonset,
        jakarta_moonset as i32,
        ((jakarta_moonset - jakarta_moonset.floor()) * 60.0) as i32
    );

    println!("\n\n=== COMPARISON ===");
    println!("Expected from reference:");
    println!("  Serang: 23:47:56 UTC+07 (23.80 hours)");
    println!("  Jakarta: 05:45:28 UTC+07 next day (29.76 hours or 5.76 hours next day)");
    println!("\nActual:");
    println!("  Serang: {:.2} hours", serang_moonset);
    println!("  Jakarta: {:.2} hours", jakarta_moonset);
}
