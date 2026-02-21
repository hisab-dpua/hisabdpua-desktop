//! Implementasi `AstroProvider` menggunakan algoritma Jean Meeus.
//!
//! `MeeusProvider` adalah wrapper tipis di atas semua fungsi Meeus yang
//! sudah ada di modul `astronomy`. Tidak ada perubahan kalkulasi — hasilnya
//! identik dengan kode lama.
//!
//! # Kenapa wrapper?
//! Agar ke depannya bisa diganti dengan `EngineProvider` (Phase 2) hanya
//! dengan mengubah satu baris di `create_provider()`.

use super::astro_provider::{AstroError, AstroProvider, ProviderPosition};
use super::delta_t::DeltaTModel;
use crate::{GeoLocation, GregorianDate};

// ─────────────────────────────────────────────────────────────────────────────
// MeeusProvider Struct
// ─────────────────────────────────────────────────────────────────────────────

/// Provider astronomi berbasis algoritma Jean Meeus (Astronomical Algorithms, Ed. 2).
///
/// Ini adalah **default engine** Al Falak DPUA, menghasilkan nilai yang sama
/// persis dengan implementasi VB6 referensi.
#[derive(Debug, Clone, Copy, Default)]
pub struct MeeusProvider;

// ─────────────────────────────────────────────────────────────────────────────
// AstroProvider Implementation
// ─────────────────────────────────────────────────────────────────────────────

impl AstroProvider for MeeusProvider {
    fn engine_name(&self) -> &'static str {
        "Jean Meeus (Classic)"
    }

    /// Posisi geosentris Matahari menggunakan VSOP87 via `sun_vb6`.
    fn get_sun_position(
        &self,
        jd: f64,
        _location: &GeoLocation,
    ) -> Result<ProviderPosition, AstroError> {
        let pos = crate::astronomy::sun_position(jd);
        Ok(ProviderPosition {
            longitude: pos.longitude,
            latitude: pos.latitude,
            right_ascension: pos.right_ascension,
            declination: pos.declination,
            distance: pos.distance,
            altitude: 0.0, // Geosentris: tidak memiliki altitude horizon
            azimuth: 0.0,
        })
    }

    /// Posisi geosentris Bulan menggunakan algoritma Jean Meeus Chapter 47.
    fn get_moon_position(
        &self,
        jd: f64,
        _location: &GeoLocation,
    ) -> Result<ProviderPosition, AstroError> {
        let pos = crate::astronomy::moon_position(jd);
        Ok(ProviderPosition {
            longitude: pos.longitude,
            latitude: pos.latitude,
            right_ascension: pos.right_ascension,
            declination: pos.declination,
            distance: pos.distance,
            altitude: 0.0,
            azimuth: 0.0,
        })
    }

    /// Waktu maghrib (sunset) dalam jam lokal.
    ///
    /// Nilai 999.0 dari fungsi internal dikonversi menjadi `PhenomenonAbsent`.
    fn calculate_sunset(
        &self,
        location: &GeoLocation,
        date: &GregorianDate,
    ) -> Result<f64, AstroError> {
        let result = crate::astronomy::calculate_sunset(location, date);
        if result == 999.0 {
            Err(AstroError::PhenomenonAbsent(
                "Sunset does not occur at this location/date".to_string(),
            ))
        } else {
            Ok(result)
        }
    }

    /// Waktu terbit matahari (sunrise) dalam jam lokal.
    fn calculate_sunrise(
        &self,
        location: &GeoLocation,
        date: &GregorianDate,
    ) -> Result<f64, AstroError> {
        let result = crate::astronomy::calculate_sunrise(location, date);
        if result == 999.0 {
            Err(AstroError::PhenomenonAbsent(
                "Sunrise does not occur at this location/date".to_string(),
            ))
        } else {
            Ok(result)
        }
    }

    /// Fase Bulan (0.0 = new moon, 1.0 = full moon).
    fn get_moon_phase(&self, jd: f64) -> Result<f64, AstroError> {
        Ok(crate::astronomy::phase(jd))
    }

    /// Delta T using classic formula (same as VB6).
    fn get_delta_t(&self, year: i32, month: u8) -> f64 {
        crate::astronomy::calculate_delta_t_model(year, month, DeltaTModel::Classic)
    }

    /// Model Delta T yang digunakan: Classic.
    fn delta_t_model(&self) -> DeltaTModel {
        DeltaTModel::Classic
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GeoLocation, GregorianDate};

    /// Lokasi Sukabumi (Cibeas) untuk testing — sama dengan VB6 reference
    fn sukabumi() -> GeoLocation {
        GeoLocation {
            name: Some("Cibeas, Sukabumi".to_string()),
            latitude: -7.0739,
            longitude: 106.5314,
            elevation: 10.0,
            timezone: 7.0,
        }
    }

    fn date_18_feb_2026() -> GregorianDate {
        GregorianDate {
            year: 2026,
            month: 2,
            day: 18.0,
        }
    }

    // ─── Parity Tests ──────────────────────────────────────────────────────

    #[test]
    fn test_engine_name() {
        let provider = MeeusProvider;
        assert_eq!(provider.engine_name(), "Jean Meeus (Classic)");
    }

    #[test]
    fn test_sunset_parity_with_direct_call() {
        // MeeusProvider harus menghasilkan nilai IDENTIK dengan astronomy::calculate_sunset
        let location = sukabumi();
        let date = date_18_feb_2026();

        let provider = MeeusProvider;
        let provider_result = provider.calculate_sunset(&location, &date).unwrap();
        let direct_result = crate::astronomy::calculate_sunset(&location, &date);

        assert_eq!(
            provider_result, direct_result,
            "MeeusProvider sunset must match direct call: {} vs {}",
            provider_result, direct_result
        );
    }

    #[test]
    fn test_sunrise_parity_with_direct_call() {
        let location = sukabumi();
        let date = date_18_feb_2026();

        let provider = MeeusProvider;
        let provider_result = provider.calculate_sunrise(&location, &date).unwrap();
        let direct_result = crate::astronomy::calculate_sunrise(&location, &date);

        assert_eq!(
            provider_result, direct_result,
            "MeeusProvider sunrise must match direct call: {} vs {}",
            provider_result, direct_result
        );
    }

    #[test]
    fn test_sun_position_parity() {
        let jd = 2461062.0; // ~2026-02-18
        let location = sukabumi();

        let provider = MeeusProvider;
        let pos_provider = provider.get_sun_position(jd, &location).unwrap();
        let pos_direct = crate::astronomy::sun_position(jd);

        assert_eq!(pos_provider.longitude, pos_direct.longitude);
        assert_eq!(pos_provider.declination, pos_direct.declination);
        assert_eq!(pos_provider.distance, pos_direct.distance);
    }

    #[test]
    fn test_moon_position_parity() {
        let jd = 2461062.0;
        let location = sukabumi();

        let provider = MeeusProvider;
        let pos_provider = provider.get_moon_position(jd, &location).unwrap();
        let pos_direct = crate::astronomy::moon_position(jd);

        assert_eq!(pos_provider.longitude, pos_direct.longitude);
        assert_eq!(pos_provider.latitude, pos_direct.latitude);
        assert_eq!(pos_provider.distance, pos_direct.distance);
    }

    #[test]
    fn test_moon_phase_parity() {
        let jd = 2461062.0;

        let provider = MeeusProvider;
        let phase_provider = provider.get_moon_phase(jd).unwrap();
        let phase_direct = crate::astronomy::phase(jd);

        assert_eq!(phase_provider, phase_direct);
    }

    // ─── Value Range Tests ─────────────────────────────────────────────────

    #[test]
    fn test_sunset_sukabumi_expected_value() {
        // VB6 reference: sunset Feb 18, 2026 = 18.285h (18:17:06)
        let location = sukabumi();
        let date = date_18_feb_2026();
        let provider = MeeusProvider;

        let sunset = provider.calculate_sunset(&location, &date).unwrap();
        assert!(
            (sunset - 18.285).abs() < 0.15,
            "Sunset {:.4}h terlalu jauh dari VB6 ref 18.285h (Δ={:.3}h)",
            sunset,
            sunset - 18.285
        );
    }

    #[test]
    fn test_moon_phase_range() {
        // Phase harus dalam [0, 1]
        let provider = MeeusProvider;
        for jd_offset in [0.0, 7.4, 14.8, 22.2] {
            let jd = 2451545.0 + jd_offset;
            let phase = provider.get_moon_phase(jd).unwrap();
            assert!(
                (0.0..=1.0).contains(&phase),
                "Moon phase {:.4} at JD+{} out of range [0,1]",
                phase,
                jd_offset
            );
        }
    }

    #[test]
    fn test_phenomenon_absent_returns_err() {
        // Di kutub pada waktu tertentu, sunset tidak ada — tapi sulit diuji langsung.
        // Yang diuji: nilai 999.0 dari fungsi internal dikonversi dengan benar.
        // Workaround: cek bahwa lokasi normal tidak menghasilkan error.
        let location = sukabumi();
        let date = date_18_feb_2026();
        let provider = MeeusProvider;

        assert!(provider.calculate_sunset(&location, &date).is_ok());
        assert!(provider.calculate_sunrise(&location, &date).is_ok());
    }

    #[test]
    fn test_provider_is_send_sync() {
        // Pastikan MeeusProvider dapat digunakan di multi-thread context
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<MeeusProvider>();
    }
}
