pub mod color;
pub mod generator;
pub mod renderer;
pub mod visibility;

use serde::{Deserialize, Serialize};

/// Tipe peta visibilitas: New Crescent (awal bulan) atau Old Crescent (akhir bulan)
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum VisibilityMapType {
    NewCrescent, // Awal bulan - setelah konjungsi
    OldCrescent, // Akhir bulan - sebelum konjungsi
}

impl Default for VisibilityMapType {
    fn default() -> Self {
        VisibilityMapType::NewCrescent
    }
}

pub use color::{RgbColor, VisibilityColors};
pub use generator::MapGenerator;
pub use renderer::MapRenderer;
pub use visibility::{
    calculate_visibility_zones_internal, check_impossible_sighting, DetailedHilalData,
    VisibilityZone,
};

/// Result of map generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateMapResult {
    pub success: bool,
    pub width: u32,
    pub height: u32,
    pub image_data: String,       // Deprecated: use fill_image_data
    pub fill_image_data: String,  // Base64 encoded PNG (Visibility Colors)
    pub lines_image_data: String, // Base64 encoded PNG (Labels/Markers)
    pub age_image_data: String,   // Base64 encoded PNG (Moon Age Lines)
    pub alt_image_data: String,   // Base64 encoded PNG (Altitude Contours)
    pub earliest_latitude: Option<f64>,
    pub earliest_longitude: Option<f64>,
    pub telescope_latitude: Option<f64>,
    pub telescope_longitude: Option<f64>,
    pub error: Option<String>,
}
