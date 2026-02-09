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
    pub const WIDTH: u32 = 1440; // Matches Odeh reference: 360° × 4 px/°
    pub const HEIGHT: u32 = 720; // Matches Odeh reference: 180° × 4 px/°
    pub const PIXELS_PER_DEGREE: f64 = 4.0; // Odeh reference standard
    pub const DIAMOND_SIZE: i32 = 7;

    // Latitude range for crescent visibility calculations
    // Beyond ±60° is polar region where crescent observation is not meaningful
    pub const MAX_LATITUDE: f64 = 60.0;
    pub const MIN_LATITUDE: f64 = -60.0;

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
        let _colors = VisibilityColors::default();
        let renderer = Arc::new(Mutex::new(MapRenderer::new(width, height)));

        let eval_date = crate::GregorianDate {
            year,
            month: month as u8,
            day: day as f64,
        };
        // Pre-calculate conjunction JDs ONCE per map (Previous, Current, Next)
        let conj_current = crate::astronomy::conjunction::find_conjunction(&eval_date).jd_utc;

        let date_prev = crate::calendar::jd_to_gregorian(conj_current - 2.0);
        let conj_prev = crate::astronomy::conjunction::find_conjunction_before(&date_prev).jd_utc;

        let date_next = crate::calendar::jd_to_gregorian(conj_current + 2.0);
        let conj_next = crate::astronomy::conjunction::find_conjunction_after(&date_next).jd_utc;

        println!(
            "[MAP] Conjunctions: Prev={:.4}, Curr={:.4}, Next={:.4}",
            conj_prev, conj_current, conj_next
        );

        // Track markers by earliest observation time (JD)
        // Format: (JD, x, y, lat, lon) - Tracking pixel coordinates for exact plotting
        let earliest_naked_eye = Arc::new(Mutex::new((f64::INFINITY, None, None, None, None)));
        let earliest_telescope = Arc::new(Mutex::new((f64::INFINITY, None, None, None, None)));
        let progress = Arc::new(AtomicUsize::new(0));
        let colors = VisibilityColors::default();

        println!("[MAP] Starting parallel processing on {} columns...", width);
        let grid_start = Instant::now();
        let moon_ages_north = Arc::new(Mutex::new(vec![0.0; width as usize]));
        let moon_ages_south = Arc::new(Mutex::new(vec![0.0; width as usize]));

        // Use linear 1:1 mapping to match Odeh reference (no vertical stretch)
        let mapper = MapRenderer::new(width, height);

        (0..width).into_par_iter().for_each(|i| {
            // Local buffer for one column to minimize locking
            let mut column_results = Vec::with_capacity(height as usize);
            let mut age_north = 0.0;
            let mut age_south = 0.0;

            // Update progress
            let current_count = progress.fetch_add(1, Ordering::SeqCst) + 1;
            if current_count % (width as usize / 10).max(1) == 0 {
                let percentage = (current_count as f64 / width as f64) * 100.0;
                println!("[MAP] Progress: {:.0}% (column {})", percentage, i);
            }

            for j in 0..height {
                // Use mapper to ensure synchronization with markers
                let lon = mapper.x_to_lon(i as i32);
                let lat = mapper.y_to_lat(j as i32);

                // Skip polar regions beyond ±60° where crescent observation is not meaningful
                if lat > Self::MAX_LATITUDE || lat < Self::MIN_LATITUDE {
                    // Draw as transparent (no visibility data for polar regions)
                    column_results.push((j, VisibilityCode::F, 0.0, lon, lat));
                    continue;
                }

                let location = crate::GeoLocation {
                    name: None,
                    latitude: lat,
                    longitude: lon,
                    elevation: 0.0,
                    timezone: 0.0,
                };

                let (code, obs_jd) = match criteria.to_uppercase().as_str() {
                    "MABIMS" => crate::criteria::mabims_map::evaluate_mabims_for_map(
                        &location, &eval_date, is_evening, conj_prev, conj_next,
                    ),
                    "ODEH" => crate::criteria::odeh_map::evaluate_odeh_for_map(
                        &location, &eval_date, is_evening, conj_prev, conj_next,
                    ),
                    "TURKEY" => crate::criteria::turkey_map::evaluate_turkey_for_map(
                        &location, &eval_date, is_evening, conj_prev, conj_next,
                    ),
                    _ => {
                        // Default to Yallop Map strict parity
                        crate::criteria::yallop_map::evaluate_yallop_for_map(
                            &location, &eval_date, is_evening, conj_prev, conj_next,
                        )
                    }
                };

                column_results.push((j, code, obs_jd, lon, lat));

                // Collect age for labels at specific latitudes (e.g., 50°N and 50°S)
                // These are within the ±60° calculation range
                if j == 160 {
                    // ~50°N
                    age_north = (obs_jd - conj_current) * 24.0;
                }
                if j == 560 {
                    // ~50°S
                    age_south = (obs_jd - conj_current) * 24.0;
                }
            }

            // Lock and update the image once per column
            {
                let mut r = renderer.lock().unwrap();
                for (j, code, obs_jd, lon, lat) in column_results {
                    let color = colors.get_color(code);
                    let alpha = match code {
                        VisibilityCode::F | VisibilityCode::H => 0,
                        _ => 255,
                    };

                    r.draw_pixel(i as i32, j as i32, color, alpha);

                    // Moon age line (integer hours) - Solid 100% opacity
                    let moon_age = (obs_jd - conj_current) * 24.0;
                    if (moon_age * 20.0).round() as i32 % 20 == 0 {
                        r.draw_pixel(i as i32, j as i32, colors.moon_line, 255);
                    }

                    // Track markers
                    // Store (JD, x, y, lat, lon)
                    if code == VisibilityCode::A || code == VisibilityCode::B {
                        let mut ene = earliest_naked_eye.lock().unwrap();
                        if obs_jd < ene.0 {
                            *ene = (obs_jd, Some(i as i32), Some(j as i32), Some(lat), Some(lon));
                        }
                    } else if code == VisibilityCode::C || code == VisibilityCode::D {
                        let mut et = earliest_telescope.lock().unwrap();
                        if obs_jd < et.0 {
                            *et = (obs_jd, Some(i as i32), Some(j as i32), Some(lat), Some(lon));
                        }
                    }
                }
            }

            // Store age for labeling
            let mut an = moon_ages_north.lock().unwrap();
            an[i as usize] = age_north;
            let mut aso = moon_ages_south.lock().unwrap();
            aso[i as usize] = age_south;
        });

        println!("[MAP] Grid processing took: {:?}", grid_start.elapsed());

        let mut final_renderer = Arc::try_unwrap(renderer).unwrap().into_inner().unwrap();

        // Post-process: Draw Hour Labels on Moon Age Lines
        let ages_n = moon_ages_north.lock().unwrap();
        let ages_s = moon_ages_south.lock().unwrap();

        let mut last_labeled_n = -999;
        let mut last_labeled_s = -999;

        for i in 0..width {
            // North labels (using age_north at ~50°N)
            let age_n = ages_n[i as usize];
            let hour_n = age_n.round() as i32;
            if hour_n % 2 == 0 && hour_n != last_labeled_n && (age_n - hour_n as f64).abs() < 0.05 {
                let label = format!("{}h", hour_n);
                let x_pos = i as i32 - 20;
                final_renderer.draw_text(
                    x_pos,
                    160, // Match collection latitude (50°N)
                    &label,
                    crate::map::color::RgbColor(0, 0, 0),
                    3,
                );
                last_labeled_n = hour_n;
            }

            // South labels (using age_south at ~50°S)
            let age_s = ages_s[i as usize];
            let hour_s = age_s.round() as i32;
            if hour_s % 2 == 0 && hour_s != last_labeled_s && (age_s - hour_s as f64).abs() < 0.05 {
                let label = format!("{}h", hour_s);
                let x_pos = i as i32 - 20;
                final_renderer.draw_text(
                    x_pos,
                    560, // Match collection latitude (50°S)
                    &label,
                    crate::map::color::RgbColor(0, 0, 0),
                    3,
                );
                last_labeled_s = hour_s;
            }
        }
        let naked = earliest_naked_eye.lock().unwrap();
        let tele = earliest_telescope.lock().unwrap();

        // Marker size matches reference (DIAMOND_SIZE = 7)
        // Draw diamond marker for earliest naked-eye visible (Zones A/B)
        // Use PIXEL COORDINATES directly for exact parity
        if let (Some(x), Some(y)) = (naked.1, naked.2) {
            println!(
                "[MAP] Earliest Naked Eye visibility: {:.2}, {:.2} (at pixel {}, {})",
                naked.3.unwrap_or(0.0),
                naked.4.unwrap_or(0.0),
                x,
                y
            );
            final_renderer.draw_diamond_pixel(x, y, Self::DIAMOND_SIZE, colors.diamond);
        }

        // Draw circle marker for earliest telescope visible (Zones C/D)
        if let (Some(x), Some(y)) = (tele.1, tele.2) {
            println!(
                "[MAP] Earliest Telescope visibility: {:.2}, {:.2} (at pixel {}, {})",
                tele.3.unwrap_or(0.0),
                tele.4.unwrap_or(0.0),
                x,
                y
            );
            final_renderer.draw_circle_pixel(x, y, Self::DIAMOND_SIZE, colors.telescope);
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
            earliest_latitude: naked.3,
            earliest_longitude: naked.4,
            telescope_latitude: tele.3,
            telescope_longitude: tele.4,
            error: None,
        })
    }
}
