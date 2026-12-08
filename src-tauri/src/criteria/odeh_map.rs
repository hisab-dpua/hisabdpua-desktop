// Module untuk kriteria visibilitas Odeh khusus untuk Map Generation
// Implementasi ini dibuat untuk memiliki 100% PARITY dengan referensi visibility.cc
// Dihitung pada waktu Best Time (Sunset + 4/9 Lag)

use crate::map::color::VisibilityCode;
use crate::{CelestialPosition, GeoLocation, GregorianDate};

/// Struktur hasil evaluasi Odeh untuk Map Generation dengan detail lengkap
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct OdehMapResult {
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
    pub daz: f64,
    pub crescent_width: f64,
    pub v_value: f64,
}

impl Default for OdehMapResult {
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
            daz: 0.0,
            crescent_width: 0.0,
            v_value: 0.0,
        }
    }
}

/// Evaluate Odeh criteria for map generation with detailed results
pub fn evaluate_odeh_for_map_detailed(
    location: &GeoLocation,
    date: &GregorianDate,
    is_evening: bool,
    conj_jd_prev: f64,
    conj_jd_next: f64,
) -> OdehMapResult {
    // 1. Base Time: Noon UT on the selected date
    let base_jd = crate::calendar::gregorian_to_jd(date) + 0.5;

    // 2. Search start point: noon adjusted by longitude
    let search_start = base_jd - location.longitude / 360.0;

    // 3. Find Sunset and Moonset
    let sun_target_alt = -0.8333;
    let moon_target_alt = 0.125;

    let sun_event_jd =
        match find_next_event(location, search_start, is_evening, true, sun_target_alt) {
            Some(jd) => jd,
            None => return OdehMapResult::default(),
        };

    let moon_event_jd =
        match find_next_event(location, search_start, is_evening, false, moon_target_alt) {
            Some(jd) => jd,
            None => return OdehMapResult::default(),
        };

    // 4. Calculate Lag Time (UT difference)
    let lag_time = (moon_event_jd - sun_event_jd) * if is_evening { 1.0 } else { -1.0 };

    // 5. Best Time (4/9 of lag time after sunset)
    let best_time_jd = if lag_time <= 0.0 {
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
        calculate_altitude(location, sun_event_jd, &moon_at_sunset)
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
        return OdehMapResult {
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
            daz: 0.0,
            crescent_width: 0.0,
            v_value: -1.0,
        };
    }

    // 7. Calculate Odeh Parameters at Best Time
    let sun_best = crate::astronomy::sun_position(best_time_jd);
    let moon_best = crate::astronomy::moon_position(best_time_jd);

    let sun_topo = calculate_topocentric_pos(location, best_time_jd, &sun_best, true);
    let moon_topo = calculate_topocentric_pos(location, best_time_jd, &moon_best, false);

    let arcl_topo = calculate_angular_separation(&sun_topo, &moon_topo);

    let sun_az = calculate_azimuth(location, best_time_jd, &sun_topo);
    let moon_az = calculate_azimuth(location, best_time_jd, &moon_topo);
    let daz = (sun_az - moon_az).abs();

    // ARCV (Odeh 2004): selisih tinggi toposentrik Matahari-Bulan, airless (tanpa
    // refraksi), pada best time; dihitung langsung, bukan dari ARCL dan DAZ.
    let arcv = airless_altitude(location, best_time_jd, &moon_topo)
        - airless_altitude(location, best_time_jd, &sun_topo);

    let earth_radius_km = 6378.14;
    let hp_rad = (earth_radius_km / moon_best.distance).asin();
    let k_yallop = 0.27245;
    let sd_arcmin = hp_rad.to_degrees() * 60.0 * k_yallop;

    let moon_alt_topo = airless_altitude(location, best_time_jd, &moon_topo);
    let sd_topo = sd_arcmin * (1.0 + moon_alt_topo.to_radians().sin() * hp_rad.sin());
    let w_topo = sd_topo * (1.0 - arcl_topo.to_radians().cos());

    let v_value =
        arcv - (7.1651 - 6.3226 * w_topo + 0.7319 * w_topo.powi(2) - 0.1018 * w_topo.powi(3));

    let sun_alt_topo = airless_altitude(location, best_time_jd, &sun_topo);

    let (visibility_code, zona, is_visible) = crate::criteria::odeh::odeh_zone(v_value);

    OdehMapResult {
        is_visible,
        visibility_code,
        visibility_type: format!("Odeh {}", zona),
        observation_jd: sun_event_jd,
        best_time_jd,
        lag_time_hours: lag_time * 24.0,
        moon_altitude_at_sunset: moon_alt_at_sunset,
        moon_altitude_at_best: moon_alt_topo,
        sun_altitude_at_best: sun_alt_topo,
        arcl: arcl_topo,
        arcv,
        daz,
        crescent_width: w_topo,
        v_value,
    }
}

/// Evaluate Odeh criteria for map generation
pub fn evaluate_odeh_for_map(
    location: &GeoLocation,
    date: &GregorianDate,
    is_evening: bool,
    conj_jd_prev: f64,
    conj_jd_next: f64,
) -> (VisibilityCode, f64, f64) {
    // 1. Base Time: Noon UT on the selected date
    let base_jd = crate::calendar::gregorian_to_jd(date) + 0.5;

    // 2. Search start point: noon adjusted by longitude
    let search_start = base_jd - location.longitude / 360.0;

    // 3. Find Sunset and Moonset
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
    let best_time_jd = if lag_time <= 0.0 {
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
        calculate_altitude(location, sun_event_jd, &moon_at_sunset)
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

    // 7. Calculate Odeh Parameters at Best Time
    let sun_best = crate::astronomy::sun_position(best_time_jd);
    let moon_best = crate::astronomy::moon_position(best_time_jd);

    // Topocentric positions for DAZ and ARCL
    let sun_topo = calculate_topocentric_pos(location, best_time_jd, &sun_best, true);
    let moon_topo = calculate_topocentric_pos(location, best_time_jd, &moon_best, false);

    // ARCL: Topocentric Elongation (Angle between topocentric vectors)
    let arcl_topo = calculate_angular_separation(&sun_topo, &moon_topo);

    // DAZ: Azimuth difference
    let sun_az = calculate_azimuth(location, best_time_jd, &sun_topo);
    let moon_az = calculate_azimuth(location, best_time_jd, &moon_topo);
    let daz = (sun_az - moon_az).abs();

    // ARCV (Odeh 2004): selisih tinggi toposentrik Matahari-Bulan, airless (tanpa
    // refraksi), pada best time; dihitung langsung, bukan dari ARCL dan DAZ.
    let arcv = airless_altitude(location, best_time_jd, &moon_topo)
        - airless_altitude(location, best_time_jd, &sun_topo);

    // Semi-diameter and topocentric width
    let earth_radius_km = 6378.14;
    let hp_rad = (earth_radius_km / moon_best.distance).asin();
    let k_yallop = 0.27245;
    let sd_arcmin = hp_rad.to_degrees() * 60.0 * k_yallop;

    let moon_alt_topo = airless_altitude(location, best_time_jd, &moon_topo);
    let sd_topo = sd_arcmin * (1.0 + moon_alt_topo.to_radians().sin() * hp_rad.sin());
    let w_topo = sd_topo * (1.0 - arcl_topo.to_radians().cos());

    // 8. Calculate Odeh V-value
    // Formula: V = ARCV - (7.1651 - 6.3226 * W_topo + 0.7319 * W_topo^2 - 0.1018 * W_topo^3)
    let v_value =
        arcv - (7.1651 - 6.3226 * w_topo + 0.7319 * w_topo.powi(2) - 0.1018 * w_topo.powi(3));

    // 9. Zona Odeh 2004 (lihat criteria::odeh::odeh_zone)
    let (result, _, _) = crate::criteria::odeh::odeh_zone(v_value);

    (result, sun_event_jd, moon_alt_at_sunset)
}

// --- Helper Functions ---

fn find_next_event(
    location: &GeoLocation,
    start_jd: f64,
    is_evening: bool,
    is_sun: bool,
    target_alt: f64,
) -> Option<f64> {
    let mut t = start_jd;
    if is_evening {
        t += 0.25;
    } else {
        t += 0.75;
    }

    for _ in 0..10 {
        let pos = if is_sun {
            crate::astronomy::sun_position(t)
        } else {
            crate::astronomy::moon_position(t)
        };
        let ra = pos.right_ascension;
        let dec = pos.declination;
        let lat_rad = location.latitude.to_radians();
        let dec_rad = dec.to_radians();
        let alt_rad = target_alt.to_radians();

        let cos_h =
            (alt_rad.sin() - lat_rad.sin() * dec_rad.sin()) / (lat_rad.cos() * dec_rad.cos());
        if cos_h.abs() > 1.0 {
            return None;
        }

        let h_deg = cos_h.acos().to_degrees();
        let h_target = if is_evening { h_deg } else { -h_deg };

        let lst =
            crate::astronomy::topocentric::local_sidereal_time_hours(location.longitude, t) * 15.0;
        let mut ha = lst - ra;
        while ha > 180.0 {
            ha -= 360.0;
        }
        while ha < -180.0 {
            ha += 360.0;
        }

        let mut dt = (h_target - ha) / 360.0;
        while dt > 0.5 {
            dt -= 1.0;
        }
        while dt < -0.5 {
            dt += 1.0;
        }

        t += dt;
        if dt.abs() < (1.0 / 86400.0) {
            return Some(t);
        }
    }
    Some(t)
}

fn calculate_topocentric_pos(
    location: &GeoLocation,
    jd: f64,
    pos: &CelestialPosition,
    is_sun: bool,
) -> CelestialPosition {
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

    CelestialPosition {
        longitude: topo.longitude,
        latitude: topo.latitude,
        right_ascension: topo.ra,
        declination: topo.dec,
        distance: topo.distance,
    }
}

fn calculate_angular_separation(p1: &CelestialPosition, p2: &CelestialPosition) -> f64 {
    let ra1 = p1.right_ascension.to_radians();
    let dec1 = p1.declination.to_radians();
    let ra2 = p2.right_ascension.to_radians();
    let dec2 = p2.declination.to_radians();

    let cos_sep = dec1.sin() * dec2.sin() + dec1.cos() * dec2.cos() * (ra1 - ra2).cos();
    cos_sep.clamp(-1.0, 1.0).acos().to_degrees()
}

fn calculate_azimuth(location: &GeoLocation, jd: f64, pos: &CelestialPosition) -> f64 {
    let lst_hours =
        crate::astronomy::topocentric::local_sidereal_time_hours(location.longitude, jd);
    let lst_deg = lst_hours * 15.0;
    let ha_rad = (lst_deg - pos.right_ascension).to_radians();
    let lat_rad = location.latitude.to_radians();
    let dec_rad = pos.declination.to_radians();

    let y = -ha_rad.sin();
    let x = lat_rad.cos() * dec_rad.tan() - lat_rad.sin() * ha_rad.cos();
    let az_rad = y.atan2(x);
    let mut az_deg = az_rad.to_degrees();
    if az_deg < 0.0 {
        az_deg += 360.0;
    }
    az_deg
}

/// Tinggi tanpa refraksi dari RA/Dec yang diberikan.
fn airless_altitude(location: &GeoLocation, jd: f64, pos: &CelestialPosition) -> f64 {
    let lst_deg =
        crate::astronomy::topocentric::local_sidereal_time_hours(location.longitude, jd) * 15.0;
    let ha_rad = (lst_deg - pos.right_ascension).to_radians();
    let lat_rad = location.latitude.to_radians();
    let dec_rad = pos.declination.to_radians();
    (lat_rad.sin() * dec_rad.sin() + lat_rad.cos() * dec_rad.cos() * ha_rad.cos())
        .asin()
        .to_degrees()
}

fn calculate_altitude(location: &GeoLocation, jd: f64, pos: &CelestialPosition) -> f64 {
    let lst_hours =
        crate::astronomy::topocentric::local_sidereal_time_hours(location.longitude, jd);
    let lst_deg = lst_hours * 15.0;
    let ha_rad = (lst_deg - pos.right_ascension).to_radians();
    let lat_rad = location.latitude.to_radians();
    let dec_rad = pos.declination.to_radians();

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
