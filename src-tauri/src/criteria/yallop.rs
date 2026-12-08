// Module untuk kriteria visibilitas Yallop
// Port dari: Yallop Criterion (B.D. Yallop 1997/1998)
//
// Kriteria Yallop menggunakan parameter q yang dihitung dari Arc of Vision (ARCV)
// dan lebar sabit (w) pada "best time" (waktu pengamatan terbaik).
// "Best time" didefinisikan sebagai T = Sunset + (4/9 * LagTime)
//
// Formula: q = (ARCV - (11.8371 - 6.3226*w + 0.7319*w^2 - 0.1018*w^3)) / 10
// w = crescent width dalam arc-minutes
//
// Hasil (berdasarkan q value):
// - q > 0.216: Easily visible (Zone A)
// - -0.014 < q <= 0.216: Visible under perfect conditions (Zone B)
// - -0.160 < q <= -0.014: Visible with optical aid (Zone C)
// - -0.232 < q <= -0.160: Visible with optical aid only (Zone D)
// - -0.293 < q <= -0.232: Not visible with telescope (Zone E)
// - q <= -0.293: Not visible (Zone F)
//
// Additional Status Codes (Parity with reference):
// - G: Sunset occurs before new moon (Evening) or Sunrise after new moon (Morning)
// - I: Moonset before sunset (Evening) or Moonrise after sunrise (Morning)
// - J: Combined G + I

use crate::map::color::VisibilityCode;
use crate::{GeoLocation, GregorianDate};

/// Struktur hasil evaluasi Yallop criterion
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct YallopResult {
    pub is_visible: bool,
    pub moon_altitude: f64,
    pub sun_altitude: f64,
    pub arcv: f64,
    pub crescent_width: f64,
    pub q_value: f64,
    pub visibility_code: VisibilityCode,
    pub visibility_type: String, // String representation for legacy/frontend
    pub observation_jd: f64,
}

/// Evaluasi kriteria Yallop (dioptimasi untuk map generation)
pub fn evaluate_yallop(
    location: &GeoLocation,
    date: &GregorianDate,
    is_evening: bool,
    conj_jd: f64,
) -> YallopResult {
    let jd_cal = crate::calendar::gregorian_to_jd(date);

    // 1. Hitung Sunset/Sunrise & Moonset/Moonrise menggunakan algoritma presisi
    // Untuk tz < -6 (western hemisphere), sore lokal jatuh di hari UT berikutnya.
    // Algoritma VB6 calculate_moonset berpusat pada 0h UT, sehingga untuk tz negatif
    // hasilnya adalah moonset hari lokal sebelumnya. Fix: panggil dengan date+1.
    let (sun_hour, moon_hour) = if is_evening {
        let sunset = crate::astronomy::sun::calculate_sunset(location, date);
        let moonset = if location.timezone < -6.0 {
            let next_date = GregorianDate {
                year: date.year,
                month: date.month,
                day: date.day + 1.0,
            };
            crate::astronomy::ephemeris_utils::calculate_moonset(location, &next_date)
        } else {
            crate::astronomy::ephemeris_utils::calculate_moonset(location, date)
        };
        (sunset, moonset)
    } else {
        let sunrise = crate::astronomy::sun::calculate_sunrise(location, date);
        let moonrise = crate::astronomy::ephemeris_utils::calculate_moonrise(location, date);
        (sunrise, moonrise)
    };

    // 2. Check for geometric impossibility (H)
    if sun_hour > 900.0 || moon_hour > 900.0 || sun_hour.is_nan() || moon_hour.is_nan() {
        return create_empty_result(VisibilityCode::H, 0.0);
    }

    // 3. Hitung Lag Time
    // Evening: Moonset - Sunset. Morning: Sunrise - Moonrise.
    let mut lag_time = if is_evening {
        moon_hour - sun_hour
    } else {
        sun_hour - moon_hour
    };

    // Handle day wrapping for lag time (Hilal must be within 12h of Sun)
    if lag_time < -12.0 {
        lag_time += 24.0;
    } else if lag_time > 12.0 {
        lag_time -= 24.0;
    }

    // 4. Hitung JD Sun Event (Sunset/Sunrise)
    let sun_jd = jd_cal + (sun_hour - location.timezone) / 24.0;

    // 5. Check for geometric impossibility (I, G, J)
    let is_moon_impossible = lag_time < 0.0;
    let is_before_conjunction = if is_evening {
        sun_jd < conj_jd
    } else {
        sun_jd > conj_jd // Morning: Sunrise must be AFTER conjunction for new moon
    };

    if is_moon_impossible && is_before_conjunction {
        return create_empty_result(VisibilityCode::J, sun_jd);
    } else if is_moon_impossible {
        return create_empty_result(VisibilityCode::I, sun_jd);
    } else if is_before_conjunction {
        return create_empty_result(VisibilityCode::G, sun_jd);
    }

    // 6. Hitung Best Time (T = SunEvent +/- 4/9 * LagTime)
    let best_time_local = if is_evening {
        sun_hour + (lag_time * 4.0 / 9.0)
    } else {
        sun_hour - (lag_time * 4.0 / 9.0)
    };

    let best_time_ut = best_time_local - location.timezone;
    let best_time_jd = jd_cal + (best_time_ut / 24.0);

    // 7. Hitung posisi matahari dan bulan pada Best Time
    let sun_geo = crate::astronomy::sun_position(best_time_jd);
    let moon_geo = crate::astronomy::moon_position(best_time_jd);

    // 8. Altitude toposentris (tanpa refraksi) untuk semidiameter toposentrik W'
    let sun_alt = calculate_topocentric_altitude(location, best_time_jd, &sun_geo, true);
    let moon_alt = calculate_topocentric_altitude(location, best_time_jd, &moon_geo, false);

    // 9. ARCV (Yallop 1997 §2): selisih tinggi GEOSENTRIK pusat Matahari dan Bulan,
    // tanpa refraksi. Versi lama memakai selisih toposentrik.
    let arcv = geocentric_altitude(location, best_time_jd, &moon_geo)
        - geocentric_altitude(location, best_time_jd, &sun_geo);

    // 10. Hitung Crescent Width (w) menggunakan elongasi geosentris (ARCL)
    // dan koreksi semi-diameter toposentris yang bergantung pada ketinggian.
    let arcl = calculate_geocentric_separation(&sun_geo, &moon_geo);

    let earth_radius_km = 6378.14;
    let hp_rad = (earth_radius_km / moon_geo.distance).asin();
    let k_yallop = 0.27245;
    let sd_geo_arcmin = hp_rad.to_degrees() * 60.0 * k_yallop;

    // Topocentric semi-diameter correction (Altitude Dependent)
    // sd_topo = sd * (1 + sin(h)*sin(HP))
    let sd_topo = sd_geo_arcmin * (1.0 + moon_alt.to_radians().sin() * hp_rad.sin());
    let w = sd_topo * (1.0 - arcl.to_radians().cos());

    // 11. Hitung q value (Yallop 1997/1998)
    // Constants from Yallop 1998 (match reference project)
    let threshold = 11.8371 - 6.3226 * w + 0.7319 * w.powi(2) - 0.1018 * w.powi(3);
    let q = (arcv - threshold) / 10.0;

    // 12. Tentukan visibilitas dan tipe berdasarkan q value
    let (code, is_visible) = if q > 0.216 {
        (VisibilityCode::A, true)
    } else if q > -0.014 {
        (VisibilityCode::B, true)
    } else if q > -0.160 {
        (VisibilityCode::C, true)
    } else if q > -0.232 {
        (VisibilityCode::D, true)
    } else if q > -0.293 {
        (VisibilityCode::E, false)
    } else {
        (VisibilityCode::F, false)
    };

    YallopResult {
        is_visible,
        moon_altitude: moon_alt,
        sun_altitude: sun_alt,
        arcv,
        crescent_width: w,
        q_value: q,
        visibility_code: code,
        visibility_type: format!("{:?}", code),
        observation_jd: best_time_jd,
    }
}

fn create_empty_result(code: VisibilityCode, jd: f64) -> YallopResult {
    YallopResult {
        is_visible: false,
        moon_altitude: 0.0,
        sun_altitude: 0.0,
        arcv: 0.0,
        crescent_width: 0.0,
        q_value: -1.0,
        visibility_code: code,
        visibility_type: format!("{:?}", code),
        observation_jd: jd,
    }
}

/// Helper: Hitung altitude TOPOSENTRIS (sama seperti yallop_map.rs)
/// Menggunakan moon_topocentric_position untuk koreksi parallax
fn calculate_topocentric_altitude(
    location: &GeoLocation,
    jd: f64,
    pos: &crate::CelestialPosition,
    is_sun: bool,
) -> f64 {
    // Koreksi toposentris (parallax)
    let distance_km = if is_sun {
        pos.distance * 149_597_870.7
    } else {
        pos.distance
    };

    let topo = crate::astronomy::topocentric::moon_topocentric_position(
        location,
        jd,
        pos.right_ascension,
        pos.declination,
        distance_km,
        pos.longitude,
        pos.latitude,
    );

    // Hitung altitude dari topocentric RA/Dec
    let lst_hours =
        crate::astronomy::topocentric::local_sidereal_time_hours(location.longitude, jd);
    let lst_deg = lst_hours * 15.0;
    let ha_rad = (lst_deg - topo.ra).to_radians();
    let lat_rad = location.latitude.to_radians();
    let dec_rad = topo.dec.to_radians();

    let sin_alt = lat_rad.sin() * dec_rad.sin() + lat_rad.cos() * dec_rad.cos() * ha_rad.cos();
    sin_alt.asin().to_degrees()
}

/// Tinggi geosentrik tanpa refraksi dari RA/Dec geosentrik.
fn geocentric_altitude(location: &GeoLocation, jd: f64, pos: &crate::CelestialPosition) -> f64 {
    let lst_deg =
        crate::astronomy::topocentric::local_sidereal_time_hours(location.longitude, jd) * 15.0;
    let ha_rad = (lst_deg - pos.right_ascension).to_radians();
    let lat_rad = location.latitude.to_radians();
    let dec_rad = pos.declination.to_radians();
    (lat_rad.sin() * dec_rad.sin() + lat_rad.cos() * dec_rad.cos() * ha_rad.cos())
        .asin()
        .to_degrees()
}

/// Helper: Hitung separasi sudut GEOSENTRIS (ARCL)
fn calculate_geocentric_separation(
    p1: &crate::CelestialPosition,
    p2: &crate::CelestialPosition,
) -> f64 {
    let ra1 = p1.right_ascension.to_radians();
    let dec1 = p1.declination.to_radians();
    let ra2 = p2.right_ascension.to_radians();
    let dec2 = p2.declination.to_radians();

    let cos_sep = dec1.sin() * dec2.sin() + dec1.cos() * dec2.cos() * (ra1 - ra2).cos();
    cos_sep.clamp(-1.0, 1.0).acos().to_degrees()
}
