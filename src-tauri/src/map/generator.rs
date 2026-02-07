//! Map generation for crescent moon visibility using rayon for parallel processing

use crate::map::color::{VisibilityCode, VisibilityColors};
use crate::map::renderer::MapRenderer;
use crate::map::VisibilityMapType;
use rayon::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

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
        let start_time = Instant::now();
        println!("\n[MAP] Starting map generation...");
        println!("[MAP] Date: {}-{:02}-{:02}", year, month, day);
        println!(
            "[MAP] Criteria: {}, Type: {:?}, Mode: {}",
            criteria,
            map_type,
            if is_evening { "Evening" } else { "Morning" }
        );

        let width = Self::WIDTH;
        let height = Self::HEIGHT;
        let colors = VisibilityColors::default();
        let renderer = Arc::new(Mutex::new(MapRenderer::with_stretch(width, height, 1.5)));

        let eval_date = crate::GregorianDate {
            year,
            month: month as u8,
            day: day as f64,
        };
        let observation_jd = crate::calendar::gregorian_to_jd(&eval_date) + 0.5; // Noon UT

        let conj_start = Instant::now();
        let conj_jd = crate::astronomy::conjunction::find_conjunction(&eval_date).jd_utc;
        println!(
            "[MAP] Conjunction calc took: {:?}, JD: {:.4}",
            conj_start.elapsed(),
            conj_jd
        );

        // Track markers by earliest observation time (JD)
        let earliest_naked_eye = Arc::new(Mutex::new((f64::INFINITY, None, None))); // (JD, Lat, Lon)
        let earliest_telescope = Arc::new(Mutex::new((f64::INFINITY, None, None)));
        let progress = Arc::new(AtomicUsize::new(0));

        println!("[MAP] Starting parallel processing on {} columns...", width);
        let grid_start = Instant::now();

        // Single mapper instance for shared mapping logic
        let mapper = MapRenderer::with_stretch(width, height, 1.5);

        (0..width).into_par_iter().for_each(|i| {
            // Update progress
            let current_count = progress.fetch_add(1, Ordering::SeqCst) + 1;
            if current_count % (width as usize / 10).max(1) == 0 {
                let percentage = (current_count as f64 / width as f64) * 100.0;
                println!("[MAP] Progress: {:.0}% (column {})", percentage, i);
            }

            for j in 0..height {
                let lon = mapper.x_to_lon(i as i32);
                let lat = mapper.y_to_lat(j as i32);

                let location = crate::GeoLocation {
                    name: None,
                    latitude: lat,
                    longitude: lon,
                    elevation: 0.0,
                    timezone: lon / 15.0,
                };

                // CRITICAL PERFORMANCE FIX: ONE evaluation call per pixel
                // The new evaluate_* returns everything we need: code, obs_jd
                let criteria_upper = criteria.to_uppercase();
                let (code, obs_jd) = if criteria_upper == "ODEH" {
                    let res =
                        crate::criteria::odeh::evaluate_odeh(&location, &eval_date, is_evening);
                    (res.visibility_code, res.observation_jd)
                } else if criteria_upper == "MABIMS" {
                    // MABIMS is binary: A (Visible) or F (NotVisible)
                    let jd = crate::calendar::gregorian_to_jd(&eval_date);
                    let sunset_hour = crate::astronomy::calculate_sunset(&location, &eval_date);
                    let sunset_hour_ut = sunset_hour - location.timezone;
                    let sunset_jd = jd + (sunset_hour_ut / 24.0);

                    let res =
                        crate::criteria::mabims::evaluate_new_mabims(&location, conj_jd, sunset_jd);
                    let code = if res.is_visible {
                        VisibilityCode::A
                    } else {
                        VisibilityCode::F
                    };
                    (code, sunset_jd)
                } else if criteria_upper == "TURKEY" || criteria_upper == "KHGT" {
                    // Turkey and KHGT use fixed thresholds (Diyanet style)
                    let res = crate::criteria::turkey::evaluate_turkey(&location, &eval_date, true);
                    let code = if res.is_visible {
                        VisibilityCode::A
                    } else {
                        VisibilityCode::F
                    };
                    let jd = crate::calendar::gregorian_to_jd(&eval_date);
                    let sunset_hour = crate::astronomy::calculate_sunset(&location, &eval_date);
                    let sunset_hour_ut = sunset_hour - location.timezone;
                    let sunset_jd = jd + (sunset_hour_ut / 24.0);
                    (code, sunset_jd)
                } else if criteria_upper == "WUJUDULHILAL" || criteria_upper == "WUJUDUL HILAL" {
                    let res = crate::criteria::wujudul_hilal::evaluate_wujudul_hilal(
                        &location, &eval_date, conj_jd,
                    );
                    let code = if res.is_visible {
                        VisibilityCode::A
                    } else {
                        VisibilityCode::F
                    };
                    let jd = crate::calendar::gregorian_to_jd(&eval_date);
                    let sunset_hour = crate::astronomy::calculate_sunset(&location, &eval_date);
                    let sunset_hour_ut = sunset_hour - location.timezone;
                    let sunset_jd = jd + (sunset_hour_ut / 24.0);
                    (code, sunset_jd)
                } else {
                    // Use map-specific Yallop (timezone=0, longitude offset)
                    crate::criteria::yallop_map::evaluate_yallop_for_map(
                        &location, &eval_date, is_evening, conj_jd,
                    )
                };

                // 1. Set pixel color for visibility zone
                let alpha = match code {
                    VisibilityCode::F | VisibilityCode::H => 0,
                    _ => 255, // Opaque for active zones (reference behavior)
                };
                let color = colors.get_color(code);
                let mut r = renderer.lock().unwrap();
                r.draw_pixel(i as i32, j as i32, color, alpha);

                // 2. Draw Moon Age lines (Standard: exactly at 1-hour intervals)
                // Match reference project logic: (moon_age * 24 * 20).round() % 20 == 0
                let moon_age_hours = (obs_jd - conj_jd) * 24.0;
                let rounded_age_20th = (moon_age_hours * 20.0).round() as i32;
                if rounded_age_20th % 20 == 0 {
                    r.draw_pixel(i as i32, j as i32, colors.moon_line, 140);
                }

                // 3. Track earliest points using observation JD
                // Naked eye: A or B (Yallop), A (Odeh)
                // Telescope: C or D (Yallop), C (Odeh)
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

        println!("[MAP] Grid processing took: {:?}", grid_start.elapsed());

        let mut final_renderer = Arc::try_unwrap(renderer).unwrap().into_inner().unwrap();
        let naked = earliest_naked_eye.lock().unwrap();
        let tele = earliest_telescope.lock().unwrap();

        // Marker size matches reference (DIAMOND_SIZE = 7)
        // Draw diamond marker for earliest naked-eye visible (Zones A/B)
        if let (Some(lat), Some(lon)) = (naked.1, naked.2) {
            println!(
                "[MAP] Earliest Naked Eye visibility: {:.2}, {:.2}",
                lat, lon
            );
            final_renderer.draw_diamond(lon, lat, Self::DIAMOND_SIZE, colors.diamond);
        }

        // Draw circle marker for earliest telescope visible (Zones C/D)
        if let (Some(lat), Some(lon)) = (tele.1, tele.2) {
            println!(
                "[MAP] Earliest Telescope visibility: {:.2}, {:.2}",
                lat, lon
            );
            final_renderer.draw_circle(lon, lat, Self::DIAMOND_SIZE, colors.telescope);
        }

        let encode_start = Instant::now();
        let bytes = final_renderer.to_bytes().map_err(|e| e.to_string())?;
        println!("[MAP] Image encoding took: {:?}", encode_start.elapsed());
        println!(
            "[MAP] Total map generation time: {:?}",
            start_time.elapsed()
        );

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
}
