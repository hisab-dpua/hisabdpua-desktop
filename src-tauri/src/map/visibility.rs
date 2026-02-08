//! Core visibility calculation logic for maps

use crate::map::VisibilityMapType;
use serde::{Deserialize, Serialize};

/// Struktur untuk zona visibilitas hilal (legacy support)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct VisibilityZone {
    pub latitude: f64,
    pub longitude_start: f64,
    pub longitude_end: f64,
    pub step: f64,
    pub is_visible: bool,
    pub q_value: f64,
    pub visibility_level: i32,
    pub criteria: String,
    pub map_type: VisibilityMapType,
}

/// Struktur untuk data hilal mendalam
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetailedHilalData {
    pub conjunction_jd: f64,
    pub conjunction_date: String,
    pub sunset_time: f64,
    pub moonset_time: f64,
    pub moon_age_hours: f64,
    pub moon_altitude: f64,
    pub moon_azimuth: f64,
    pub sun_altitude: f64,
    pub sun_azimuth: f64,
    pub elongation: f64,
    pub moon_distance_km: f64,
    pub sun_distance_km: f64,
    pub moon_semidiameter: f64,
    pub sun_semidiameter: f64,
    pub parallax: f64,
    pub refraction: f64,
    pub arcv: f64,
    pub crescent_width: f64,
    pub day_name: String,
}

/// Check if crescent sighting is geometrically impossible
pub fn check_impossible_sighting(
    location: &crate::GeoLocation,
    date: &crate::GregorianDate,
    map_type: VisibilityMapType,
    conj_jd: f64,
) -> bool {
    match map_type {
        VisibilityMapType::NewCrescent => {
            let jd = crate::calendar::gregorian_to_jd(date);
            let sunset_hour = crate::astronomy::calculate_sunset(location, date);
            let moonset_hour = crate::astronomy::calculate_moonset(location, date);

            let sunset_hour_ut = sunset_hour - location.timezone;
            let sunset_jd = jd + (sunset_hour_ut / 24.0);

            if moonset_hour < sunset_hour {
                return true;
            }

            if conj_jd > sunset_jd {
                return true;
            }

            false
        }
        VisibilityMapType::OldCrescent => {
            let jd = crate::calendar::gregorian_to_jd(date);
            let sunrise_hour = crate::astronomy::calculate_sunrise(location, date);
            let moonrise_hour = crate::astronomy::calculate_moonrise(location, date);

            let sunrise_hour_ut = sunrise_hour - location.timezone;
            let sunrise_jd = jd + (sunrise_hour_ut / 24.0);

            if moonrise_hour > sunrise_hour {
                return true;
            }

            if conj_jd < sunrise_jd {
                return true;
            }

            false
        }
    }
}

pub fn calculate_visibility_zones_internal(
    _observation_jd: f64,
    _criteria: &str,
    _step_degrees: f64,
    _map_type: VisibilityMapType,
) -> Vec<VisibilityZone> {
    // Legacy implementation - only returns empty vec or minimal data for now
    // Since we are moving to image-based generation
    vec![]
}
