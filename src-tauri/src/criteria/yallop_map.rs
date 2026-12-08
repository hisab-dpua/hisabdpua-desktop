// Module untuk kriteria visibilitas Yallop khusus untuk Map Generation
// Implementasi ini dibuat untuk memiliki 100% STRIK PARITY dengan referensi
// (studi kasus: tauri reference project menggunakan astronomy-engine)

use crate::map::color::VisibilityCode;
use crate::{CelestialPosition, GeoLocation, GregorianDate};

/// Struktur hasil evaluasi Yallop untuk Map Generation dengan detail lengkap
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct YallopMapResult {
    pub is_visible: bool,
    pub visibility_code: VisibilityCode,
    pub visibility_type: String,
    pub observation_jd: f64,
    pub best_time_jd: f64,
    pub lag_time_hours: f64,
    pub moon_altitude_at_sunset: f64,
    pub moon_altitude_at_best: f64,
    pub sun_altitude_at_best: f64,
    pub arcl: f64,
    pub arcv: f64,
    pub crescent_width: f64,
    pub q_value: f64,
}

impl Default for YallopMapResult {
    fn default() -> Self {
        Self {
            is_visible: false,
            visibility_code: VisibilityCode::F,
            visibility_type: "F".to_string(),
            observation_jd: 0.0,
            best_time_jd: 0.0,
            lag_time_hours: 0.0,
            moon_altitude_at_sunset: 0.0,
            moon_altitude_at_best: 0.0,
            sun_altitude_at_best: 0.0,
            arcl: 0.0,
            arcv: 0.0,
            crescent_width: 0.0,
            q_value: 0.0,
        }
    }
}

/// Evaluate Yallop criteria for map generation with strict reference parity and detailed results
pub fn evaluate_yallop_for_map_detailed(
    location: &GeoLocation,
    date: &GregorianDate,
    is_evening: bool,
    conj_jd_prev: f64,
    conj_jd_next: f64,
) -> YallopMapResult {
    // 1. Base Time: Noon UT on the selected date (Matches reference exactly)
    let base_jd = crate::calendar::gregorian_to_jd(date) + 0.5;

    // 2. Search start point: noon adjusted by longitude
    let search_start = base_jd - location.longitude / 360.0;

    // 3. Find Sunset and Moonset (or Rise) after search_start
    let sun_target_alt = -0.8333;
    let moon_target_alt = 0.125;

    let sun_event_jd =
        match find_next_event(location, search_start, is_evening, true, sun_target_alt) {
            Some(jd) => jd,
            None => return YallopMapResult::default(),
        };

    let moon_event_jd =
        match find_next_event(location, search_start, is_evening, false, moon_target_alt) {
            Some(jd) => jd,
            None => return YallopMapResult::default(),
        };

    // 4. Calculate Lag Time (UT difference)
    let lag_time = (moon_event_jd - sun_event_jd) * if is_evening { 1.0 } else { -1.0 };

    // 5. Best Time (4/9 of lag time after sunset)
    let best_time_jd = if lag_time < 0.0 {
        sun_event_jd
    } else {
        sun_event_jd + (lag_time * 4.0 / 9.0) * if is_evening { 1.0 } else { -1.0 }
    };

    // 6. Check for negative conditions (I, G, J)
    let new_moon_nearest =
        if (sun_event_jd - conj_jd_prev).abs() <= (conj_jd_next - sun_event_jd).abs() {
            conj_jd_prev
        } else {
            conj_jd_next
        };

    let before_new_moon =
        (sun_event_jd - new_moon_nearest) * if is_evening { 1.0 } else { -1.0 } < 0.0;

    let moon_alt_at_sunset = if sun_event_jd > 0.0 {
        let moon_at_sunset = crate::astronomy::moon_position(sun_event_jd);
        calculate_altitude(location, sun_event_jd, &moon_at_sunset, true, false)
    } else {
        0.0
    };

    // Handle negative conditions
    let code = if lag_time < 0.0 && before_new_moon {
        VisibilityCode::J
    } else if lag_time < 0.0 {
        VisibilityCode::I
    } else if before_new_moon {
        VisibilityCode::G
    } else {
        VisibilityCode::F
    };

    if code != VisibilityCode::F {
        return YallopMapResult {
            is_visible: false,
            visibility_code: code,
            visibility_type: format!("{:?}", code),
            observation_jd: sun_event_jd,
            best_time_jd,
            lag_time_hours: lag_time * 24.0,
            moon_altitude_at_sunset: moon_alt_at_sunset,
            moon_altitude_at_best: 0.0,
            sun_altitude_at_best: 0.0,
            arcl: 0.0,
            arcv: 0.0,
            crescent_width: 0.0,
            q_value: -1.0,
        };
    }

    // 7. Calculate Yallop Parameters at Best Time
    let sun_best = crate::astronomy::sun_position(best_time_jd);
    let moon_best = crate::astronomy::moon_position(best_time_jd);

    // ARCV (Yallop 1997 §2): selisih tinggi GEOSENTRIK pusat Matahari dan Bulan,
    // tanpa refraksi. Tinggi toposentrik tanpa refraksi hanya untuk semidiameter W'.
    let sun_alt_geo = airless_altitude(location, best_time_jd, &sun_best, false, true);
    let moon_alt_geo = airless_altitude(location, best_time_jd, &moon_best, false, false);
    let arcv = moon_alt_geo - sun_alt_geo;
    let moon_alt_topo = airless_altitude(location, best_time_jd, &moon_best, true, false);

    // ELONGATION (arcl): Is geocentric separation
    let arcl = calculate_geocentric_separation(&sun_best, &moon_best);

    // Semi-diameter (sd) and HP
    let earth_radius_km = 6378.14;
    let hp_rad = (earth_radius_km / moon_best.distance).asin();
    let k_yallop = 0.27245;
    let sd_arcmin = hp_rad.to_degrees() * 60.0 * k_yallop;

    let sd_topo = sd_arcmin * (1.0 + moon_alt_topo.to_radians().sin() * hp_rad.sin());
    let w_topo = sd_topo * (1.0 - arcl.to_radians().cos());

    // 8. Calculate Yallop Q-value
    let q_value = (arcv
        - (11.8371 - 6.3226 * w_topo + 0.7319 * w_topo.powi(2) - 0.1018 * w_topo.powi(3)))
        / 10.0;

    // 9. Determine visibility code (Thresholds from reference)
    let visibility_code = if q_value > 0.216 {
        VisibilityCode::A
    } else if q_value > -0.014 {
        VisibilityCode::B
    } else if q_value > -0.160 {
        VisibilityCode::C
    } else if q_value > -0.232 {
        VisibilityCode::D
    } else if q_value > -0.293 {
        VisibilityCode::E
    } else {
        VisibilityCode::F
    };

    let is_visible = matches!(visibility_code, VisibilityCode::A | VisibilityCode::B | VisibilityCode::C | VisibilityCode::D);

    YallopMapResult {
        is_visible,
        visibility_code,
        visibility_type: format!("{:?}", visibility_code),
        observation_jd: sun_event_jd,
        best_time_jd,
        lag_time_hours: lag_time * 24.0,
        moon_altitude_at_sunset: moon_alt_at_sunset,
        moon_altitude_at_best: moon_alt_geo,
        sun_altitude_at_best: sun_alt_geo,
        arcl,
        arcv,
        crescent_width: w_topo,
        q_value,
    }
}

/// Evaluate Yallop criteria for map generation with strict reference parity
pub fn evaluate_yallop_for_map(
    location: &GeoLocation,
    date: &GregorianDate,
    is_evening: bool,
    conj_jd_prev: f64,
    conj_jd_next: f64,
) -> (VisibilityCode, f64, f64) {
    // 1. Base Time: Noon UT on the selected date (Matches reference exactly)
    let base_jd = crate::calendar::gregorian_to_jd(date) + 0.5;

    // 2. Search start point: noon adjusted by longitude
    let search_start = base_jd - location.longitude / 360.0;

    // 3. Find Sunset and Moonset (or Rise) after search_start
    // Reference check: SearchRiseSet (standard) uses apparent altitude
    // Sun: -0.8333° (Upper limb radius + refraction)
    // Moon: +0.125° (Parallax - Refraction - Radius) - approximate average
    let sun_target_alt = -0.8333;
    let moon_target_alt = 0.125;

    let sun_event_jd =
        match find_next_event(location, search_start, is_evening, true, sun_target_alt) {
            Some(jd) => jd,
            None => return (VisibilityCode::H, search_start, 0.0),
        };

    let moon_event_jd =
        match find_next_event(location, search_start, is_evening, false, moon_target_alt) {
            Some(jd) => jd,
            None => return (VisibilityCode::H, search_start, 0.0),
        };

    // 4. Calculate Lag Time (UT difference)
    let lag_time = (moon_event_jd - sun_event_jd) * if is_evening { 1.0 } else { -1.0 };

    // 5. Best Time (4/9 of lag time after sunset)
    let best_time_jd = if lag_time < 0.0 {
        sun_event_jd
    } else {
        sun_event_jd + (lag_time * 4.0 / 9.0) * if is_evening { 1.0 } else { -1.0 }
    };

    // 6. Check for negative conditions (I, G, J)
    // Find nearest new moon using pre-calculated values
    let new_moon_nearest =
        if (sun_event_jd - conj_jd_prev).abs() <= (conj_jd_next - sun_event_jd).abs() {
            conj_jd_prev
        } else {
            conj_jd_next
        };

    let before_new_moon =
        (sun_event_jd - new_moon_nearest) * if is_evening { 1.0 } else { -1.0 } < 0.0;

    let moon_alt_at_sunset = if sun_event_jd > 0.0 {
        let moon_at_sunset = crate::astronomy::moon_position(sun_event_jd);
        calculate_altitude(location, sun_event_jd, &moon_at_sunset, true, false)
    } else {
        0.0
    };

    if lag_time < 0.0 && before_new_moon {
        return (VisibilityCode::J, sun_event_jd, moon_alt_at_sunset);
    }
    if lag_time < 0.0 {
        return (VisibilityCode::I, sun_event_jd, moon_alt_at_sunset);
    }
    if before_new_moon {
        return (VisibilityCode::G, sun_event_jd, moon_alt_at_sunset);
    }

    // 7. Calculate Yallop Parameters at Best Time
    let sun_best = crate::astronomy::sun_position(best_time_jd);
    let moon_best = crate::astronomy::moon_position(best_time_jd);

    // ARCV (Yallop 1997 §2): "the geocentric difference in altitude between the
    // centre of the Sun and the centre of the Moon ..., ignoring the effects of
    // refraction" (sama dengan proyek rujukan: GeoVector + REFRACTION_NONE).
    // Versi lama memakai tinggi toposentrik + refraksi sehingga zona bergeser
    // ~20° ke barat dari peta R.H. van Gent.
    let sun_alt_geo = airless_altitude(location, best_time_jd, &sun_best, false, true);
    let moon_alt_geo = airless_altitude(location, best_time_jd, &moon_best, false, false);
    let arcv = moon_alt_geo - sun_alt_geo;
    // Tinggi Bulan toposentrik tanpa refraksi, untuk semidiameter toposentrik W'.
    let moon_alt_topo = airless_altitude(location, best_time_jd, &moon_best, true, false);

    // ELONGATION (arcl): Is geocentric separation
    let arcl = calculate_geocentric_separation(&sun_best, &moon_best);

    // Semi-diameter (sd) and HP
    let earth_radius_km = 6378.14;
    let hp_rad = (earth_radius_km / moon_best.distance).asin();
    let k_yallop = 0.27245;
    let sd_arcmin = hp_rad.to_degrees() * 60.0 * k_yallop;

    // Topocentric altitude for Moon (already calculated for ARCV? Yes, moon_alt_topo)
    // sd_topo = sd * (1 + sin(h')*sin(HP)) -> uses topocentric altitude h'
    let sd_topo = sd_arcmin * (1.0 + moon_alt_topo.to_radians().sin() * hp_rad.sin());

    // Topocentric width (w_topo)
    let w_topo = sd_topo * (1.0 - arcl.to_radians().cos());

    // 8. Calculate Yallop Q-value
    // Formula from reference line 265
    let value = (arcv
        - (11.8371 - 6.3226 * w_topo + 0.7319 * w_topo.powi(2) - 0.1018 * w_topo.powi(3)))
        / 10.0;

    // 9. Determine visibility code (Thresholds from reference line 270-282)
    let result = if value > 0.216 {
        VisibilityCode::A
    } else if value > -0.014 {
        VisibilityCode::B
    } else if value > -0.160 {
        VisibilityCode::C
    } else if value > -0.232 {
        VisibilityCode::D
    } else if value > -0.293 {
        VisibilityCode::E
    } else {
        VisibilityCode::F
    };

    (result, sun_event_jd, moon_alt_at_sunset)
}

/// Find next rise/set event after jd using systematic search + linear refinement
/// Find next rise/set event using iterative convergence (fast)
fn find_next_event(
    location: &GeoLocation,
    start_jd: f64,
    is_evening: bool,
    is_sun: bool,
    target_alt: f64,
) -> Option<f64> {
    // Initial guess: Start at the adjusted noon time
    let mut t = start_jd;

    // For sunset/moonset (is_evening), we want the event roughly 6 hours after noon (0.25 day)
    // For sunrise/moonrise, roughly 6 hours before (but here we search forward from noon-based start)
    // A better initial guess helps convergence.
    if is_evening {
        t += 0.25; // Guess ~18:00 local time
    } else {
        t += 0.75; // Guess ~06:00 next day (if start is noon) or just use start_jd
    }

    // Iterative improvement (Newton-Raphson like)
    for _ in 0..10 {
        let pos = if is_sun {
            crate::astronomy::sun_position(t)
        } else {
            crate::astronomy::moon_position(t)
        };

        let (ra, dec) = (pos.right_ascension, pos.declination);
        // Calculate Hour Angle for target altitude
        // cos(H) = (sin(alt) - sin(lat)sin(dec)) / (cos(lat)cos(dec))
        let lat_rad = location.latitude.to_radians();
        let dec_rad = dec.to_radians();
        let alt_rad = target_alt.to_radians();

        let cos_h =
            (alt_rad.sin() - lat_rad.sin() * dec_rad.sin()) / (lat_rad.cos() * dec_rad.cos());

        if cos_h.abs() > 1.0 {
            // Object never reaches target altitude (circumpolar or never rises)
            // Fallback to linear scan or return None?
            // specific to Yallop map context, usually implies extreme latitude behavior
            return None;
        }

        // Calculate H in degrees
        let h_deg = cos_h.acos().to_degrees();

        // Map H to time offset
        // Setting (West): LST = RA + H -> H is positive
        // Rising (East): LST = RA - H -> H is negative
        let h_target = if is_evening { h_deg } else { -h_deg };

        // Current Local Sidereal Time
        let lst =
            crate::astronomy::topocentric::local_sidereal_time_hours(location.longitude, t) * 15.0;
        // Current Hour Angle
        let mut ha = lst - ra;
        while ha > 180.0 {
            ha -= 360.0;
        }
        while ha < -180.0 {
            ha += 360.0;
        }

        // Time correction (days) = (Target HA - Current HA) / 360.0 * 0.9972...
        // Factor 1.0 is roughly correct for sun, slightly different for moon but convergence handles it.
        let mut dt = (h_target - ha) / 360.0;

        // Normalize dt to nearest day window if needed, but usually we want the small step
        while dt > 0.5 {
            dt -= 1.0;
        }
        while dt < -0.5 {
            dt += 1.0;
        }

        t += dt;

        if dt.abs() < (1.0 / 86400.0) {
            // Converged to within 1 second
            return Some(t);
        }
    }

    // Final check if converged result is valid
    Some(t)
}

/// Tinggi tanpa refraksi: geosentrik, atau toposentrik bila `use_topocentric`.
fn airless_altitude(
    location: &GeoLocation,
    jd: f64,
    pos: &CelestialPosition,
    use_topocentric: bool,
    is_sun: bool,
) -> f64 {
    let (ra, dec) = if use_topocentric {
        let distance_km = if is_sun { pos.distance * 149_597_870.7 } else { pos.distance };
        let topo = crate::astronomy::topocentric::moon_topocentric_position(
            location,
            jd,
            pos.right_ascension,
            pos.declination,
            distance_km,
            pos.longitude,
            pos.latitude,
        );
        (topo.ra, topo.dec)
    } else {
        (pos.right_ascension, pos.declination)
    };
    let lst_deg =
        crate::astronomy::topocentric::local_sidereal_time_hours(location.longitude, jd) * 15.0;
    let ha_rad = (lst_deg - ra).to_radians();
    let lat_rad = location.latitude.to_radians();
    let dec_rad = dec.to_radians();
    (lat_rad.sin() * dec_rad.sin() + lat_rad.cos() * dec_rad.cos() * ha_rad.cos())
        .asin()
        .to_degrees()
}

fn calculate_altitude(
    location: &GeoLocation,
    jd: f64,
    pos: &CelestialPosition,
    use_topocentric: bool,
    is_sun: bool,
) -> f64 {
    let (ra, dec) = if use_topocentric {
        // Port parallax of Meeus Ch 40 (similar to astronomy-engine)
        // If Sun, distance is AU, convert to km for parallax calculation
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
        (topo.ra, topo.dec)
    } else {
        (pos.right_ascension, pos.declination)
    };

    let lst_hours =
        crate::astronomy::topocentric::local_sidereal_time_hours(location.longitude, jd);
    let lst_deg = lst_hours * 15.0;
    let ha_rad = (lst_deg - ra).to_radians();
    let lat_rad = location.latitude.to_radians();
    let dec_rad = dec.to_radians();

    let sin_alt = lat_rad.sin() * dec_rad.sin() + lat_rad.cos() * dec_rad.cos() * ha_rad.cos();
    let h_true = sin_alt.asin().to_degrees();

    // Apparent Altitude (with refraction)
    if h_true > -5.0 {
        let r = 1.02 / (h_true + 10.3 / (h_true + 5.11)).to_radians().tan();
        h_true + r / 60.0
    } else {
        h_true
    }
}

fn calculate_geocentric_separation(p1: &CelestialPosition, p2: &CelestialPosition) -> f64 {
    let ra1 = p1.right_ascension.to_radians();
    let dec1 = p1.declination.to_radians();
    let ra2 = p2.right_ascension.to_radians();
    let dec2 = p2.declination.to_radians();

    let cos_sep = dec1.sin() * dec2.sin() + dec1.cos() * dec2.cos() * (ra1 - ra2).cos();
    cos_sep.clamp(-1.0, 1.0).acos().to_degrees()
}

#[cfg(test)]
mod yallop_van_gent_tests {
    use super::*;
    use crate::map::color::VisibilityCode as V;

    fn konjungsi(date: &GregorianDate) -> (f64, f64) {
        // Sama dengan map/generator.rs.
        let cur = crate::astronomy::conjunction::find_conjunction(date).jd_utc;
        let prev = crate::astronomy::conjunction::find_conjunction_before(
            &crate::calendar::jd_to_gregorian(cur - 2.0),
        )
        .jd_utc;
        let next = crate::astronomy::conjunction::find_conjunction_after(
            &crate::calendar::jd_to_gregorian(cur + 2.0),
        )
        .jd_utc;
        (prev, next)
    }

    #[test]
    fn first_visibility_7_feb_2027_dekat_van_gent() {
        // R.H. van Gent, "First visibility lunar crescent for Ramadan 1448 AH"
        // (berbasis Yallop 1997), sore 7 Februari 2027: bujur titik awal tiap zona.
        let van_gent = [(V::A, 4.96), (V::B, 61.16), (V::C, 97.91), (V::D, 116.38), (V::E, 132.22)];
        let urut = [V::A, V::B, V::C, V::D, V::E];
        let date = GregorianDate { year: 2027, month: 2, day: 7.0 };
        let (prev, next) = konjungsi(&date);
        let mut best: Vec<Option<(f64, f64)>> = vec![None; 5]; // (jd ghurub, bujur)
        let mut lat = 15.0;
        while lat <= 30.0 {
            let mut lon = -180.0;
            while lon < 180.0 {
                let loc = GeoLocation { name: None, latitude: lat, longitude: lon, elevation: 0.0, timezone: 0.0 };
                let (code, jd, _) = evaluate_yallop_for_map(&loc, &date, true, prev, next);
                if let Some(k) = urut.iter().position(|c| *c == code) {
                    for i in k..5 {
                        if best[i].map_or(true, |b| jd < b.0) {
                            best[i] = Some((jd, lon));
                        }
                    }
                }
                lon += 0.25;
            }
            lat += 0.25;
        }
        for (i, (zona, bujur_vg)) in van_gent.iter().enumerate() {
            let (_, bujur) = best[i].expect("zona tidak ditemukan");
            assert!((bujur - bujur_vg).abs() < 3.0, "zona {:?}: {} vs van Gent {}", zona, bujur, bujur_vg);
        }
    }

    #[test]
    fn kota_sama_dengan_peta() {
        // Titik jauh dari batas zona (di batas, selisih q kecil akibat algoritma
        // terbenam Bulan yang berbeda bisa membalik huruf zona).
        let date = GregorianDate { year: 2027, month: 2, day: 7.0 };
        let (prev, next) = konjungsi(&date);
        for (lat, lon) in [(21.5, 39.75), (23.0, 20.0), (22.5, 85.0), (5.5, 95.25), (-6.25, 106.75)] {
            let loc = GeoLocation { name: None, latitude: lat, longitude: lon, elevation: 0.0, timezone: 0.0 };
            let (peta, _, _) = evaluate_yallop_for_map(&loc, &date, true, prev, next);
            let conj = crate::astronomy::conjunction::find_conjunction(&date).jd_utc;
            let kota = crate::criteria::yallop::evaluate_yallop(&loc, &date, true, conj);
            assert_eq!(peta, kota.visibility_code, "lat {} lon {}: q kota {}", lat, lon, kota.q_value);
        }
    }
}
