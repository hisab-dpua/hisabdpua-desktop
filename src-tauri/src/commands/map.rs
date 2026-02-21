use crate::map::{self, GenerateMapResult};
use crate::map::color::VisibilityCode;
use crate::{GeoLocation, GregorianDate};

/// Result structure for single location criteria calculation
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SingleLocationCriteriaResult {
    pub visibility_code: String,
    pub visibility_description: String,
    pub sunset_jd: f64,
    pub moon_altitude_at_sunset: f64,
    pub calculation_type: String, // "map" (best time) vs "menu" (sunset for odeh, best time for yallop)
}

/// Detailed result structure for single location criteria calculation (Map Method / Best Time)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DetailedCriteriaResult {
    // Location info
    pub latitude: f64,
    pub longitude: f64,
    pub date: String,
    pub criteria: String,
    
    // Time info
    pub observation_jd: f64,      // Sunset JD
    pub best_time_jd: f64,        // Best Time JD (Sunset + 4/9 * Lag)
    pub lag_time_hours: f64,      // Lag time in hours
    
    // Visibility result
    pub visibility_code: String,
    pub visibility_description: String,
    pub is_visible: bool,
    
    // Astronomical parameters
    pub moon_altitude_at_sunset: f64,
    pub moon_altitude_at_best: f64,
    pub sun_altitude_at_best: f64,
    pub arcl: f64,                // Elongation in degrees
    pub arcv: f64,                // ARCV in degrees
    pub daz: f64,                 // Azimuth difference (Odeh only)
    pub crescent_width: f64,      // Crescent width in arc-minutes
    pub q_value: f64,             // Yallop Q-value
    pub v_value: f64,             // Odeh V-value
}

#[tauri::command]
pub fn calculate_criteria_at_location_detailed(
    latitude: f64,
    longitude: f64,
    elevation: f64,
    timezone: f64,
    year: i32,
    month: u8,
    day: u8,
    criteria: String, // "odeh" or "yallop"
    is_evening: bool,
) -> Result<DetailedCriteriaResult, String> {
    println!(
        "[RUST] calculate_criteria_at_location_detailed called: lat={}, lon={}, {}-{}-{}, criteria={}, is_evening={}",
        latitude, longitude, year, month, day, criteria, is_evening
    );

    // Create location
    let location = GeoLocation {
        name: None,
        latitude,
        longitude,
        elevation,
        timezone,
    };

    // Create date
    let date = GregorianDate {
        year,
        month,
        day: day as f64,
    };

    // Calculate conjunction JD for the month
    let conjunction = crate::astronomy::find_conjunction_for_month(year, month);
    let conj_jd_next = conjunction.jd_utc;

    // Find previous conjunction (approximately 29.5 days before)
    let prev_month = if month == 1 { 12 } else { month - 1 };
    let prev_year = if month == 1 { year - 1 } else { year };
    let conj_prev = crate::astronomy::find_conjunction_for_month(prev_year, prev_month);
    let conj_jd_prev = conj_prev.jd_utc;

    // Calculate based on criteria
    match criteria.to_uppercase().as_str() {
        "ODEH" => {
            let result = crate::criteria::odeh_map::evaluate_odeh_for_map_detailed(
                &location,
                &date,
                is_evening,
                conj_jd_prev,
                conj_jd_next,
            );
            
            let code_str = match result.visibility_code {
                VisibilityCode::A => "A",
                VisibilityCode::B => "B",
                VisibilityCode::C => "C",
                VisibilityCode::D => "D",
                VisibilityCode::E => "E",
                VisibilityCode::F => "F",
                VisibilityCode::G => "G",
                VisibilityCode::H => "H",
                VisibilityCode::I => "I",
                VisibilityCode::J => "J",
            };
            
            Ok(DetailedCriteriaResult {
                latitude,
                longitude,
                date: format!("{}-{:02}-{:02}", year, month, day),
                criteria: "ODEH".to_string(),
                observation_jd: result.observation_jd,
                best_time_jd: result.best_time_jd,
                lag_time_hours: result.lag_time_hours,
                visibility_code: code_str.to_string(),
                visibility_description: result.visibility_code.description().to_string(),
                is_visible: result.is_visible,
                moon_altitude_at_sunset: result.moon_altitude_at_sunset,
                moon_altitude_at_best: result.moon_altitude_at_best,
                sun_altitude_at_best: result.sun_altitude_at_best,
                arcl: result.arcl,
                arcv: result.arcv,
                daz: result.daz,
                crescent_width: result.crescent_width,
                q_value: 0.0, // Not used for Odeh
                v_value: result.v_value,
            })
        }
        "YALLOP" => {
            let result = crate::criteria::yallop_map::evaluate_yallop_for_map_detailed(
                &location,
                &date,
                is_evening,
                conj_jd_prev,
                conj_jd_next,
            );
            
            let code_str = match result.visibility_code {
                VisibilityCode::A => "A",
                VisibilityCode::B => "B",
                VisibilityCode::C => "C",
                VisibilityCode::D => "D",
                VisibilityCode::E => "E",
                VisibilityCode::F => "F",
                VisibilityCode::G => "G",
                VisibilityCode::H => "H",
                VisibilityCode::I => "I",
                VisibilityCode::J => "J",
            };
            
            Ok(DetailedCriteriaResult {
                latitude,
                longitude,
                date: format!("{}-{:02}-{:02}", year, month, day),
                criteria: "YALLOP".to_string(),
                observation_jd: result.observation_jd,
                best_time_jd: result.best_time_jd,
                lag_time_hours: result.lag_time_hours,
                visibility_code: code_str.to_string(),
                visibility_description: result.visibility_code.description().to_string(),
                is_visible: result.is_visible,
                moon_altitude_at_sunset: result.moon_altitude_at_sunset,
                moon_altitude_at_best: result.moon_altitude_at_best,
                sun_altitude_at_best: result.sun_altitude_at_best,
                arcl: result.arcl,
                arcv: result.arcv,
                daz: 0.0, // Not used for Yallop
                crescent_width: result.crescent_width,
                q_value: result.q_value,
                v_value: 0.0, // Not used for Yallop
            })
        }
        _ => Err(std::fmt::format(format_args!("Unknown criteria: {}", criteria))),
    }
}

#[tauri::command]
pub fn calculate_criteria_at_location(
    latitude: f64,
    longitude: f64,
    elevation: f64,
    timezone: f64,
    year: i32,
    month: u8,
    day: u8,
    criteria: String, // "odeh" or "yallop"
    is_evening: bool,
) -> Result<SingleLocationCriteriaResult, String> {
    println!(
        "[RUST] calculate_criteria_at_location called: lat={}, lon={}, {}-{}-{}, criteria={}, is_evening={}",
        latitude, longitude, year, month, day, criteria, is_evening
    );

    // Create location
    let location = GeoLocation {
        name: None,
        latitude,
        longitude,
        elevation,
        timezone,
    };

    // Create date
    let date = GregorianDate {
        year,
        month,
        day: day as f64,
    };

    // Calculate conjunction JD for the month
    let conjunction = crate::astronomy::find_conjunction_for_month(year, month);
    let conj_jd_next = conjunction.jd_utc;

    // Find previous conjunction (approximately 29.5 days before)
    let prev_month = if month == 1 { 12 } else { month - 1 };
    let prev_year = if month == 1 { year - 1 } else { year };
    let conj_prev = crate::astronomy::find_conjunction_for_month(prev_year, prev_month);
    let conj_jd_prev = conj_prev.jd_utc;

    println!("DEBUG: conjunction_jd = {}", conj_jd_next);
    println!("DEBUG: conjunction_prev_jd = {}", conj_jd_prev);

    // Calculate based on criteria
    let (code, sunset_jd, moon_alt) = match criteria.to_uppercase().as_str() {
        "ODEH" => crate::criteria::odeh_map::evaluate_odeh_for_map(
            &location,
            &date,
            is_evening,
            conj_jd_prev,
            conj_jd_next,
        ),
        "YALLOP" => crate::criteria::yallop_map::evaluate_yallop_for_map(
            &location,
            &date,
            is_evening,
            conj_jd_prev,
            conj_jd_next,
        ),
        _ => return Err(std::fmt::format(format_args!("Unknown criteria: {}", criteria))),
    };

    // Convert visibility code to string
    let code_str = match code {
        VisibilityCode::A => "A",
        VisibilityCode::B => "B",
        VisibilityCode::C => "C",
        VisibilityCode::D => "D",
        VisibilityCode::E => "E",
        VisibilityCode::F => "F",
        VisibilityCode::G => "G",
        VisibilityCode::H => "H",
        VisibilityCode::I => "I",
        VisibilityCode::J => "J",
    };

    Ok(SingleLocationCriteriaResult {
        visibility_code: code_str.to_string(),
        visibility_description: code.description().to_string(),
        sunset_jd,
        moon_altitude_at_sunset: moon_alt,
        calculation_type: "map_best_time".to_string(),
    })
}

#[tauri::command]
pub fn generate_map_image(
    year: i32,
    month: u8,
    day: f64,
    criteria: String,
    map_type: String,
    is_evening: bool,
) -> Result<GenerateMapResult, String> {
    println!(
        "[RUST] generate_map_image called: {} {} {} {} {} {}",
        year, month, day, criteria, map_type, is_evening
    );

    let mt = if map_type == "OldCrescent" {
        map::VisibilityMapType::OldCrescent
    } else {
        map::VisibilityMapType::NewCrescent
    };

    let result =
        map::MapGenerator::generate(year, month as u32, day as u32, &criteria, mt, is_evening)
            .map_err(|e: String| e)?;

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_odeh_map_vs_menu_comparison() {
        // Test location: Jakarta, Indonesia
        let location = GeoLocation {
            name: Some("Jakarta".to_string()),
            latitude: -6.2,
            longitude: 106.8,
            elevation: 10.0,
            timezone: 7.0,
        };
        
        let date = GregorianDate {
            year: 2026,
            month: 2,
            day: 17.0,
        };
        
        // Get conjunction JD
        let conjunction = crate::astronomy::find_conjunction_for_month(2026, 2);
        let conj_jd_next = conjunction.jd_utc;
        let prev_month = if 2 == 1 { 12 } else { 2 - 1 };
        let prev_year = if 2 == 1 { 2026 - 1 } else { 2026 };
        let conj_prev = crate::astronomy::find_conjunction_for_month(prev_year, prev_month);
        let conj_jd_prev = conj_prev.jd_utc;
        
        println!("\n=== ODEH COMPARISON: Map (Best Time) vs Menu (Sunset) ===");
        println!("Location: Jakarta, lat={}, lon={}", location.latitude, location.longitude);
        println!("Date: 2026-02-17");
        println!("Conjunction JD: {}", conj_jd_next);
        
        // Map method (best time)
        let (map_code, map_sunset_jd, map_moon_alt) = crate::criteria::odeh_map::evaluate_odeh_for_map(
            &location,
            &date,
            true,
            conj_jd_prev,
            conj_jd_next,
        );
        
        // Menu method (sunset) - single point calculation
        let menu_result = crate::criteria::evaluate_odeh(&location, &date, true, conj_jd_next);
        
        println!("\n--- MAP METHOD (Best Time) ---");
        println!("Visibility Code: {:?}", map_code);
        println!("Sunset JD: {}", map_sunset_jd);
        println!("Moon Alt at Sunset: {:.4}°", map_moon_alt);
        
        println!("\n--- MENU METHOD (Sunset) ---");
        println!("Visibility Code: {:?}", menu_result.visibility_code);
        println!("ARCV: {:.4}°", menu_result.arcv);
        println!("Width: {:.4}'", menu_result.crescent_width);
        println!("Q-Value: {:.4}", menu_result.q_value);
        println!("Is Visible: {}", menu_result.is_visible);
        
        // Yallop comparison
        println!("\n=== YALLOP COMPARISON: Map vs Menu (Both use Best Time) ===");
        
        let (yallop_map_code, _, _) = crate::criteria::yallop_map::evaluate_yallop_for_map(
            &location,
            &date,
            true,
            conj_jd_prev,
            conj_jd_next,
        );
        
        let yallop_menu_result = crate::criteria::evaluate_yallop(&location, &date, true, conj_jd_next);
        
        println!("\n--- YALLOP MAP METHOD ---");
        println!("Visibility Code: {:?}", yallop_map_code);
        
        println!("\n--- YALLOP MENU METHOD ---");
        println!("Visibility Code: {:?}", yallop_menu_result.visibility_code);
        println!("ARCV: {:.4}°", yallop_menu_result.arcv);
        println!("Width: {:.4}'", yallop_menu_result.crescent_width);
        println!("Q-Value: {:.4}", yallop_menu_result.q_value);
        println!("Is Visible: {}", yallop_menu_result.is_visible);
        
        // Assert for basic sanity
        assert!(true); // Placeholder - just run the test to see output
    }
    
    #[test]
    fn test_alaska_comparison() {
        // Test location: Alaska (from debug output)
        let location = GeoLocation {
            name: Some("Alaska".to_string()),
            latitude: 61.2,
            longitude: -149.5,
            elevation: 1.0,
            timezone: -9.0,
        };
        
        let date = GregorianDate {
            year: 2026,
            month: 2,
            day: 17.0,
        };
        
        // Get conjunction JD
        let conjunction = crate::astronomy::find_conjunction_for_month(2026, 2);
        let conj_jd_next = conjunction.jd_utc;
        let prev_month = if 2 == 1 { 12 } else { 2 - 1 };
        let prev_year = if 2 == 1 { 2026 - 1 } else { 2026 };
        let conj_prev = crate::astronomy::find_conjunction_for_month(prev_year, prev_month);
        let conj_jd_prev = conj_prev.jd_utc;
        
        println!("\n=== ALASKA COMPARISON: 2026-02-17 ===");
        println!("Location: Alaska, lat={}, lon={}", location.latitude, location.longitude);
        println!("Conjunction JD: {}", conj_jd_next);
        
        // ODEH Map
        let (odeh_map_code, odeh_sunset_jd, odeh_moon_alt) = crate::criteria::odeh_map::evaluate_odeh_for_map(
            &location, &date, true, conj_jd_prev, conj_jd_next,
        );
        
        // ODEH Menu
        let odeh_menu = crate::criteria::evaluate_odeh(&location, &date, true, conj_jd_next);
        
        println!("\n--- ODEH ---");
        println!("Map Code: {:?}, Sunset JD: {}, Moon Alt: {:.4}°", odeh_map_code, odeh_sunset_jd, odeh_moon_alt);
        println!("Menu Code: {:?}, ARCV: {:.4}°, Width: {:.4}', Q: {:.4}", 
            odeh_menu.visibility_code, odeh_menu.arcv, odeh_menu.crescent_width, odeh_menu.q_value);
        
        // YALLOP Map
        let (yallop_map_code, _, _) = crate::criteria::yallop_map::evaluate_yallop_for_map(
            &location, &date, true, conj_jd_prev, conj_jd_next,
        );
        
        // YALLOP Menu
        let yallop_menu = crate::criteria::evaluate_yallop(&location, &date, true, conj_jd_next);
        
        println!("\n--- YALLOP ---");
        println!("Map Code: {:?}", yallop_map_code);
        println!("Menu Code: {:?}, ARCV: {:.4}°, Width: {:.4}', Q: {:.4}", 
            yallop_menu.visibility_code, yallop_menu.arcv, yallop_menu.crescent_width, yallop_menu.q_value);
        
        assert!(true);
    }
    
    #[test]
    fn test_mecca_comparison() {
        // Test location: Mecca
        let location = GeoLocation {
            name: Some("Mecca".to_string()),
            latitude: 21.4225,
            longitude: 39.8262,
            elevation: 10.0,
            timezone: 3.0,
        };
        
        let date = GregorianDate {
            year: 2026,
            month: 2,
            day: 17.0,
        };
        
        // Get conjunction JD
        let conjunction = crate::astronomy::find_conjunction_for_month(2026, 2);
        let conj_jd_next = conjunction.jd_utc;
        let prev_month = if 2 == 1 { 12 } else { 2 - 1 };
        let prev_year = if 2 == 1 { 2026 - 1 } else { 2026 };
        let conj_prev = crate::astronomy::find_conjunction_for_month(prev_year, prev_month);
        let conj_jd_prev = conj_prev.jd_utc;
        
        println!("\n=== MECCA COMPARISON: 2026-02-17 ===");
        println!("Location: Mecca, lat={}, lon={}", location.latitude, location.longitude);
        println!("Conjunction JD: {}", conj_jd_next);
        
        // ODEH Map
        let (odeh_map_code, odeh_sunset_jd, odeh_moon_alt) = crate::criteria::odeh_map::evaluate_odeh_for_map(
            &location, &date, true, conj_jd_prev, conj_jd_next,
        );
        
        // ODEH Menu
        let odeh_menu = crate::criteria::evaluate_odeh(&location, &date, true, conj_jd_next);
        
        println!("\n--- ODEH ---");
        println!("Map Code: {:?}, Sunset JD: {}, Moon Alt: {:.4}°", odeh_map_code, odeh_sunset_jd, odeh_moon_alt);
        println!("Menu Code: {:?}, ARCV: {:.4}°, Width: {:.4}', Q: {:.4}", 
            odeh_menu.visibility_code, odeh_menu.arcv, odeh_menu.crescent_width, odeh_menu.q_value);
        
        // YALLOP Map
        let (yallop_map_code, _, _) = crate::criteria::yallop_map::evaluate_yallop_for_map(
            &location, &date, true, conj_jd_prev, conj_jd_next,
        );
        
        // YALLOP Menu
        let yallop_menu = crate::criteria::evaluate_yallop(&location, &date, true, conj_jd_next);
        
        println!("\n--- YALLOP ---");
        println!("Map Code: {:?}", yallop_map_code);
        println!("Menu Code: {:?}, ARCV: {:.4}°, Width: {:.4}', Q: {:.4}", 
            yallop_menu.visibility_code, yallop_menu.arcv, yallop_menu.crescent_width, yallop_menu.q_value);
        
        assert!(true);
    }
}
