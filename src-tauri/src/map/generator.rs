//! Map generation for crescent moon visibility using rayon for parallel processing

use crate::map::color::{VisibilityCode, VisibilityColors};
use crate::map::renderer::MapRenderer;
use crate::map::VisibilityMapType;
use rayon::prelude::*;
use std::sync::{Arc, Mutex};

pub struct MapGenerator;

impl MapGenerator {
    pub const WIDTH: u32 = 1440; // 360° × 4 pixels/degree
    pub const HEIGHT: u32 = 720; // 180° × 4 pixels/degree
    pub const DIAMOND_SIZE: i32 = 7;

    /// Generate visibility map image
    pub fn generate(
        year: i32,
        month: u32,
        day: u32,
        criteria: &str,
        map_type: VisibilityMapType,
        is_evening: bool,
    ) -> Result<crate::map::GenerateMapResult, String> {
        let width = Self::WIDTH;
        let height = Self::HEIGHT;
        let colors = VisibilityColors::default();
        let renderer = Arc::new(Mutex::new(MapRenderer::with_stretch(width, height, 1.5)));

        let eval_date = crate::GregorianDate {
            year,
            month: month as u8,
            day: day as f64,
        };
        let observation_jd = crate::calendar::gregorian_to_jd(&eval_date);
        let conj_jd = crate::astronomy::conjunction::find_conjunction(&eval_date).jd_utc;

        // Track markers by earliest sighting time (JD)
        let earliest_naked_eye = Arc::new(Mutex::new((f64::INFINITY, None, None))); // (JD, Lat, Lon)
        let earliest_telescope = Arc::new(Mutex::new((f64::INFINITY, None, None)));

        (0..width).into_par_iter().for_each(|i| {
            for j in 0..height {
                // Get pre-calculated lat/lon from renderer's mapping logic
                // We use a temporary renderer just for mapping to avoid excessive locking
                let mapper = MapRenderer::with_stretch(width, height, 1.5);
                let lon = mapper.x_to_lon(i as i32);
                let lat = mapper.y_to_lat(j as i32);

                let location = crate::GeoLocation {
                    name: None,
                    latitude: lat,
                    longitude: lon,
                    elevation: 0.0,
                    timezone: lon / 15.0,
                };

                let code = Self::calculate_visibility_code(
                    &location,
                    &eval_date,
                    criteria,
                    map_type,
                    observation_jd,
                    conj_jd,
                );

                // 1. Set pixel color for visibility zone
                let color = colors.get_color(code);
                let mut r = renderer.lock().unwrap();
                r.draw_pixel(i as i32, j as i32, color, 180);

                // 2. Draw Moon Age lines (every 1 hour)
                let obs_time_hour = if is_evening {
                    crate::astronomy::calculate_sunset(&location, &eval_date)
                } else {
                    crate::astronomy::calculate_sunrise(&location, &eval_date)
                };
                let obs_jd = observation_jd + (obs_time_hour - location.timezone) / 24.0;
                let moon_age_hours = (obs_jd - conj_jd) * 24.0;

                // Draw line if moon age is close to a whole number (hour)
                // Threshold 0.05 hours is roughly 1-2 pixels at 1440 width
                if (moon_age_hours - moon_age_hours.round()).abs() < 0.05 {
                    r.draw_pixel(i as i32, j as i32, colors.moon_line, 255);
                }

                // 3. Track earliest points by comparing observation JD
                if matches!(code, VisibilityCode::A | VisibilityCode::B) {
                    let mut naked = earliest_naked_eye.lock().unwrap();
                    if obs_jd < naked.0 {
                        *naked = (obs_jd, Some(lat), Some(lon));
                    }
                } else if matches!(code, VisibilityCode::C | VisibilityCode::D) {
                    let mut tele = earliest_telescope.lock().unwrap();
                    if obs_jd < tele.0 {
                        *tele = (obs_jd, Some(lat), Some(lon));
                    }
                }
            }
        });

        let mut final_renderer = Arc::try_unwrap(renderer).unwrap().into_inner().unwrap();
        let naked = earliest_naked_eye.lock().unwrap();
        let tele = earliest_telescope.lock().unwrap();

        // Draw diamond marker for earliest naked-eye visible
        if let (Some(lat), Some(lon)) = (naked.1, naked.2) {
            final_renderer.draw_diamond(lon, lat, Self::DIAMOND_SIZE, colors.diamond);
        }

        // Draw circle marker for earliest telescope visible
        if let (Some(lat), Some(lon)) = (tele.1, tele.2) {
            final_renderer.draw_circle(lon, lat, Self::DIAMOND_SIZE, colors.telescope);
        }

        let bytes = final_renderer.to_bytes().map_err(|e| e.to_string())?;

        Ok(crate::map::GenerateMapResult {
            success: true,
            width,
            height,
            image_data: base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &bytes),
            earliest_latitude: naked.1,
            earliest_longitude: naked.2,
            telescope_latitude: tele.1,
            telescope_longitude: tele.2,
            error: None,
        })
    }

    /// Helper to map the current project's visibility results to VisibilityCode
    fn calculate_visibility_code(
        location: &crate::GeoLocation,
        date: &crate::GregorianDate,
        criteria: &str,
        map_type: VisibilityMapType,
        observation_jd: f64,
        conj_jd: f64,
    ) -> VisibilityCode {
        // 1. Check for geometric impossibility first
        let is_impossible =
            crate::map::check_impossible_sighting(location, date, map_type, conj_jd);

        if is_impossible {
            return VisibilityCode::I; // Using I (Moonset early) as a proxy for impossible for now
        }

        // 2. Evaluate criteria
        match criteria {
            "ODEH" => {
                let res = crate::criteria::odeh::evaluate_odeh(location, date);
                match res.visibility_type.as_str() {
                    "easily_visible" => VisibilityCode::A,
                    "visible_perfect_conditions" => VisibilityCode::B,
                    "visible_with_optical_aid" => VisibilityCode::C,
                    "visible_with_optical_aid_only" => VisibilityCode::D,
                    "not_visible_with_telescope" => VisibilityCode::E,
                    _ => VisibilityCode::F,
                }
            }
            "MABIMS" => {
                let res =
                    crate::criteria::mabims::evaluate_new_mabims(location, conj_jd, observation_jd);
                if res.is_visible {
                    VisibilityCode::A
                } else {
                    VisibilityCode::F
                }
            }
            _ => {
                // Default fallback
                VisibilityCode::F
            }
        }
    }
}
