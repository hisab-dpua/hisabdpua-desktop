//! Abstraksi `AstroProvider` Trait untuk Al Falak DPUA
//!
//! Mendefinisikan kontrak interface yang harus dipenuhi oleh setiap mesin
//! perhitungan astronomi (Meeus, Astronomy-Engine, dll.).
//!
//! # Arsitektur
//!
//! ```text
//! Commands → AstroProvider (Trait)
//!                ├── MeeusProvider   [Phase 1 - default]
//!                └── EngineProvider  [Phase 2 - modern]
//! ```

use std::fmt;

use crate::{GeoLocation, GregorianDate};

use super::delta_t::DeltaTModel;

// ─────────────────────────────────────────────────────────────────────────────
// Error Type
// ─────────────────────────────────────────────────────────────────────────────

/// Error yang dapat terjadi pada operasi provider astronomi
#[derive(Debug, Clone)]
pub enum AstroError {
    /// Kalkulasi gagal (misalnya nilai di luar domain matematika)
    Calculation(String),
    /// Input tidak valid (misalnya tanggal di luar jangkauan)
    InvalidInput(String),
    /// Fenomena tidak ada (misalnya matahari tidak terbit di kutub)
    PhenomenonAbsent(String),
}

impl fmt::Display for AstroError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AstroError::Calculation(msg) => write!(f, "Calculation error: {}", msg),
            AstroError::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
            AstroError::PhenomenonAbsent(msg) => write!(f, "Phenomenon absent: {}", msg),
        }
    }
}

impl std::error::Error for AstroError {}

// ─────────────────────────────────────────────────────────────────────────────
// Data Structures
// ─────────────────────────────────────────────────────────────────────────────

/// Posisi benda langit yang dikembalikan oleh provider.
///
/// Koordinat dalam derajat, jarak dalam km (Bulan) atau AU (Matahari).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProviderPosition {
    /// Bujur ekliptika (ecliptic longitude) dalam derajat (0–360)
    pub longitude: f64,
    /// Lintang ekliptika (ecliptic latitude) dalam derajat
    pub latitude: f64,
    /// Right ascension dalam derajat (0–360)
    pub right_ascension: f64,
    /// Deklinasi dalam derajat (−90 s.d. +90)
    pub declination: f64,
    /// Jarak dari pusat Bumi (km untuk Bulan, AU untuk Matahari)
    pub distance: f64,
    /// Tinggi toposentris di atas horizon dalam derajat (konteks-spesifik)
    pub altitude: f64,
    /// Azimut dalam derajat, diukur dari Utara ke Timur (0–360)
    pub azimuth: f64,
}

impl Default for ProviderPosition {
    fn default() -> Self {
        Self {
            longitude: 0.0,
            latitude: 0.0,
            right_ascension: 0.0,
            declination: 0.0,
            distance: 0.0,
            altitude: 0.0,
            azimuth: 0.0,
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// EngineType Enum
// ─────────────────────────────────────────────────────────────────────────────

/// Jenis mesin perhitungan astronomi yang tersedia
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EngineType {
    /// Jean Meeus algorithms (default) — keselarasan dengan Kitab Falak
    Meeus,
    /// Astronomy-Engine / JPL ephemeris (Phase 2) — presisi NASA/JPL
    Modern,
}

impl Default for EngineType {
    fn default() -> Self {
        EngineType::Meeus
    }
}

impl fmt::Display for EngineType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineType::Meeus => write!(f, "Meeus (Classic)"),
            EngineType::Modern => write!(f, "Astronomy-Engine (Modern)"),
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// AstroProvider Trait
// ─────────────────────────────────────────────────────────────────────────────

/// Kontrak interface untuk semua mesin perhitungan astronomi.
///
/// Implementasikan trait ini untuk setiap mesin baru.  
/// Gunakan [`create_provider`] untuk mendapatkan instans sesuai konfigurasi.
pub trait AstroProvider: Send + Sync {
    /// Posisi geosentris Matahari pada Julian Day tertentu.
    ///
    /// # Arguments
    /// * `jd` — Julian Day (dapat menyertakan bagian pecahan untuk waktu)
    /// * `location` — Lokasi observasi (digunakan untuk altitude/azimut)
    fn get_sun_position(
        &self,
        jd: f64,
        location: &GeoLocation,
    ) -> Result<ProviderPosition, AstroError>;

    /// Posisi geosentris Bulan pada Julian Day tertentu.
    fn get_moon_position(
        &self,
        jd: f64,
        location: &GeoLocation,
    ) -> Result<ProviderPosition, AstroError>;

    /// Hitung waktu maghrib (sunset) dalam jam lokal.
    ///
    /// # Returns
    /// Waktu maghrib dalam jam (format desimal, misal 18.285 = 18:17:06)  
    /// atau `Err(AstroError::PhenomenonAbsent)` jika matahari tidak terbenam.
    fn calculate_sunset(
        &self,
        location: &GeoLocation,
        date: &GregorianDate,
    ) -> Result<f64, AstroError>;

    /// Hitung waktu terbit matahari (sunrise) dalam jam lokal.
    fn calculate_sunrise(
        &self,
        location: &GeoLocation,
        date: &GregorianDate,
    ) -> Result<f64, AstroError>;

    /// Fase bulan pada Julian Day tertentu (0.0 = new moon, 1.0 = full moon).
    ///
    /// Formula: `(1 - cos(phase_angle)) / 2`
    fn get_moon_phase(&self, jd: f64) -> Result<f64, AstroError>;

    /// Hitung Delta T (TT - UT) dalam detik untuk tanggal tertentu.
    ///
    /// # Arguments
    /// * `year` — Tahun Masehi
    /// * `month` — Bulan (1-12)
    fn get_delta_t(&self, year: i32, month: u8) -> f64;

    /// Dapatkan model Delta T yang digunakan oleh provider ini.
    fn delta_t_model(&self) -> DeltaTModel;

    /// Nama mesin untuk keperluan logging dan UI
    fn engine_name(&self) -> &'static str;
}

// ─────────────────────────────────────────────────────────────────────────────
// Factory Function
// ─────────────────────────────────────────────────────────────────────────────

/// Buat instans provider berdasarkan jenis mesin yang dipilih.
///
/// # Phase Coverage
/// - `EngineType::Meeus` → [`MeeusProvider`] (Phase 1, sudah tersedia)
/// - `EngineType::Modern` → akan diganti `EngineProvider` di Phase 2
///
/// # Example
/// ```ignore
/// use tauri_app_lib::astronomy::{create_provider, EngineType};
/// use tauri_app_lib::{GeoLocation, GregorianDate};
///
/// let provider = create_provider(&EngineType::Meeus);
/// let location = GeoLocation { name: None, latitude: -6.18, longitude: 106.83, elevation: 10.0, timezone: 7.0 };
/// let date = GregorianDate { year: 2026, month: 3, day: 19.0 };
/// let sunset = provider.calculate_sunset(&location, &date).unwrap();
/// ```
pub fn create_provider(engine_type: &EngineType) -> Box<dyn AstroProvider> {
    match engine_type {
        EngineType::Meeus => Box::new(crate::astronomy::meeus_provider::MeeusProvider),
        EngineType::Modern => Box::new(crate::astronomy::engine_provider::EngineProvider),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_type_display() {
        assert_eq!(EngineType::Meeus.to_string(), "Meeus (Classic)");
        assert_eq!(EngineType::Modern.to_string(), "Astronomy-Engine (Modern)");
    }

    #[test]
    fn test_engine_type_default() {
        let default_engine = EngineType::default();
        assert_eq!(default_engine, EngineType::Meeus);
    }

    #[test]
    fn test_astro_error_display() {
        let err = AstroError::Calculation("division by zero".to_string());
        assert!(err.to_string().contains("division by zero"));

        let err2 = AstroError::InvalidInput("negative JD".to_string());
        assert!(err2.to_string().contains("Invalid input"));

        let err3 = AstroError::PhenomenonAbsent("no sunset at pole".to_string());
        assert!(err3.to_string().contains("Phenomenon absent"));
    }

    #[test]
    fn test_create_provider_returns_meeus() {
        let provider = create_provider(&EngineType::Meeus);
        assert_eq!(provider.engine_name(), "Jean Meeus (Classic)");
    }

    #[test]
    fn test_create_provider_modern() {
        // Phase 2: Modern mengembalikan EngineProvider
        let provider = create_provider(&EngineType::Modern);
        assert_eq!(provider.engine_name(), "JPL / Astronomy-Engine (Modern)");
    }

    #[test]
    fn test_provider_position_default() {
        let pos = ProviderPosition::default();
        assert_eq!(pos.longitude, 0.0);
        assert_eq!(pos.altitude, 0.0);
    }

    #[test]
    fn test_engine_type_serde() {
        // Test JSON serialization
        let meeus = EngineType::Meeus;
        let json = serde_json::to_string(&meeus).unwrap();
        assert_eq!(json, "\"meeus\"");

        let modern: EngineType = serde_json::from_str("\"modern\"").unwrap();
        assert_eq!(modern, EngineType::Modern);
    }
}
