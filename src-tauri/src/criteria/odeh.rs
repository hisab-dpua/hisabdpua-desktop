// Module untuk kriteria visibilitas Odeh
// Port dari: Muhammad Odeh's criterion (Muhammad Ali Odeh dari Kuwait)
//
// Kriteria Odeh menggunakan formula yang lebih kompleks dengan ARCV dan parallax
// Formula: q = ARCV - threshold, dimana threshold = -0.1018*w³ + 0.7319*w² - 6.3226*w + 7.1651
// w = crescent width dalam arc-minutes (dari crescent_width_at_sunset yang sudah dalam arc-minutes)
//
// Hasil (berdasarkan q value):
// - q > 5.65: Easily visible (Zone A - Hijau)
// - 0.216 < q <= 5.65: Visible dengan optical aid (Zone B - Kuning)
// - -0.014 < q <= 0.216: Visible untuk observers dengan exceptional visual acuity (Zone C - Oranye)
// - q <= -0.014: Not visible (Zone D - Pink)

use crate::map::color::VisibilityCode;
use crate::{GeoLocation, GregorianDate};

/// Struktur hasil evaluasi Odeh criterion
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct OdehResult {
    pub is_visible: bool,
    pub moon_altitude: f64,
    pub sun_altitude: f64,
    pub arcv: f64,
    pub crescent_width: f64,
    pub q_value: f64,
    pub visibility_code: VisibilityCode,
    pub visibility_type: String, // String representation of the code
    pub observation_jd: f64,
}

/// Evaluasi kriteria Odeh
pub fn evaluate_odeh(location: &GeoLocation, date: &GregorianDate, is_evening: bool) -> OdehResult {
    // Hitung parameter hilal pada saat maghrib (TOPOCENTRIC)
    let moon_altitude = crate::astronomy::altitude_at_sunset(location, date, is_evening);
    let _elongation = crate::astronomy::elongation_at_sunset(location, date, is_evening);
    let sun_altitude = calculate_sun_altitude_at_sunset(location, date, is_evening);
    let crescent_width = crate::astronomy::crescent_width_at_sunset(location, date, is_evening);

    // Hitung Julian Day dan time at event (UTC)
    let jd = crate::calendar::gregorian_to_jd(date);
    let event_hour = if is_evening {
        crate::astronomy::calculate_sunset(location, date)
    } else {
        crate::astronomy::calculate_sunrise(location, date)
    };
    let event_hour_ut = event_hour - location.timezone;
    let event_jd = jd + (event_hour_ut / 24.0);

    // Hitung horizontal parallax bulan
    let moon_parallax = crate::astronomy::horizontal_moon_parallax(event_jd);

    // Hitung sun distance (dalam AU)
    let (_, sun_distance) = astro::sun::geocent_ecl_pos(event_jd);

    // Hitung ARCV
    let arcv =
        crate::astronomy::calculate_arcv(moon_altitude, sun_altitude, moon_parallax, sun_distance);

    // Hitung threshold dari crescent width
    // crescent_width_at_sunset sudah mengembalikan nilai dalam arc-minutes
    let threshold = calculate_odeh_threshold(crescent_width);

    // Hitung q value
    let q = arcv - threshold;

    // Evaluasi visibilitas berdasarkan q value (Match Reference Thresholds)
    let (code, is_visible) = evaluate_q_value(q);

    // DEBUG: Log complete Odeh evaluation
    eprintln!(
        "[ODEH DEBUG] ARCV: {:.6}, Threshold: {:.6}, q: {:.6}, Visibility: {:?}",
        arcv, threshold, q, code
    );

    OdehResult {
        is_visible,
        moon_altitude,
        sun_altitude,
        arcv,
        crescent_width,
        q_value: q,
        visibility_code: code,
        visibility_type: format!("{:?}", code),
        observation_jd: event_jd,
    }
}

/// Hitung threshold untuk Odeh criterion
///
/// Threshold = -0.1018*w³ + 0.7319*w² - 6.3226*w + 7.1651
/// w = crescent width dalam arc-minutes
///
/// PENTING: Input w_arcmin sudah dalam satuan arc-minutes dari crescent_width_at_sunset()
/// Jangan konversi lagi!
fn calculate_odeh_threshold(w_arcmin: f64) -> f64 {
    // w sudah dalam arc-minutes, langsung gunakan dalam formula
    let threshold =
        -0.1018 * w_arcmin.powi(3) + 0.7319 * w_arcmin.powi(2) - 6.3226 * w_arcmin + 7.1651;

    // DEBUG: Log threshold calculation
    eprintln!(
        "[ODEH DEBUG] Crescent width: {:.6} arcmin, Threshold: {:.6}",
        w_arcmin, threshold
    );

    // Clamp threshold to reasonable range to avoid extreme values
    threshold.clamp(0.5, 15.0)
}

/// Evaluasi q value untuk menentukan visibilitas (Match Reference Project)
/// - Zone A (Easily Visible): q >= 5.65
/// - Zone C (Optical Aid): 2 <= q < 5.65
/// - Zone E (Not visible with telescope): -0.96 <= q < 2
/// - Zone F (Not visible): q < -0.96
fn evaluate_q_value(q: f64) -> (VisibilityCode, bool) {
    if q >= 5.65 {
        (VisibilityCode::A, true)
    } else if q >= 2.0 {
        (VisibilityCode::C, true)
    } else if q >= -0.96 {
        (VisibilityCode::E, false)
    } else {
        (VisibilityCode::F, false)
    }
}

/// Helper: Hitung altitude matahari pada saat maghrib
fn calculate_sun_altitude_at_sunset(
    location: &GeoLocation,
    date: &GregorianDate,
    is_evening: bool,
) -> f64 {
    let jd = crate::calendar::gregorian_to_jd(date);
    let event_hour = if is_evening {
        crate::astronomy::calculate_sunset(location, date)
    } else {
        crate::astronomy::calculate_sunrise(location, date)
    };
    let event_hour_ut = event_hour - location.timezone;
    let event_jd = jd + (event_hour_ut / 24.0);

    // Sun altitude pada sunset adalah approximately -0.833 degrees (accounting for refraction)
    // Untuk perhitungan lebih akurat, hitung dari sun position
    let sun_pos = crate::astronomy::sun_position(event_jd);

    // Konversi dari ekliptika ke equatorial
    let obliquity = astro::ecliptic::mn_oblq_laskar(astro::time::julian_cent(event_jd));

    let ra = ((sun_pos.longitude.to_radians().sin() * obliquity.cos()
        - sun_pos.latitude.to_radians().tan() * obliquity.sin())
    .atan2(sun_pos.longitude.to_radians().cos()))
    .to_degrees();

    let dec = (sun_pos.latitude.to_radians().sin() * obliquity.cos()
        + sun_pos.longitude.to_radians().cos()
            * sun_pos.latitude.to_radians().sin()
            * obliquity.sin())
    .asin()
    .to_degrees();

    // Hitung altitude
    let lat = location.latitude.to_radians();
    let dec_rad = dec.to_radians();

    // Local Sidereal Time
    let lst = local_sidereal_time(location.longitude, event_jd);
    let ha = (lst - ra).to_radians();

    let altitude = (lat.sin() * dec_rad.sin() + lat.cos() * dec_rad.cos() * ha.cos())
        .asin()
        .to_degrees();

    altitude
}

/// Helper: Hitung Local Sidereal Time
fn local_sidereal_time(longitude: f64, jd: f64) -> f64 {
    let t = astro::time::julian_cent(jd);
    let gmst_hours = 18.697374558 + 879000.0513367 * t + 0.093104 * t * t - 6.2e-6 * t * t * t;
    let gmst_hours = gmst_hours % 24.0;
    let gmst_deg = (gmst_hours * 15.0) % 360.0;

    let lst = (gmst_deg + longitude) % 360.0;

    if lst < 0.0 {
        lst + 360.0
    } else {
        lst
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_odeh_threshold_formula() {
        // Test threshold formula dengan beberapa nilai w
        let w1 = 1.0;
        let threshold1 = calculate_odeh_threshold(w1);
        assert!(threshold1 > 0.0); // Threshold seharusnya positif untuk w kecil

        let w2 = 5.0;
        let threshold2 = calculate_odeh_threshold(w2);
        assert!(threshold2 < threshold1); // Threshold menurun seiring w meningkat
    }

    #[test]
    fn test_q_value_evaluation() {
        let (code, visible) = evaluate_q_value(10.0);
        assert!(visible);
        assert_eq!(code, VisibilityCode::A);

        let (code, visible) = evaluate_q_value(-5.0);
        assert!(!visible);
        assert_eq!(code, VisibilityCode::F);
    }
}
