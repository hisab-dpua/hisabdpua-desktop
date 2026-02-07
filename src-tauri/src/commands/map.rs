use crate::map::{self, GenerateMapResult};
use serde::{Deserialize, Serialize};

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
