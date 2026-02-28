//! Debug script untuk menganalisis perhitungan elongasi
//! Bandingkan dengan data referensi ADATA HISAB

use tauri_app_lib::astronomy::astro_provider::EngineType;
use tauri_app_lib::astronomy::{calculate_sunset, moon_position, sun_position};
use tauri_app_lib::{GeoLocation, GregorianDate};

fn main() {
    println!("╔════════════════════════════════════════════════════════════════════════════════╗");
    println!("║           DEBUG PERHITUNGAN ELONGASI - 19 Maret 2026                          ║");
    println!("║           Data Referensi: ADATA HISAB 1 SYAWAL 1447 H                         ║");
    println!(
        "╚════════════════════════════════════════════════════════════════════════════════╝\n"
    );

    // Test dengan kota Jakarta
    let location = GeoLocation {
        name: Some("Jakarta".to_string()),
        latitude: -6.18,
        longitude: 106.83,
        elevation: 10.0,
        timezone: 7.0,
    };

    let date = GregorianDate {
        year: 2026,
        month: 3,
        day: 19.0,
    };

    // Hitung waktu sunset
    let sunset_hour = calculate_sunset(&location, &date);
    let sunset_hour_ut = sunset_hour - location.timezone;
    let jd = tauri_app_lib::calendar::gregorian_to_jd(&date);
    let sunset_jd = jd + (sunset_hour_ut / 24.0);

    println!(
        "Lokasi: Jakarta ({:.4}°, {:.4}°)",
        location.latitude, location.longitude
    );
    println!("Tanggal: 19 Maret 2026");
    println!(
        "Sunset LT: {:02}:{:02}:{:02}",
        sunset_hour as i32,
        ((sunset_hour - sunset_hour.floor()) * 60.0) as i32,
        (((sunset_hour - sunset_hour.floor()) * 60.0
            - ((sunset_hour - sunset_hour.floor()) * 60.0).floor())
            * 60.0) as i32
    );
    println!("Sunset JD: {:.6}", sunset_jd);
    println!();

    // Hitung posisi bulan (geocentric)
    let moon_pos = moon_position(sunset_jd);
    let jc = astro::time::julian_cent(sunset_jd);
    let obliquity = astro::ecliptic::mn_oblq_laskar(jc);

    println!("═══════════════════════════════════════════════════════════════════════════════");
    println!("                         POSISI BULAN (GEOCENTRIC)                             ");
    println!("═══════════════════════════════════════════════════════════════════════════════");
    println!("Longitude (λ): {:.6}°", moon_pos.longitude);
    println!("Latitude (β):  {:.6}°", moon_pos.latitude);
    println!("Distance:      {:.2} km", moon_pos.distance);
    println!();

    // Convert moon ecliptic to equatorial
    let lambda_moon = moon_pos.longitude.to_radians();
    let beta_moon = moon_pos.latitude.to_radians();

    let mut moon_ra = (lambda_moon.sin() * obliquity.cos() - beta_moon.tan() * obliquity.sin())
        .atan2(lambda_moon.cos())
        .to_degrees();
    if moon_ra < 0.0 {
        moon_ra += 360.0;
    }

    let moon_dec = (beta_moon.sin() * obliquity.cos()
        + beta_moon.cos() * obliquity.sin() * lambda_moon.sin())
    .asin()
    .to_degrees();

    println!(
        "Moon RA:  {:.6}° ({:02}h {:02}m {:05.2}s)",
        moon_ra,
        (moon_ra / 15.0) as i32,
        (((moon_ra / 15.0) - (moon_ra / 15.0).floor()) * 60.0) as i32,
        ((((moon_ra / 15.0) - (moon_ra / 15.0).floor()) * 60.0
            - (((moon_ra / 15.0) - (moon_ra / 15.0).floor()) * 60.0).floor())
            * 60.0)
    );
    println!("Moon Dec: {:.6}°", moon_dec);
    println!();

    // Hitung posisi matahari (geocentric)
    let sun_pos = sun_position(sunset_jd);

    println!("═══════════════════════════════════════════════════════════════════════════════");
    println!("                         POSISI MATAHARI (GEOCENTRIC)                          ");
    println!("═══════════════════════════════════════════════════════════════════════════════");
    println!("Longitude (λ): {:.6}°", sun_pos.longitude);
    println!("Latitude (β):  {:.6}°", sun_pos.latitude);
    println!();

    // Convert sun ecliptic to equatorial
    let lambda_sun = sun_pos.longitude.to_radians();
    let beta_sun = sun_pos.latitude.to_radians();

    let mut sun_ra = (lambda_sun.sin() * obliquity.cos() - beta_sun.tan() * obliquity.sin())
        .atan2(lambda_sun.cos())
        .to_degrees();
    if sun_ra < 0.0 {
        sun_ra += 360.0;
    }

    let sun_dec = (beta_sun.sin() * obliquity.cos()
        + beta_sun.cos() * obliquity.sin() * lambda_sun.sin())
    .asin()
    .to_degrees();

    println!(
        "Sun RA:  {:.6}° ({:02}h {:02}m {:05.2}s)",
        sun_ra,
        (sun_ra / 15.0) as i32,
        (((sun_ra / 15.0) - (sun_ra / 15.0).floor()) * 60.0) as i32,
        ((((sun_ra / 15.0) - (sun_ra / 15.0).floor()) * 60.0
            - (((sun_ra / 15.0) - (sun_ra / 15.0).floor()) * 60.0).floor())
            * 60.0)
    );
    println!("Sun Dec: {:.6}°", sun_dec);
    println!();

    // Hitung elongasi geocentric
    let dec1_rad = moon_dec.to_radians();
    let dec2_rad = sun_dec.to_radians();
    let ra_diff_rad = (moon_ra - sun_ra).to_radians();

    let cos_elongation =
        dec1_rad.sin() * dec2_rad.sin() + dec1_rad.cos() * dec2_rad.cos() * ra_diff_rad.cos();
    let cos_elongation = cos_elongation.clamp(-1.0, 1.0);
    let elongation_geo = cos_elongation.acos().to_degrees();

    println!("═══════════════════════════════════════════════════════════════════════════════");
    println!("                         PERHITUNGAN ELONGASI                                  ");
    println!("═══════════════════════════════════════════════════════════════════════════════");
    println!("RA Diff: {:.6}°", (moon_ra - sun_ra));
    println!("cos(elong): {:.8}", cos_elongation);
    println!();
    println!("ELONGASI GEOCENTRIC: {:.6}°", elongation_geo);
    println!(
        "                    = {}° {}' {}",
        elongation_geo as i32,
        ((elongation_geo - elongation_geo.floor()) * 60.0) as i32,
        (((elongation_geo - elongation_geo.floor()) * 60.0
            - ((elongation_geo - elongation_geo.floor()) * 60.0).floor())
            * 60.0)
    );
    println!();

    // Hitung elongasi topocentric
    let elongation_topo =
        tauri_app_lib::astronomy::hilal::elongation_at_sunset(&location, &date, true);
    println!("ELONGASI TOPOCENTRIC: {:.6}°", elongation_topo);
    println!(
        "                     = {}° {}' {}",
        elongation_topo as i32,
        ((elongation_topo - elongation_topo.floor()) * 60.0) as i32,
        (((elongation_topo - elongation_topo.floor()) * 60.0
            - ((elongation_topo - elongation_topo.floor()) * 60.0).floor())
            * 60.0)
    );
    println!();

    // Referensi dari ADATA HISAB untuk Jakarta
    let ref_elongation = 5.0 + 41.0 / 60.0 + 55.0 / 3600.0; // 5°41'55" from ADATA HISAB Addurul Aniq
    println!("═══════════════════════════════════════════════════════════════════════════════");
    println!("                         PERBANDINGAN DENGAN REFERENSI                         ");
    println!("═══════════════════════════════════════════════════════════════════════════════");
    println!("Referensi (Addurul Aniq): 5°41'55");
    println!("Elongasi Geo (Rust):      {:.6}°", elongation_geo);
    println!("Elongasi Topo (Rust):     {:.6}°", elongation_topo);
    println!();
    println!("Selisih Geo:  {:.3}°", elongation_geo - ref_elongation);
    println!("Selisih Topo: {:.3}°", elongation_topo - ref_elongation);
    println!();

    // Debug topocentric coordinates
    println!("═══════════════════════════════════════════════════════════════════════════════");
    println!("                         TOPOCENTRIC COORDINATES DEBUG                         ");
    println!("═══════════════════════════════════════════════════════════════════════════════");

    let (moon_ra_topo, moon_dec_topo) =
        tauri_app_lib::astronomy::topocentric::moon_topocentric_ra_dec(&location, sunset_jd);
    let (sun_ra_topo, sun_dec_topo) =
        tauri_app_lib::astronomy::topocentric::sun_topocentric_ra_dec(&location, sunset_jd);

    println!("Moon Topocentric:");
    println!(
        "  RA:  {:.6}° ({:02}h {:02}m {:05.2}s)",
        moon_ra_topo,
        (moon_ra_topo / 15.0) as i32,
        (((moon_ra_topo / 15.0) - (moon_ra_topo / 15.0).floor()) * 60.0) as i32,
        ((((moon_ra_topo / 15.0) - (moon_ra_topo / 15.0).floor()) * 60.0
            - (((moon_ra_topo / 15.0) - (moon_ra_topo / 15.0).floor()) * 60.0).floor())
            * 60.0)
    );
    println!("  Dec: {:.6}°", moon_dec_topo);
    println!(
        "  ΔRA: {:.4}°, ΔDec: {:.4}°",
        moon_ra_topo - moon_ra,
        moon_dec_topo - moon_dec
    );
    println!();

    println!("Sun Topocentric:");
    println!(
        "  RA:  {:.6}° ({:02}h {:02}m {:05.2}s)",
        sun_ra_topo,
        (sun_ra_topo / 15.0) as i32,
        (((sun_ra_topo / 15.0) - (sun_ra_topo / 15.0).floor()) * 60.0) as i32,
        ((((sun_ra_topo / 15.0) - (sun_ra_topo / 15.0).floor()) * 60.0
            - (((sun_ra_topo / 15.0) - (sun_ra_topo / 15.0).floor()) * 60.0).floor())
            * 60.0)
    );
    println!("  Dec: {:.6}°", sun_dec_topo);
    println!(
        "  ΔRA: {:.4}°, ΔDec: {:.4}°",
        sun_ra_topo - sun_ra,
        sun_dec_topo - sun_dec
    );
    println!();

    // Test dengan Elongation dari astro_provider (calculate_hilal_visibility)
    println!("═══════════════════════════════════════════════════════════════════════════════");
    println!("                         DARI calculate_hilal_visibility                       ");
    println!("═══════════════════════════════════════════════════════════════════════════════");

    match tauri_app_lib::commands::hilal::calculate_hilal_visibility_command(
        location.clone(),
        2026,
        3,
        19,
        EngineType::Meeus,
    ) {
        Ok(result) => {
            println!("Elongation Geo:  {:.6}°", result.ephemeris.elongation_geo);
            println!("Elongation Topo: {:.6}°", result.ephemeris.elongation_topo);
            println!();
            println!(
                "Moon Longitude Geo: {:.6}°",
                result.ephemeris.moon_longitude_geo
            );
            println!(
                "Moon Longitude Topo: {:.6}°",
                result.ephemeris.moon_longitude_topo
            );
            println!(
                "Sun Longitude Geo: {:.6}°",
                result.ephemeris.sun_longitude_geo
            );
            println!(
                "Sun Longitude Topo: {:.6}°",
                result.ephemeris.sun_longitude_topo
            );
        }
        Err(e) => {
            println!("Error: {}", e);
        }
    }
}
