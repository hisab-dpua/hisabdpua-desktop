//! Test comparison with VB6 reference output for 17 Feb 2026
//! Location: POB Cibeas Pelabuhan Ratu SukabumI (7°04'26"S, 106°31'53"E), GMT+7

use tauri_app_lib::astronomy;
use tauri_app_lib::astronomy::moon_phases_vb6::calculate_new_moon_jde_vb6;
use tauri_app_lib::*;

fn main() {
    println!("=== Comparison Test: Rust vs VB6 for 17 Feb 2026 ===\n");

    // VB6 Location: 7°04'26"S, 106°31'53"E, GMT+7
    let location = GeoLocation {
        name: None,
        latitude: -7.0 - 4.0 / 60.0 - 26.0 / 3600.0, // -7.074°
        longitude: 106.0 + 31.0 / 60.0 + 53.0 / 3600.0, // 106.531°
        elevation: 0.0,
        timezone: 7.0, // WIB
    };

    let date = GregorianDate {
        year: 2026,
        month: 2,
        day: 17.0,
    };

    println!(
        "Location: {:.4}°S, {:.4}°E, TZ: +7",
        -location.latitude, location.longitude
    );
    println!("Date: {} February {}", date.day as i32, date.year);
    println!();

    // ========== VB6 Reference Values ==========
    println!("--- VB6 Reference Values ---");
    println!("Sunset:           18:17:21 WIB");
    println!("Moonset:          18:13:39 WIB");
    println!("Lag Time:         -00h 03m 42s");
    println!("Conjunction (Geo): 17:01:02 LT");
    println!("Conjunction (Topo): 20:19:41 LT");
    println!("Moon Age (Topo):   -00h 43m 41s");
    println!("Elongation (Geo):  1°01'57\"");
    println!("Elongation (Topo): 1°18'58\"");
    println!("Moon Alt (Topo):   -1°41'05\"");
    println!("Sun Alt (Topo):    -0°51'37\"");
    println!("Moon Azimuth:      256°52'45\"");
    println!("Sun Azimuth:       257°54'16\"");
    println!("Moon HP:           57' 01\"");
    println!("Sun HP:            8.90\"");
    println!("Moon SD:           16' 11\"");
    println!("Sun SD:            15' 32\"");
    println!();

    // ========== Rust Calculation Results ==========
    println!("--- Rust Calculation Results ---");

    // 1. Calculate sunset
    let sunset_local = astronomy::sun::calculate_sunset(&location, &date);
    let sunset_hours = sunset_local as u32;
    let sunset_minutes = ((sunset_local - sunset_hours as f64) * 60.0) as u32;
    let sunset_seconds =
        (((sunset_local - sunset_hours as f64) * 60.0 - sunset_minutes as f64) * 60.0) as u32;
    println!(
        "Sunset:           {:02}:{:02}:{:02} WIB",
        sunset_hours, sunset_minutes, sunset_seconds
    );

    // 2. Calculate moonset
    let moonset_local = astronomy::ephemeris_utils::calculate_moonset(&location, &date);
    let moonset_hours = moonset_local as u32;
    let moonset_minutes = ((moonset_local - moonset_hours as f64) * 60.0) as u32;
    let moonset_seconds =
        (((moonset_local - moonset_hours as f64) * 60.0 - moonset_minutes as f64) * 60.0) as u32;
    println!(
        "Moonset:          {:02}:{:02}:{:02} WIB",
        moonset_hours, moonset_minutes, moonset_seconds
    );

    // 3. Calculate lag time
    let lag_str = astronomy::ephemeris_utils::calculate_lag_time(sunset_local, moonset_local);
    println!("Lag Time:         {}", lag_str);

    // 4. Calculate conjunction using VB6-style calculation
    // VB6: JM_GeoNewMoon calculation
    let conjunction_jde = calculate_new_moon_jde_vb6(date.year, date.month as u8, date.day);

    // Convert JDE (TT) to UTC
    let delta_t =
        astronomy::moon_phases_vb6::delta_t_vb6(date.year, date.month as u8, date.day) / 86400.0;
    let jd_utc = conjunction_jde - delta_t;

    // Convert to local time
    let jd_local = jd_utc + 7.0 / 24.0;
    let conjunction_hour = (jd_local - jd_local.floor()) * 24.0;
    let conj_hours = conjunction_hour as u32;
    let conj_minutes = ((conjunction_hour - conj_hours as f64) * 60.0) as u32;
    let conj_seconds =
        (((conjunction_hour - conj_hours as f64) * 60.0 - conj_minutes as f64) * 60.0) as u32;
    println!(
        "Conjunction (Geo): {:02}:{:02}:{:02} LT",
        conj_hours, conj_minutes, conj_seconds
    );

    // 5. Calculate elongation
    let elongation_geo = astronomy::hilal::elongation_at_sunset(&location, &date, false);
    let elongation_topo = astronomy::hilal::elongation_at_sunset(&location, &date, true);
    println!("Elongation (Geo):  {:.4}°", elongation_geo);
    println!("Elongation (Topo): {:.4}°", elongation_topo);

    // 6. Calculate detailed ephemeris at sunset
    // FIX: sunset_local is in local time (WIB = UTC+7), so JD in UT = ymd_to_jd + (sunset_local - 7)/24
    // This gives the correct UT time: 18:17 local -> 11:17 UT
    let ymd_jd = astronomy::ephemeris_utils::ymd_to_jd(date.year, date.month as u8, date.day);
    let sunset_jd = ymd_jd + (sunset_local - location.timezone) / 24.0;

    println!(
        "DEBUG: ymd_to_jd = {:.6}, sunset_local = {:.4}h, timezone = {:.1}, sunset_jd = {:.6}",
        ymd_jd, sunset_local, location.timezone, sunset_jd
    );

    let moon_geo = astronomy::moon_position(sunset_jd);
    let sun_geo = astronomy::sun_position(sunset_jd);

    // Horizontal Parallax
    let moon_hp_deg = (6378.14 / moon_geo.distance).asin().to_degrees();
    let moon_hp_arcmin = moon_hp_deg * 60.0;
    let sun_hp_deg = 8.794 / 3600.0 / sun_geo.distance;
    let sun_hp_arcsec = sun_hp_deg * 3600.0;

    println!("Moon HP:           {:.2}'", moon_hp_arcmin);
    println!("Sun HP:            {:.2}\"", sun_hp_arcsec);

    // Semidiameters
    let moon_sd_deg = (358473400.0 / moon_geo.distance) / 3600.0;
    let sun_sd_deg = (959.63 / sun_geo.distance) / 3600.0;
    let moon_sd_arcmin = moon_sd_deg * 60.0;
    let sun_sd_arcmin = sun_sd_deg * 60.0;

    println!("Moon SD:           {:.2}'", moon_sd_arcmin);
    println!("Sun SD:            {:.2}'", sun_sd_arcmin);

    // Moon age at sunset
    let sunset_jd_local =
        astronomy::ephemeris_utils::ymd_to_jd(date.year, date.month as u8, date.day)
            + sunset_local / 24.0;
    let moon_age_hours = (sunset_jd_local - jd_utc) * 24.0;
    println!(
        "Moon Age at Sunset: {:.2}h (positive means after conjunction)",
        moon_age_hours
    );

    // Horizontal coordinates at sunset
    let t = (sunset_jd - 2451545.0) / 36525.0;

    // Calculate GMST in degrees (formula from VB6)
    let gmst_deg = 280.46061837 + 360.98564736629 * (sunset_jd - 2451545.0) + 0.000387933 * t * t
        - (t * t * t) / 38710000.0;

    // LST = GMST + longitude (both in degrees)
    let lst_deg = gmst_deg + location.longitude;
    let lst_deg_norm = lst_deg.rem_euclid(360.0);

    println!("DEBUG sunset_jd = {:.6}", sunset_jd);
    println!("DEBUG t = {:.8}", t);
    println!("DEBUG GMST = {:.4}°", gmst_deg);
    println!("DEBUG longitude = {:.4}°", location.longitude);
    println!(
        "DEBUG LST = {:.4}° (before norm), {:.4}° (after norm)",
        lst_deg, lst_deg_norm
    );

    // Topocentric moon position
    let moon_topo = astronomy::topocentric::moon_topocentric_position(
        &location,
        sunset_jd,
        moon_geo.right_ascension,
        moon_geo.declination,
        moon_geo.distance,
        moon_geo.longitude,
        moon_geo.latitude,
    );

    let (sun_ra_topo, sun_dec_topo) =
        astronomy::topocentric::sun_topocentric_ra_dec(&location, sunset_jd);

    // Altitude calculations - FIXED VB6-compatible method
    // VB6 formula: apparent_altitude = geocentric_altitude - refraction
    // Then for Moon: topocentric_apparent = apparent_altitude - parallax

    let lat_rad = location.latitude.to_radians();

    // Calculate geocentric airless altitude
    let sun_ha_geo = (lst_deg_norm - sun_geo.right_ascension).to_radians();
    let sun_alt_geo_airless = (lat_rad.sin() * sun_geo.declination.to_radians().sin()
        + lat_rad.cos() * sun_geo.declination.to_radians().cos() * sun_ha_geo.cos())
    .asin()
    .to_degrees();

    // DEBUG: Print intermediate values for Sun calculation
    eprintln!(
        "[DEBUG Sun] lst_deg_norm: {:.4}, sun.ra: {:.4}, sun.dec: {:.4}, sun_ha_deg: {:.4}",
        lst_deg_norm,
        sun_geo.right_ascension,
        sun_geo.declination,
        sun_ha_geo.to_degrees()
    );
    eprintln!(
        "[DEBUG Sun] sun_alt_geo_airless: {:.6}°",
        sun_alt_geo_airless
    );

    let moon_ha_geo = (lst_deg_norm - moon_geo.right_ascension).to_radians();
    let moon_alt_geo_airless = (lat_rad.sin() * moon_geo.declination.to_radians().sin()
        + lat_rad.cos() * moon_geo.declination.to_radians().cos() * moon_ha_geo.cos())
    .asin()
    .to_degrees();

    // VB6 refraction calculation
    // RefractionApparentAltitude(h0) returns refraction in arcminutes
    // For h0 < -0.27°, VB6 returns 0 (no refraction below this threshold)
    let calculate_vb6_refraction_deg = |h_geo: f64| -> f64 {
        if h_geo < -0.27 {
            return 0.0;
        }
        // VB6: r = 1 / Tan(deg2rad(h0 + 7.31 / (h0 + 4.4))) + 0.0013515
        //      dR1 = -0.06 * sin(deg2rad(14.7 * r / 60 + 13))
        //      Result = (r + dR1 / 60) * (P/1010) * (283/(273+T))
        let r = 1.0 / (h_geo + 7.31 / (h_geo + 4.4)).to_radians().tan() + 0.0013515;
        let d_r1 = -0.06 * ((14.7 * r / 60.0) + 13.0).to_radians().sin();
        let d_r2 = 1.0; // P=1010, T=10 → (1010/1010) * (283/283) = 1.0
        (r + d_r1 / 60.0) * d_r2 / 60.0 // Convert arcminutes to degrees
    };

    let sun_refraction_deg = calculate_vb6_refraction_deg(sun_alt_geo_airless);
    let moon_refraction_deg = calculate_vb6_refraction_deg(moon_alt_geo_airless);

    // VB6 formula: apparent_altitude = geocentric_altitude - refraction
    // This is because RefractionApparentAltitude converts apparent → true
    // So to go true → apparent, we subtract refraction
    let sun_alt_apparent = sun_alt_geo_airless - sun_refraction_deg;

    // For Moon: apparent altitude = geocentric - refraction
    let moon_alt_apparent = moon_alt_geo_airless - moon_refraction_deg;

    // Then apply parallax: topocentric = apparent - parallax
    // VB6: parallax = Asin(Sin(HP) * Cos(apparent_altitude))
    // IMPORTANT: Sun and Moon have different HP values!
    // Sun HP ≈ 8.9 arcseconds (0.0025°)
    // Moon HP ≈ 57 arcminutes (0.95°)
    let sun_hp_deg: f64 = 8.794 / 3600.0; // Sun horizontal parallax in degrees
    let sun_parallax_correction = (sun_hp_deg.to_radians().sin()
        * sun_alt_apparent.to_radians().cos())
    .asin()
    .to_degrees();
    let moon_parallax_correction = (moon_hp_deg.to_radians().sin()
        * moon_alt_apparent.to_radians().cos())
    .asin()
    .to_degrees();

    println!(
        "DEBUG: sun_alt_geo = {:.4}°, refr = {:.4}°, apparent = {:.4}°, parallax = {:.4}° -> topo = {:.4}°",
        sun_alt_geo_airless, sun_refraction_deg, sun_alt_apparent, sun_parallax_correction, sun_alt_geo_airless - sun_refraction_deg - sun_parallax_correction
    );
    println!(
        "DEBUG: moon_alt_geo = {:.4}°, refr = {:.4}°, apparent = {:.4}°, parallax = {:.4}° -> topo = {:.4}°",
        moon_alt_geo_airless, moon_refraction_deg, moon_alt_apparent, moon_parallax_correction, moon_alt_geo_airless - moon_refraction_deg - moon_parallax_correction
    );

    // Sun topocentric apparent altitude (parallax negligible for Sun, ~9 arcsec)
    let sun_alt_topo_apparent = sun_alt_apparent - sun_parallax_correction;

    // Moon topocentric apparent altitude
    let moon_alt_topo_apparent = moon_alt_apparent - moon_parallax_correction;

    println!("Moon Alt (Topo):  {:.4}°", moon_alt_topo_apparent);
    println!("Sun Alt (Topo):    {:.4}°", sun_alt_topo_apparent);

    // Azimuth calculations
    let moon_azimuth = astronomy::ephemeris_utils::calculate_azimuth(
        lst_deg_norm - moon_geo.right_ascension,
        moon_geo.declination,
        location.latitude,
    );
    let sun_azimuth = astronomy::ephemeris_utils::calculate_azimuth(
        lst_deg_norm - sun_geo.right_ascension,
        sun_geo.declination,
        location.latitude,
    );

    println!("Moon Azimuth:      {:.4}°", moon_azimuth);
    println!("Sun Azimuth:       {:.4}°", sun_azimuth);

    // Relative azimuth
    let relative_azimuth = moon_azimuth - sun_azimuth;
    println!("Relative Azimuth:  {:.4}°", relative_azimuth);

    println!();
    println!("=== Comparison Summary ===");

    // VB6 values
    let vb6_sunset = 18.0 + 17.0 / 60.0 + 21.0 / 3600.0;
    let vb6_moonset = 18.0 + 13.0 / 60.0 + 39.0 / 3600.0;
    let vb6_elong_geo = 1.0 + 1.0 / 60.0 + 57.0 / 3600.0;
    let vb6_elong_topo = 1.0 + 18.0 / 60.0 + 58.0 / 3600.0;
    let vb6_moon_alt = -1.0 - 41.0 / 60.0 - 5.0 / 3600.0;
    let vb6_sun_alt = -0.0 - 51.0 / 60.0 - 37.0 / 3600.0;
    let vb6_moon_az = 256.0 + 52.0 / 60.0 + 45.0 / 3600.0;
    let vb6_sun_az = 257.0 + 54.0 / 60.0 + 16.0 / 3600.0;

    println!(
        "Sunset diff:       VB6 18:17:21 vs Rust {:02}:{:02}:{:02} (diff: {:.2} min)",
        sunset_hours,
        sunset_minutes,
        sunset_seconds,
        (sunset_local - vb6_sunset) * 60.0
    );

    println!(
        "Moonset diff:      VB6 18:13:39 vs Rust {:02}:{:02}:{:02} (diff: {:.2} min)",
        moonset_hours,
        moonset_minutes,
        moonset_seconds,
        (moonset_local - vb6_moonset) * 60.0
    );

    println!(
        "Elongation (Geo):  VB6 {:.4}° vs Rust {:.4}° (diff: {:.4}°)",
        vb6_elong_geo,
        elongation_geo,
        elongation_geo - vb6_elong_geo
    );
    println!(
        "Elongation (Topo): VB6 {:.4}° vs Rust {:.4}° (diff: {:.4}°)",
        vb6_elong_topo,
        elongation_topo,
        elongation_topo - vb6_elong_topo
    );

    println!(
        "Moon Alt (Topo):   VB6 {:.4}° vs Rust {:.4}° (diff: {:.4}°)",
        vb6_moon_alt,
        moon_alt_topo_apparent,
        moon_alt_topo_apparent - vb6_moon_alt
    );
    println!(
        "Sun Alt (Topo):    VB6 {:.4}° vs Rust {:.4}° (diff: {:.4}°)",
        vb6_sun_alt,
        sun_alt_topo_apparent,
        sun_alt_topo_apparent - vb6_sun_alt
    );

    println!(
        "Moon Azimuth:      VB6 {:.4}° vs Rust {:.4}° (diff: {:.4}°)",
        vb6_moon_az,
        moon_azimuth,
        moon_azimuth - vb6_moon_az
    );
    println!(
        "Sun Azimuth:       VB6 {:.4}° vs Rust {:.4}° (diff: {:.4}°)",
        vb6_sun_az,
        sun_azimuth,
        sun_azimuth - vb6_sun_az
    );

    // Check if results are within tolerance
    println!();
    println!("=== VERIFICATION ===");
    let tol_time = 0.01; // 0.01 hours = 36 seconds
    let tol_deg = 0.01; // 0.01 degrees

    let sunset_ok = (sunset_local - vb6_sunset).abs() < tol_time;
    let moonset_ok = (moonset_local - vb6_moonset).abs() < tol_time;
    let elong_geo_ok = (elongation_geo - vb6_elong_geo).abs() < tol_deg;
    let elong_topo_ok = (elongation_topo - vb6_elong_topo).abs() < tol_deg;
    let moon_alt_ok = (moon_alt_topo_apparent - vb6_moon_alt).abs() < tol_deg;
    let sun_alt_ok = (sun_alt_topo_apparent - vb6_sun_alt).abs() < tol_deg;
    let moon_az_ok = (moon_azimuth - vb6_moon_az).abs() < tol_deg;
    let sun_az_ok = (sun_azimuth - vb6_sun_az).abs() < tol_deg;

    println!(
        "Sunset:           {} (diff: {:.3}°)",
        if sunset_ok { "✓ PASS" } else { "✗ FAIL" },
        (sunset_local - vb6_sunset) * 60.0
    );
    println!(
        "Moonset:          {} (diff: {:.3} min)",
        if moonset_ok { "✓ PASS" } else { "✗ FAIL" },
        (moonset_local - vb6_moonset) * 60.0
    );
    println!(
        "Elongation (Geo): {} (diff: {:.3}°)",
        if elong_geo_ok { "✓ PASS" } else { "✗ FAIL" },
        elongation_geo - vb6_elong_geo
    );
    println!(
        "Elongation (Topo): {} (diff: {:.3}°)",
        if elong_topo_ok {
            "✓ PASS"
        } else {
            "✗ FAIL"
        },
        elongation_topo - vb6_elong_topo
    );
    println!(
        "Moon Alt (Topo):  {} (diff: {:.3}°)",
        if moon_alt_ok { "✓ PASS" } else { "✗ FAIL" },
        moon_alt_apparent - vb6_moon_alt
    );
    println!(
        "Sun Alt (Topo):    {} (diff: {:.3}°)",
        if sun_alt_ok { "✓ PASS" } else { "✗ FAIL" },
        sun_alt_apparent - vb6_sun_alt
    );
    println!(
        "Moon Azimuth:      {} (diff: {:.3}°)",
        if moon_az_ok { "✓ PASS" } else { "✗ FAIL" },
        moon_azimuth - vb6_moon_az
    );
    println!(
        "Sun Azimuth:       {} (diff: {:.3}°)",
        if sun_az_ok { "✓ PASS" } else { "✗ FAIL" },
        sun_azimuth - vb6_sun_az
    );

    let all_pass = sunset_ok
        && moonset_ok
        && elong_geo_ok
        && elong_topo_ok
        && moon_alt_ok
        && sun_alt_ok
        && moon_az_ok
        && sun_az_ok;
    if all_pass {
        println!("\n🎉 ALL TESTS PASSED! Calculations are VB6-compatible.");
    } else {
        println!("\n⚠️  Some tests failed. Further investigation needed.");
    }
}
