// Module untuk kriteria visibilitas Danjon
// Kriteria:
// - Tinggi bulan > 0°
// - Elongasi > 7°

use crate::{GeoLocation, GregorianDate};

/// Struktur hasil evaluasi Danjon criteria
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DanjonResult {
    pub is_visible: bool,
    pub moon_altitude: f64,
    pub elongation: f64,
}

/// Evaluasi kriteria Danjon
pub fn evaluate_danjon(location: &GeoLocation, date: &GregorianDate) -> DanjonResult {
    // Hitung altitude bulan pada saat maghrib (Toposentrik)
    let moon_altitude = crate::astronomy::altitude_at_sunset(location, date, true);

    // Hitung elongasi pada saat maghrib (Toposentrik based on usage, but Danjon usually implies arc of light)
    // Using topocentric elongation for map consistency
    let elongation = crate::astronomy::elongation_at_sunset(location, date, true);

    // Evaluasi kriteria Danjon: Alt > 0, Elong > 7
    let is_visible = moon_altitude > 0.0 && elongation > 7.0;

    DanjonResult {
        is_visible,
        moon_altitude,
        elongation,
    }
}
