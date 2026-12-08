// Module untuk kriteria visibilitas Odeh
// Port dari: Muhammad Odeh's criterion (Muhammad Ali Odeh dari Kuwait)
//
// Kriteria Odeh menggunakan formula yang lebih kompleks dengan ARCV dan parallax
// Berdasarkan pada paper: "New Criterion for Lunar Crescent Visibility" (Odeh 2004)
//
// Referensi: https://link.springer.com/article/10.1007/s10686-005-9002-5
//
// Perbedaan utama dengan Yallop:
// - Odeh menggunakan topocentric elongation (ARCL) - vector angle
// - Odeh menggunakan formula: ARCV = acos(cos(ARCL) / cos(DAZ))
// - Odeh menghitung pada Best Time (Sunset + 4/9 * LagTime), sama seperti Yallop
//
// Formula: q = ARCV - threshold, dimana threshold = -0.1018*w³ + 0.7319*w² - 6.3226*w + 7.1651
// w = crescent width dalam arc-minutes
//
// Zone thresholds (Odeh 2004):
// - Zone A (Easily Visible): q >= 5.65
// - Zone B (Visible with optical aid): 2.0 <= q < 5.65
// - Zone C (Visible with exceptional visual acuity): -0.014 <= q < 2.0
// - Zone D/E (Not visible): q < -0.014

use crate::map::color::VisibilityCode;
use crate::{GeoLocation, GregorianDate};

/// Konstanta konversi
const DEG2RAD: f64 = std::f64::consts::PI / 180.0;
const RAD2DEG: f64 = 180.0 / std::f64::consts::PI;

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
///
/// Implementasi berdasarkan paper Odeh 2004:
/// - ARCV = acos(cos(ARCL) / cos(DAZ))
/// - ARCL = topocentric elongation (vector angle)
/// - Crescent width = sd_topo * (1.0 - cos(ARCL))
pub fn evaluate_odeh(
    location: &GeoLocation,
    date: &GregorianDate,
    is_evening: bool,
    conjunction_jd: f64,
) -> OdehResult {
    // Hitung sunset/sunrise dan moonset/moonrise untuk cek lag_time
    let jd = crate::calendar::gregorian_to_jd(date);
    let event_hour = if is_evening {
        crate::astronomy::calculate_sunset(location, date)
    } else {
        crate::astronomy::calculate_sunrise(location, date)
    };

    // Hitung moonset/moonrise
    // Untuk tz < -6 (western hemisphere), sore lokal jatuh di hari UT berikutnya.
    // Algoritma VB6 calculate_moonset berpusat pada 0h UT hari d, sehingga untuk tz
    // negatif hasilnya adalah moonset hari LOKAL sebelumnya.
    // Fix: panggil dengan date+1 agar algoritma menemukan moonset yang benar.
    let moon_hour = if is_evening {
        if location.timezone < -6.0 {
            let next_date = GregorianDate {
                year: date.year,
                month: date.month,
                day: date.day + 1.0,
            };
            crate::astronomy::ephemeris_utils::calculate_moonset(location, &next_date)
        } else {
            crate::astronomy::ephemeris_utils::calculate_moonset(location, date)
        }
    } else {
        crate::astronomy::ephemeris_utils::calculate_moonrise(location, date)
    };

    // Hitung lag time
    let lag_time = if is_evening {
        moon_hour - event_hour
    } else {
        event_hour - moon_hour
    };

    // Check for geometric impossibility: moon sets/rises before sun
    // Zone I = after conjunction + lag < 0
    // Zone J = before conjunction + lag < 0
    if lag_time < 0.0 {
        let event_jd = jd + (event_hour - location.timezone) / 24.0;
        let code = if event_jd < conjunction_jd {
            VisibilityCode::J
        } else {
            VisibilityCode::I
        };
        return OdehResult {
            is_visible: false,
            moon_altitude: 0.0,
            sun_altitude: 0.0,
            arcv: 0.0,
            crescent_width: 0.0,
            q_value: -1.0,
            visibility_code: code,
            visibility_type: format!("{:?}", code),
            observation_jd: event_jd,
        };
    }

    // Hitung Best Time (Odeh menggunakan Best Time, bukan Sunset)
    // Best Time = Sunset + 4/9 * LagTime (evening)
    // Best Time = Sunrise - 4/9 * LagTime (morning)
    let best_time_hour = if is_evening {
        event_hour + (lag_time * 4.0 / 9.0)
    } else {
        event_hour - (lag_time * 4.0 / 9.0)
    };
    let best_time_ut = best_time_hour - location.timezone;
    let best_time_jd = jd + (best_time_ut / 24.0);

    // Hitung posisi matahari dan bulan pada Best Time
    let (sun_ra, sun_dec, moon_ra, moon_dec) = calculate_topocentric_radec(location, best_time_jd);
    let (sun_az, sun_alt) = calculate_azimuth_altitude(sun_ra, sun_dec, location, best_time_jd);
    let (moon_az, moon_alt) = calculate_azimuth_altitude(moon_ra, moon_dec, location, best_time_jd);

    // Hitung DAZ (Difference in Azimuth)
    let daz = sun_az - moon_az;

    // Hitung ARCL (Topocentric Elongation) - vector angle antara sun dan moon
    // Ini adalah perbedaan sudut antara vektor posisi matahari dan bulan
    let arcl = calculate_topocentric_elongation(sun_ra, sun_dec, moon_ra, moon_dec);

    // ARCV (Odeh 2004, Exp. Astron. 18:39-64): "the angular difference in altitude
    // between the Sun and the Moon", airless dan toposentrik, pada best time.
    // Dihitung langsung dari tinggi toposentrik (tanpa refraksi), bukan diturunkan
    // dari ARCL dan DAZ.
    let arcv = moon_alt - sun_alt;

    // Hitung semi-diameter bulan (geosentris) pada Best Time
    let moon_distance = crate::astronomy::moon_position(best_time_jd).distance; // dalam km
    let hp_rad = (6378.14 / moon_distance).asin(); // horizontal parallax dalam radian
    let k_odeh = 0.27245;
    let sd_geo_arcmin = hp_rad.to_degrees() * 60.0 * k_odeh; // semi-diameter dalam arc-minutes

    // Topocentric semi-diameter correction (Altitude Dependent)
    // sd_topo = sd * (1 + sin(moon_alt)*sin(HP))
    let sd_topo = sd_geo_arcmin * (1.0 + moon_alt.to_radians().sin() * hp_rad.sin());

    // Hitung crescent width: w = sd_topo * (1.0 - cos(ARCL))
    let crescent_width = sd_topo * (1.0 - arcl.to_radians().cos());

    // Hitung threshold dari crescent width
    let threshold = calculate_odeh_threshold(crescent_width);

    // Hitung q value
    let q = arcv - threshold;

    // Evaluasi visibilitas berdasarkan zona Odeh 2004 (A-D)
    let (code, zona, is_visible) = odeh_zone(q);

    // DEBUG: Log complete Odeh evaluation
    eprintln!(
        "[ODEH DEBUG] ARCL: {:.6}, DAZ: {:.6}, ARCV: {:.6}, Width: {:.6}, Threshold: {:.6}, q: {:.6}, Visibility: {:?}",
        arcl, daz, arcv, crescent_width, threshold, q, code
    );

    OdehResult {
        is_visible,
        moon_altitude: moon_alt,
        sun_altitude: sun_alt,
        arcv,
        crescent_width,
        q_value: q,
        visibility_code: code,
        visibility_type: format!("Odeh {}", zona),
        observation_jd: best_time_jd,
    }
}

/// Hitung threshold untuk Odeh criterion
///
/// Threshold = -0.1018*w³ + 0.7319*w² - 6.3226*w + 7.1651
/// w = crescent width dalam arc-minutes
fn calculate_odeh_threshold(w_arcmin: f64) -> f64 {
    let threshold =
        -0.1018 * w_arcmin.powi(3) + 0.7319 * w_arcmin.powi(2) - 6.3226 * w_arcmin + 7.1651;

    // DEBUG: Log threshold calculation
    eprintln!(
        "[ODEH DEBUG] Crescent width: {:.6} arcmin, Threshold: {:.6}",
        w_arcmin, threshold
    );

    // Tanpa pembatasan (clamp): Odeh (2004) memakai polinom apa adanya.
    threshold
}

/// Hitung topocentric elongation (ARCL) - vector angle antara sun dan moon
fn calculate_topocentric_elongation(sun_ra: f64, sun_dec: f64, moon_ra: f64, moon_dec: f64) -> f64 {
    // Hitung sudut antara dua titik di bola langit menggunakan formula spherical
    let ra1 = sun_ra.to_radians();
    let dec1 = sun_dec.to_radians();
    let ra2 = moon_ra.to_radians();
    let dec2 = moon_dec.to_radians();

    let cos_sep = dec1.sin() * dec2.sin() + dec1.cos() * dec2.cos() * (ra1 - ra2).cos();
    let cos_sep = cos_sep.clamp(-1.0, 1.0);
    cos_sep.acos().to_degrees()
}

/// Hitung topocentric RA/Dec untuk sun dan moon
/// Menggunakan fungsi topocentric yang sama dengan metode Map (odeh_map.rs)
fn calculate_topocentric_radec(location: &GeoLocation, jd: f64) -> (f64, f64, f64, f64) {
    let sun_pos = crate::astronomy::sun_position(jd);
    let moon_pos = crate::astronomy::moon_position(jd);

    // Sun: parallax sangat kecil (~8.8"), cukup konversi ekliptika→ekuatorial
    let sun_distance_km = sun_pos.distance * 149_597_870.7;
    let sun_topo = crate::astronomy::topocentric::moon_topocentric_position(
        location,
        jd,
        sun_pos.right_ascension,
        sun_pos.declination,
        sun_distance_km,
        sun_pos.longitude,
        sun_pos.latitude,
    );

    // Moon: parallax signifikan (~1°), HARUS koreksi toposentris
    let moon_topo = crate::astronomy::topocentric::moon_topocentric_position(
        location,
        jd,
        moon_pos.right_ascension,
        moon_pos.declination,
        moon_pos.distance,
        moon_pos.longitude,
        moon_pos.latitude,
    );

    (sun_topo.ra, sun_topo.dec, moon_topo.ra, moon_topo.dec)
}

/// Hitung azimuth dan altitude dari RA/Dec
/// Menggunakan LST dari modul topocentric (sama seperti Map)
fn calculate_azimuth_altitude(ra: f64, dec: f64, location: &GeoLocation, jd: f64) -> (f64, f64) {
    let lst_hours =
        crate::astronomy::topocentric::local_sidereal_time_hours(location.longitude, jd);
    let lst_deg = lst_hours * 15.0;
    let ha_rad = (lst_deg - ra).to_radians();
    let lat_rad = location.latitude.to_radians();
    let dec_rad = dec.to_radians();

    // Altitude
    let sin_alt = lat_rad.sin() * dec_rad.sin() + lat_rad.cos() * dec_rad.cos() * ha_rad.cos();
    let altitude = sin_alt.asin().to_degrees();

    // Azimuth (same formula as odeh_map.rs)
    let y = -ha_rad.sin();
    let x = dec_rad.tan() * lat_rad.cos() - lat_rad.sin() * ha_rad.cos();
    let mut azimuth = y.atan2(x).to_degrees();
    if azimuth < 0.0 {
        azimuth += 360.0;
    }

    (azimuth, altitude)
}

/// Evaluasi q value untuk menentukan visibilitas (Match Reference Project)
/// - Zone A (Easily Visible): q >= 5.65
/// - Zone C (Optical Aid): 2 <= q < 5.65
/// - Zone E (Not visible with telescope): -0.96 <= q < 2
/// - Zone F (Not visible): q < -0.96
/// Zona Odeh (2004): A V >= 5,65 (mata telanjang); B 2 <= V < 5,65 (alat optik,
/// bisa juga mata telanjang); C -0,96 <= V < 2 (hanya alat optik); D V < -0,96
/// (tidak terlihat walau dengan alat optik).
///
/// Mengembalikan (kode warna, nama zona Odeh, terlihat?). Kode warna memakai skala
/// bersama peta menurut ARTI zona: A->A, B->B, C->D (hanya alat optik), D->F.
pub fn odeh_zone(v: f64) -> (VisibilityCode, &'static str, bool) {
    if v >= 5.65 {
        (VisibilityCode::A, "A", true)
    } else if v >= 2.0 {
        (VisibilityCode::B, "B", true)
    } else if v >= -0.96 {
        (VisibilityCode::D, "C", true)
    } else {
        (VisibilityCode::F, "D", false)
    }
}

fn evaluate_q_value(q: f64) -> (VisibilityCode, bool) {
    let (code, _, visible) = odeh_zone(q);
    (code, visible)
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

#[cfg(test)]
mod odeh_2004_tests {
    use super::*;
    use crate::map::color::VisibilityCode as V;

    #[test]
    fn zona_sesuai_makalah() {
        // Odeh 2004: A V>=5,65; B 2<=V<5,65; C -0,96<=V<2; D V<-0,96.
        assert_eq!(odeh_zone(5.65), (V::A, "A", true));
        assert_eq!(odeh_zone(5.64), (V::B, "B", true));
        assert_eq!(odeh_zone(2.0), (V::B, "B", true));
        assert_eq!(odeh_zone(1.99), (V::D, "C", true)); // C: terlihat dengan alat optik
        assert_eq!(odeh_zone(-0.96), (V::D, "C", true));
        assert_eq!(odeh_zone(-0.97), (V::F, "D", false));
    }

    #[test]
    fn arcv_selisih_langsung_tinggi_toposentrik() {
        let loc = GeoLocation { name: None, latitude: 21.4225, longitude: 39.8262, elevation: 0.0, timezone: 3.0 };
        let date = GregorianDate { year: 2027, month: 2, day: 7.0 };
        let conj = crate::astronomy::conjunction::find_conjunction(&date).jd_utc;
        let r = evaluate_odeh(&loc, &date, true, conj);
        assert!((r.arcv - (r.moon_altitude - r.sun_altitude)).abs() < 1e-9);
    }

    #[test]
    fn kota_sama_dengan_peta() {
        let date = GregorianDate { year: 2027, month: 2, day: 7.0 };
        let cur = crate::astronomy::conjunction::find_conjunction(&date).jd_utc;
        let prev = crate::astronomy::conjunction::find_conjunction_before(&crate::calendar::jd_to_gregorian(cur - 2.0)).jd_utc;
        let next = crate::astronomy::conjunction::find_conjunction_after(&crate::calendar::jd_to_gregorian(cur + 2.0)).jd_utc;
        for (lat, lon) in [(21.5, 39.75), (23.0, 20.0), (5.5, 95.25), (-6.25, 106.75), (10.0, -60.0)] {
            let loc = GeoLocation { name: None, latitude: lat, longitude: lon, elevation: 0.0, timezone: 0.0 };
            let (peta, _, _) = crate::criteria::odeh_map::evaluate_odeh_for_map(&loc, &date, true, prev, next);
            let kota = evaluate_odeh(&loc, &date, true, cur);
            assert_eq!(peta, kota.visibility_code, "lat {} lon {}: V kota {}", lat, lon, kota.q_value);
        }
    }
}
