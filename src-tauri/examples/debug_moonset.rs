// Debug moonset calculation for Feb 17, 2026 - Sukabumi
// Compare with VB6 step-by-step
use tauri_app_lib::*;

fn main() {
    let location = GeoLocation {
        name: None,
        latitude: -7.0 - 4.0 / 60.0 - 26.0 / 3600.0, // 7°04'26" S
        longitude: 106.0 + 31.0 / 60.0 + 53.0 / 3600.0, // 106°31'53" E
        elevation: 0.0,
        timezone: 7.0,
    };

    let date = GregorianDate {
        year: 2026,
        month: 2,
        day: 17.0,
    };

    println!("╔═══════════════════════════════════════════════════════════════════╗");
    println!("║     DEBUG MOONSET: TAURI vs VB6 - 17 Februari 2026                ║");
    println!("╚═══════════════════════════════════════════════════════════════════╝\n");

    // VB6 Reference values
    println!("VB6 REFERENCE VALUES:");
    println!("  Sunset:     18:17:21 UTC+07:00");
    println!("  Moonset:    18:13:39 UTC+07:00");
    println!("  Lag Time:   -00h 03m 42s");
    println!();

    // Calculate moonset using Tauri
    let moonset_hours = astronomy::ephemeris_utils::calculate_moonset(&location, &date);
    println!("TAURI CALCULATION:");
    println!(
        "  Moonset:    {:.4} hours = {:02}:{:02}:{:02}",
        moonset_hours,
        moonset_hours.floor() as i32,
        ((moonset_hours - moonset_hours.floor()) * 60.0).floor() as i32,
        (((moonset_hours - moonset_hours.floor()) * 60.0
            - ((moonset_hours - moonset_hours.floor()) * 60.0).floor())
            * 60.0)
            .round() as i32
    );
    println!();

    // Calculate sunset for lag time
    let sunset_hours = astronomy::sun::calculate_sunset(&location, &date);
    let lag_hours = moonset_hours - sunset_hours;
    println!("LAG TIME:");
    println!("  Sunset:     {:.4} hours", sunset_hours);
    println!("  Moonset:    {:.4} hours", moonset_hours);
    println!(
        "  Lag:        {:.4} hours = {}h {}m {}s",
        lag_hours,
        lag_hours.abs().floor() as i32,
        ((lag_hours.abs() - lag_hours.abs().floor()) * 60.0).floor() as i32,
        (((lag_hours.abs() - lag_hours.abs().floor()) * 60.0
            - ((lag_hours.abs() - lag_hours.abs().floor()) * 60.0).floor())
            * 60.0)
            .round() as i32
    );
    println!();

    // Detailed debug of moonset calculation
    println!("DEBUGGING MOONSET CALCULATION:");
    println!("─────────────────────────────────────────────────────────────────────");

    let l = location.latitude;
    let b = location.longitude;
    let tz = location.timezone;
    let y = date.year;
    let m = date.month as u8;
    let d = date.day;
    let la = l.to_radians();

    // Delta T
    let dt = astronomy::sun_vb6::delta_t(y, m, d) / 86400.0;
    println!("  Delta T:    {:.6} days = {:.2} seconds", dt, dt * 86400.0);
    println!("  VB6 DT:     75.01 seconds");
    println!();

    // JDE
    let jde = astronomy::ephemeris_utils::ymd_to_jd(y, m, d);
    println!("  JDE:        {:.6}", jde);
    println!("  VB6 JDE:    2461088.5");
    println!();

    // dL
    let d_l = d + tz / 24.0;
    println!("  dL:         {:.6}", d_l);
    println!();

    // Moon positions
    let moon0 = astronomy::ephemeris_utils::get_moon_position_data(
        &location,
        astronomy::ephemeris_utils::ymd_to_jd(y, m, d_l) + dt,
    );
    let moon1 = astronomy::ephemeris_utils::get_moon_position_data(
        &location,
        astronomy::ephemeris_utils::ymd_to_jd(y, m, d_l - 1.0) + dt,
    );
    let moon2 = astronomy::ephemeris_utils::get_moon_position_data(
        &location,
        astronomy::ephemeris_utils::ymd_to_jd(y, m, d_l + 1.0) + dt,
    );

    println!("  MOON POSITIONS (Geocentric Apparent):");
    println!(
        "    Moon0 (M):   RA={:.4}°, Dec={:.4}°, GMST={:.4}°, Par={:.4}°",
        moon0.ra, moon0.dec, moon0.gmst, moon0.parallax
    );
    println!(
        "    Moon1 (M-1): RA={:.4}°, Dec={:.4}°",
        moon1.ra, moon1.dec
    );
    println!(
        "    Moon2 (M+1): RA={:.4}°, Dec={:.4}°",
        moon2.ra, moon2.dec
    );
    println!();

    // hset
    let refraction =
        astronomy::ephemeris_utils::refraction_apparent_altitude(0.0, 1010.0, 10.0) / 60.0;
    let hset = 0.7275 * moon0.parallax - refraction;
    println!("  hset (moonset altitude): {:.6}°", hset);
    println!("    = 0.7275 * {:.4}° - {:.4}°", moon0.parallax, refraction);
    println!();

    // h0
    let dec0_rad = moon0.dec.to_radians();
    let cos_h0 =
        (hset.to_radians().sin() - la.sin() * dec0_rad.sin()) / (la.cos() * dec0_rad.cos());
    let cos_h0_clamped = cos_h0.clamp(-1.0, 1.0);
    let h0 = cos_h0_clamped.acos();
    println!(
        "  h0 (hour angle at moonset): {:.6}° = {:.6} rad",
        h0.to_degrees(),
        h0
    );
    println!("    cos(h0) = {:.6}", cos_h0);
    println!("    clamped = {:.6}", cos_h0_clamped);
    println!();

    // Interpolation coefficients
    let mut a1 = astronomy::ephemeris_utils::modulus_vb6(moon0.dec - moon1.dec, 360.0);
    if a1 > 100.0 {
        a1 -= 360.0;
    }

    let mut b1 = astronomy::ephemeris_utils::modulus_vb6(moon2.dec - moon0.dec, 360.0);
    if b1 > 100.0 {
        b1 -= 360.0;
    }

    let mut c1 = astronomy::ephemeris_utils::modulus_vb6(b1 - a1, 360.0);
    if c1 > 100.0 {
        c1 -= 360.0;
    }

    let mut a2 = astronomy::ephemeris_utils::modulus_vb6(moon0.ra - moon1.ra, 360.0);
    if a2 > 100.0 {
        a2 -= 360.0;
    }

    let mut b2 = astronomy::ephemeris_utils::modulus_vb6(moon2.ra - moon0.ra, 360.0);
    if b2 > 100.0 {
        b2 -= 360.0;
    }

    let mut c2 = astronomy::ephemeris_utils::modulus_vb6(b2 - a2, 360.0);
    if c2 > 100.0 {
        c2 -= 360.0;
    }

    println!("  INTERPOLATION COEFFICIENTS:");
    println!("    Declination: A1={:.6}, b1={:.6}, C1={:.6}", a1, b1, c1);
    println!("    Right Asc:   A2={:.6}, b2={:.6}, C2={:.6}", a2, b2, c2);
    println!();

    // M0 and Mx
    let m0 = astronomy::ephemeris_utils::modulus_vb6((moon0.ra - b - moon0.gmst) / 360.0, 1.0);
    let mut mx_initial = m0 + h0.to_degrees() / 360.0;

    println!("  INITIAL VALUES:");
    println!("    M0 = {:.6}", m0);
    println!("    Mx = {:.6}", mx_initial);
    println!();

    // Iterative correction (first few iterations)
    println!("  ITERATIVE CORRECTION:");
    let mut mx = mx_initial;
    let mut dm: f64 = 1.0;
    let mut iteration = 0;

    while dm.abs() > 0.0000001 && iteration < 20 {
        let theta = moon0.gmst + 360.985647 * mx;
        let n = mx + dt;
        let dx = (moon0.dec + 0.5 * n * (a1 + b1 + n * c1)).to_radians();
        let h = (theta + b - (moon0.ra + 0.5 * n * (a2 + b2 + n * c2))).to_radians();
        let sin_alt = la.sin() * dx.sin() + la.cos() * dx.cos() * h.cos();
        let hh = sin_alt.asin().to_degrees();
        let denominator = 360.0 * la.cos() * dx.cos() * h.sin();
        dm = if denominator.abs() < 1e-10 {
            0.0
        } else {
            (hh - hset) / denominator
        };

        println!(
            "    Iter {}: theta={:.4}, n={:.6}, dx={:.4}°, h={:.4}°, hh={:.4}°, dm={:.8}",
            iteration,
            theta,
            n,
            dx.to_degrees(),
            h.to_degrees(),
            hh,
            dm
        );

        mx += dm;
        iteration += 1;
    }

    println!();
    println!("  FINAL Mx: {:.6}", mx);
    println!();

    // Final calculation
    let jd_result = jde + mx + tz / 24.0 - dt;
    let jd_start_of_day = astronomy::ephemeris_utils::ymd_to_jd(y, m, d.floor());
    let moonset_hours = (jd_result - jd_start_of_day) * 24.0 + tz;

    println!("  FINAL CALCULATION:");
    println!("    JDE:        {:.6}", jde);
    println!("    Mx:         {:.6}", mx);
    println!("    Tz/24:      {:.6}", tz / 24.0);
    println!("    dt:         {:.6}", dt);
    println!("    JD result:  {:.6}", jd_result);
    println!("    JD start:   {:.6}", jd_start_of_day);
    println!(
        "    Moonset:    {:.6} hours = {:02}:{:02}:{:02}",
        moonset_hours,
        moonset_hours.floor() as i32,
        ((moonset_hours - moonset_hours.floor()) * 60.0).floor() as i32,
        (((moonset_hours - moonset_hours.floor()) * 60.0
            - ((moonset_hours - moonset_hours.floor()) * 60.0).floor())
            * 60.0)
            .round() as i32
    );
    println!();

    // Comparison
    println!("═════════════════════════════════════════════════════════════════════");
    println!("COMPARISON:");
    println!("  VB6 Moonset:    18.2275 hours (18:13:39)");
    println!("  Tauri Moonset:  {:.4} hours", moonset_hours);
    println!(
        "  Difference:     {:.4} hours = {:.1} minutes",
        (moonset_hours - 18.2275).abs(),
        (moonset_hours - 18.2275).abs() * 60.0
    );
}
