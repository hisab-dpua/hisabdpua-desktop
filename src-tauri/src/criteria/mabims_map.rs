// Module untuk kriteria visibilitas MABIMS khusus untuk Map Generation
// Implementasi ini menggunakan kriteria MABIMS 2021 Baru:
// 1. Ketinggian Hilal (Toposentris) >= 3 derajat
// 2. Elongasi (Geosentris) >= 6.4 derajat
// Dihitung pada waktu terbenam matahari (Sunset)

use crate::map::color::VisibilityCode;
use crate::{CelestialPosition, GeoLocation, GregorianDate};

/// Evaluate MABIMS 2021 criteria for map generation
pub fn evaluate_mabims_for_map(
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

    // 3. Find Sunset (or Sunrise) after search_start
    let sun_target_alt = -0.8333; // Standard sunset altitude
    let sun_event_jd =
        match find_next_event(location, search_start, is_evening, true, sun_target_alt) {
            Some(jd) => jd,
            None => return (VisibilityCode::H, search_start, 0.0),
        };

    // 4. Calculate Lag Time (UT difference) - though MABIMS uses Altitude at Sunset
    // We still check if moon is above sun (positive lag) for general validity
    let moon_target_alt = 0.125;
    let moon_event_jd =
        match find_next_event(location, search_start, is_evening, false, moon_target_alt) {
            Some(jd) => jd,
            None => return (VisibilityCode::H, search_start, 0.0),
        };

    let lag_time = (moon_event_jd - sun_event_jd) * if is_evening { 1.0 } else { -1.0 };

    // 5. Check for Conjunction (Moon must be after conjunction for new moon)
    let new_moon_nearest =
        if (sun_event_jd - conj_jd_prev).abs() <= (conj_jd_next - sun_event_jd).abs() {
            conj_jd_prev
        } else {
            conj_jd_next
        };

    let before_new_moon =
        (sun_event_jd - new_moon_nearest) * if is_evening { 1.0 } else { -1.0 } < 0.0;

    // Negative conditions
    // For G, I, J cases, we still want to know the altitude at sunset if possible
    let moon_alt_topo = if sun_event_jd > 0.0 {
        let moon_at_sunset = crate::astronomy::moon_position(sun_event_jd);
        calculate_altitude(location, sun_event_jd, &moon_at_sunset, true, false)
    } else {
        0.0
    };

    if lag_time < 0.0 && before_new_moon {
        return (VisibilityCode::J, sun_event_jd, moon_alt_topo);
    }
    if lag_time < 0.0 {
        return (VisibilityCode::I, sun_event_jd, moon_alt_topo);
    }
    if before_new_moon {
        return (VisibilityCode::G, sun_event_jd, moon_alt_topo);
    }

    // 6. Calculate MABIMS Parameters at Sunset
    let sun_at_sunset = crate::astronomy::sun_position(sun_event_jd);
    let moon_at_sunset = crate::astronomy::moon_position(sun_event_jd);

    // MABIMS Alt: Topocentric Altitude of Moon at Sunset
    let moon_alt_topo = calculate_altitude(location, sun_event_jd, &moon_at_sunset, true, false);

    // MABIMS Elong: Geocentric Elongation at Sunset
    let arcl_geo = calculate_geocentric_separation(&sun_at_sunset, &moon_at_sunset);

    // 7. Apply MABIMS 2021 Criteria
    // Zone A: Visible if h >= 3.0 and elongation >= 6.4
    // Zone F: Not visible otherwise
    if moon_alt_topo >= 3.0 && arcl_geo >= 6.4 {
        (VisibilityCode::A, sun_event_jd, moon_alt_topo)
    } else {
        (VisibilityCode::F, sun_event_jd, moon_alt_topo)
    }
}

// --- Helper Functions (Copied from yallop_map.rs for independence) ---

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

fn calculate_altitude(
    location: &GeoLocation,
    jd: f64,
    pos: &CelestialPosition,
    use_topocentric: bool,
    is_sun: bool,
) -> f64 {
    let (ra, dec) = if use_topocentric {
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

    // MABIMS 2021 uses Apparent Altitude (Mar'ie)
    // Applying atmospheric refraction (Saemundsson formula)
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
