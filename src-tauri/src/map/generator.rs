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
        let moon_alts_north = Arc::new(Mutex::new(vec![0.0; width as usize]));
        let moon_alts_south = Arc::new(Mutex::new(vec![0.0; width as usize]));

        // Use linear 1:1 mapping to match Odeh reference (no vertical stretch)
        // mapper is used for coordinate conversion only
        let mapper = MapRenderer::new(width, height);
        // Multi-renderer for independent layering and toggles
        let fill_renderer = Arc::new(Mutex::new(MapRenderer::new(width, height)));
        let age_renderer = Arc::new(Mutex::new(MapRenderer::new(width, height)));
        let alt_renderer = Arc::new(Mutex::new(MapRenderer::new(width, height)));
        let lines_renderer = Arc::new(Mutex::new(MapRenderer::new(width, height)));

        (0..width).into_par_iter().for_each(|i| {
            // Local buffer for one column to minimize locking
            let mut column_results = Vec::with_capacity(height as usize);
            let mut age_north = 0.0;
            let mut age_south = 0.0;
            let mut alt_north = 0.0;
            let mut alt_south = 0.0;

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
                    column_results.push((j, VisibilityCode::F, 0.0, lon, lat, 0.0));
                    continue;
                }

                let location = crate::GeoLocation {
                    name: None,
                    latitude: lat,
                    longitude: lon,
                    elevation: 0.0,
                    timezone: 0.0,
                };

                let (code, obs_jd, moon_alt) = match criteria.to_uppercase().as_str() {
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

                column_results.push((j, code, obs_jd, lon, lat, moon_alt));

                // Collect age and altitude for labels at specific latitudes (e.g., 50°N and 50°S)
                // These are within the ±60° calculation range
                if j == 160 {
                    // ~50°N
                    age_north = (obs_jd - conj_current) * 24.0;
                    alt_north = moon_alt;
                }
                if j == 560 {
                    // ~50°S
                    age_south = (obs_jd - conj_current) * 24.0;
                    alt_south = moon_alt;
                }
            }

            // Lock and update the images once per column
            {
                let mut f_r = fill_renderer.lock().unwrap();
                let mut age_r = age_renderer.lock().unwrap();
                let mut alt_r = alt_renderer.lock().unwrap();
                let mut l_r = lines_renderer.lock().unwrap();

                for (_j, code, obs_jd, _lon, _lat, moon_alt) in &column_results {
                    let color = colors.get_color(*code);
                    let alpha = match code {
                        VisibilityCode::F | VisibilityCode::H => 0,
                        _ => 255,
                    };

                    // Layer 1: Fill
                    f_r.draw_pixel(i as i32, *_j as i32, color, alpha);

                    // Layer 3: Lines
                    // Moon age line (integer hours) - Solid 100% opacity, dotted pattern
                    let moon_age: f64 = (obs_jd - conj_current) * 24.0;
                    if *obs_jd > 0.0
                        && (moon_age * 40.0).round() as i32 % 40 == 0
                        && (i as i32 + *_j as i32) % 2 == 0
                    {
                        age_r.draw_pixel(i as i32, *_j as i32, colors.moon_line, 255);
                    }

                    // Moon altitude contour lines (integer degrees only)
                    let m_alt: f64 = *moon_alt;
                    let alt_int = m_alt.round() as i32;
                    // Only draw on integer degree boundaries (fractional part near 0)
                    // Use very tight threshold (0.01°) and sparse dotted pattern for thin lines
                    if *obs_jd > 0.0
                        && alt_int > 0
                        && (m_alt - alt_int as f64).abs() < 0.01  // Very tight threshold for thin lines
                        && (i as i32 + *_j as i32) % 4 == 0  // Sparse dotted pattern (every 4th pixel)
                    {
                        alt_r.draw_pixel(i as i32, *_j as i32, colors.altitude_line, 255);
                    }
                }

                // Track markers (only if visible)
                for (_j, code, obs_jd, lon, lat, _moon_alt) in &column_results {
                    if *code == VisibilityCode::A || *code == VisibilityCode::B {
                        let mut ene = earliest_naked_eye.lock().unwrap();
                        if *obs_jd < ene.0 {
                            *ene = (
                                *obs_jd,
                                Some(i as i32),
                                Some(*_j as i32),
                                Some(*lat),
                                Some(*lon),
                            );
                        }
                    } else if *code == VisibilityCode::C || *code == VisibilityCode::D {
                        let mut et = earliest_telescope.lock().unwrap();
                        if *obs_jd < et.0 {
                            *et = (
                                *obs_jd,
                                Some(i as i32),
                                Some(*_j as i32),
                                Some(*lat),
                                Some(*lon),
                            );
                        }
                    }
                }
            }

            // Store results for labeling
            let mut an = moon_ages_north.lock().unwrap();
            an[i as usize] = age_north;
            let mut aso = moon_ages_south.lock().unwrap();
            aso[i as usize] = age_south;
            let mut aln = moon_alts_north.lock().unwrap();
            aln[i as usize] = alt_north;
            let mut als = moon_alts_south.lock().unwrap();
            als[i as usize] = alt_south;
        });

        println!("[MAP] Grid processing took: {:?}", grid_start.elapsed());

        println!("[MAP] Grid processing took: {:?}", grid_start.elapsed());

        // Post-process: Draw Hour Labels on Moon Age Lines
        let ages_n = moon_ages_north.lock().unwrap();
        let ages_s = moon_ages_south.lock().unwrap();

        let mut last_labeled_n = -999;
        let mut last_labeled_s = -999;

        let mut age_labels: Vec<(i32, i32, String)> = Vec::new();
        let mut alt_labels: Vec<(i32, i32, String)> = Vec::new();

        for i in 0..width {
            // North labels (using age_north at ~50°N)
            let age_n = ages_n[i as usize];
            let hour_n = age_n.round() as i32;
            if hour_n % 2 == 0 && hour_n != last_labeled_n && (age_n - hour_n as f64).abs() < 0.05 {
                let label = format!("{}h", hour_n);
                let x_pos = i as i32 - 20;
                age_labels.push((x_pos, 160, label));
                last_labeled_n = hour_n;
            }

            // South labels (using age_south at ~50°S)
            let age_s = ages_s[i as usize];
            let hour_s = age_s.round() as i32;
            if hour_s % 2 == 0 && hour_s != last_labeled_s && (age_s - hour_s as f64).abs() < 0.05 {
                let label = format!("{}h", hour_s);
                let x_pos = i as i32 - 20;
                age_labels.push((x_pos, 560, label));
                last_labeled_s = hour_s;
            }
        }

        // Post-process: Draw Altitude Labels on Yellow Contour Lines
        let alts_n = moon_alts_north.lock().unwrap();
        let alts_s = moon_alts_south.lock().unwrap();

        let mut last_alt_labeled_n = -999;
        let mut last_alt_labeled_s = -999;

        for i in (0..width).step_by(2) {
            // Check if this column has an age label to avoid collision
            let age_n = ages_n[i as usize];
            let hour_n = age_n.round() as i32;
            let has_age_label = hour_n % 2 == 0 && (age_n - hour_n as f64).abs() < 0.05;

            if !has_age_label {
                // North altitude labels
                let alt_n = alts_n[i as usize];
                let deg_n = alt_n.round() as i32;
                if deg_n != last_alt_labeled_n && (alt_n - deg_n as f64).abs() < 0.05 {
                    let label = format!("{}d", deg_n); // Use 'd' for degrees
                    alt_labels.push((i as i32 - 10, 180, label));
                    last_alt_labeled_n = deg_n;
                }

                // South altitude labels
                let alt_s = alts_s[i as usize];
                let deg_s = alt_s.round() as i32;
                if deg_s != last_alt_labeled_s && (alt_s - deg_s as f64).abs() < 0.05 {
                    let label = format!("{}d", deg_s);
                    alt_labels.push((i as i32 - 10, 540, label));
                    last_alt_labeled_s = deg_s;
                }
            }
        }
        let naked = earliest_naked_eye.lock().unwrap();
        let tele = earliest_telescope.lock().unwrap();

        let earliest_lat = naked.3;
        let earliest_lon = naked.4;
        let telescope_lat = tele.3;
        let telescope_lon = tele.4;

        // Marker size matches reference (DIAMOND_SIZE = 7)
        // Draw diamond marker for earliest naked-eye visible (Zones A/B)
        // Use PIXEL COORDINATES directly for exact parity
        // Markers (Earliest Visibility) - Draw to labels layer
        {
            let mut l_r = lines_renderer.lock().unwrap();

            if let (Some(x), Some(y)) = (naked.1, naked.2) {
                println!(
                    "[MAP] Earliest Naked Eye visibility: {:.2}, {:.2} (at pixel {}, {})",
                    naked.3.unwrap_or(0.0),
                    naked.4.unwrap_or(0.0),
                    x,
                    y
                );
                l_r.draw_diamond_pixel(x, y, Self::DIAMOND_SIZE, colors.diamond);
            }

            if let (Some(x), Some(y)) = (tele.1, tele.2) {
                println!(
                    "[MAP] Earliest Telescope visibility: {:.2}, {:.2} (at pixel {}, {})",
                    tele.3.unwrap_or(0.0),
                    tele.4.unwrap_or(0.0),
                    x,
                    y
                );
                l_r.draw_circle_pixel(x, y, Self::DIAMOND_SIZE, colors.telescope);
            }
        }

        // 5. Draw Labels to their respective layers
        {
            let mut age_r = age_renderer.lock().unwrap();
            let mut alt_r = alt_renderer.lock().unwrap();
            let mut l_r = lines_renderer.lock().unwrap();

            // Age labels (e.g., "Age: 20h")
            for (x, y, text) in age_labels {
                age_r.draw_text(x, y, &text, colors.moon_line, 3);
            }

            // Altitude labels (e.g., "5°")
            for (x, y, text) in alt_labels {
                alt_r.draw_text(x, y, &text, colors.altitude_line, 2);
            }

            // Static Markers (Earliest Visibility and Telescope Position)
            // These are already drawn by final_lines_renderer, so no need to duplicate here
            // The provided diff seems to imply a different draw_marker signature,
            // but sticking to existing draw_diamond_pixel/draw_circle_pixel for now.
        }

        // 6. Encode all layers to Base64
        let encode_start = Instant::now();
        let bytes_fill = Arc::try_unwrap(fill_renderer)
            .unwrap()
            .into_inner()
            .unwrap()
            .to_bytes()
            .map_err(|e| e.to_string())?;
        let bytes_age = Arc::try_unwrap(age_renderer)
            .unwrap()
            .into_inner()
            .unwrap()
            .to_bytes()
            .map_err(|e| e.to_string())?;
        let bytes_alt = Arc::try_unwrap(alt_renderer)
            .unwrap()
            .into_inner()
            .unwrap()
            .to_bytes()
            .map_err(|e| e.to_string())?;
        let bytes_lines = Arc::try_unwrap(lines_renderer)
            .unwrap()
            .into_inner()
            .unwrap()
            .to_bytes()
            .map_err(|e| e.to_string())?;

        let b64_fill =
            base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &bytes_fill);
        let b64_age =
            base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &bytes_age);
        let b64_alt =
            base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &bytes_alt);
        let b64_lines =
            base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &bytes_lines);

        println!("[MAP] Image encoding took: {:?}", encode_start.elapsed());

        Ok(crate::map::GenerateMapResult {
            success: true,
            width,
            height,
            image_data: b64_fill.clone(),
            fill_image_data: b64_fill,
            age_image_data: b64_age,
            alt_image_data: b64_alt,
            lines_image_data: b64_lines,
            earliest_latitude: earliest_lat,
            earliest_longitude: earliest_lon,
            telescope_latitude: telescope_lat,
            telescope_longitude: telescope_lon,
            error: None,
        })
    }
}
