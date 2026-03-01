use crate::astronomy::astro_provider::{AstroError, AstroProvider, ProviderPosition};
use crate::{GeoLocation, GregorianDate};

use astronomy_engine_bindings::{
    astro_aberration_t_NO_ABERRATION, astro_body_t_BODY_MOON, astro_body_t_BODY_SUN,
    astro_direction_t_DIRECTION_RISE, astro_direction_t_DIRECTION_SET,
    astro_equator_date_t_EQUATOR_OF_DATE, astro_observer_t, astro_status_t_ASTRO_SUCCESS,
    astro_time_t, Astronomy_Equator, Astronomy_MoonPhase, Astronomy_SearchRiseSetEx,
    Astronomy_TimeFromDays,
};

use super::delta_t::DeltaTModel;

// ─────────────────────────────────────────────────────────────────────────────
// Utilitas Helper
// ─────────────────────────────────────────────────────────────────────────────

/// Mengkonversi internal `GeoLocation` ke tipe `astro_observer_t` dari astronomy-engine
fn create_observer(loc: &GeoLocation) -> astro_observer_t {
    astro_observer_t {
        latitude: loc.latitude,
        longitude: loc.longitude,
        height: loc.elevation,
    }
}

/// Konversi Gregorian ke Julian Day.
fn gregorian_to_jd(year: i32, month: u8, day: f64) -> f64 {
    let mut y = year;
    let mut m = month as i32;
    if m <= 2 {
        y -= 1;
        m += 12;
    }
    let a = y / 100;
    let b = 2 - a + (a / 4);

    (365.25 * (y as f64 + 4716.0)).floor() + (30.6001 * (m as f64 + 1.0)).floor() + day + b as f64
        - 1524.5
}

/// Helper: Membuat `astro_time_t` dari GregorianDate.
fn date_to_astro_time(date: &GregorianDate) -> astro_time_t {
    let jd = gregorian_to_jd(date.year, date.month, date.day);
    unsafe { Astronomy_TimeFromDays(jd - 2451545.0) }
}

/// Helper: Membuat `astro_time_t` langsung dari Julian Day.
fn jd_to_astro_time(jd: f64) -> astro_time_t {
    // astronomy-engine Astronomy_TimeFromDays uses J2000 origin (JD 2451545.0) for UT1
    unsafe { Astronomy_TimeFromDays(jd - 2451545.0) }
}

// ─────────────────────────────────────────────────────────────────────────────
// EngineProvider Struct
// ─────────────────────────────────────────────────────────────────────────────

/// Provider astronomi berbasis algoritma modern (DE430/431 - JPL Horizons FFI).
#[derive(Debug, Clone, Copy, Default)]
pub struct EngineProvider;

// ─────────────────────────────────────────────────────────────────────────────
// AstroProvider Implementation
// ─────────────────────────────────────────────────────────────────────────────

impl AstroProvider for EngineProvider {
    fn engine_name(&self) -> &'static str {
        "JPL / Astronomy-Engine (Modern)"
    }

    fn get_sun_position(
        &self,
        jd: f64,
        location: &GeoLocation,
    ) -> Result<ProviderPosition, AstroError> {
        let mut time = jd_to_astro_time(jd);
        let obs = create_observer(location);

        unsafe {
            let equator = Astronomy_Equator(
                astro_body_t_BODY_SUN,
                &mut time as *mut _,
                obs,
                astro_equator_date_t_EQUATOR_OF_DATE,
                astro_aberration_t_NO_ABERRATION,
            );

            if equator.status != astro_status_t_ASTRO_SUCCESS {
                return Err(AstroError::Calculation(
                    "Gagal menghitung posisi ekuator matahari".into(),
                ));
            }

            // RA dari astronomy-engine dalam jam, konversi ke derajat
            let ra_deg = equator.ra * 15.0;
            let dec_deg = equator.dec;

            // Konversi RA/Dec ke longitude/latitude ekliptika
            let obliquity = crate::astronomy::coordinates::true_obliquity(jd);
            let (lon_rad, lat_rad) = crate::astronomy::coordinates::equatorial_to_ecliptic(
                ra_deg.to_radians(),
                dec_deg.to_radians(),
                obliquity,
            );

            Ok(ProviderPosition {
                longitude: lon_rad.to_degrees(),
                latitude: lat_rad.to_degrees(),
                right_ascension: ra_deg,
                declination: dec_deg,
                distance: equator.dist, // AU
                altitude: 0.0,
                azimuth: 0.0,
            })
        }
    }

    fn get_moon_position(
        &self,
        jd: f64,
        location: &GeoLocation,
    ) -> Result<ProviderPosition, AstroError> {
        let mut time = jd_to_astro_time(jd);
        let obs = create_observer(location);

        unsafe {
            let equator = Astronomy_Equator(
                astro_body_t_BODY_MOON,
                &mut time as *mut _,
                obs,
                astro_equator_date_t_EQUATOR_OF_DATE,
                astro_aberration_t_NO_ABERRATION,
            );

            if equator.status != astro_status_t_ASTRO_SUCCESS {
                return Err(AstroError::Calculation(
                    "Gagal menghitung posisi ekuator bulan".into(),
                ));
            }

            // RA dari astronomy-engine dalam jam, konversi ke derajat
            let ra_deg = equator.ra * 15.0;
            let dec_deg = equator.dec;

            // Konversi RA/Dec ke longitude/latitude ekliptika
            let obliquity = crate::astronomy::coordinates::true_obliquity(jd);
            let (lon_rad, lat_rad) = crate::astronomy::coordinates::equatorial_to_ecliptic(
                ra_deg.to_radians(),
                dec_deg.to_radians(),
                obliquity,
            );

            Ok(ProviderPosition {
                longitude: lon_rad.to_degrees(),
                latitude: lat_rad.to_degrees(),
                right_ascension: ra_deg,
                declination: dec_deg,
                distance: equator.dist * 149597870.7, // Convert AU ke Km
                altitude: 0.0,
                azimuth: 0.0,
            })
        }
    }

    fn calculate_sunset(
        &self,
        location: &GeoLocation,
        date: &GregorianDate,
    ) -> Result<f64, AstroError> {
        let time = date_to_astro_time(date);
        let obs = create_observer(location);

        unsafe {
            let result = Astronomy_SearchRiseSetEx(
                astro_body_t_BODY_SUN,
                obs,
                astro_direction_t_DIRECTION_SET,
                time,
                1.0, // limitDays (pencarian dalam 1 hari)
                0.0, // metersAboveGround (horizon ideal)
            );

            if result.status != astro_status_t_ASTRO_SUCCESS {
                return Err(AstroError::PhenomenonAbsent(
                    "Matahari tidak terbenam hari ini".into(),
                ));
            }

            let jd_event = result.time.ut + 2451545.0; // Kembali ke standard JD
            let mut jam_desimal = (jd_event + 0.5).fract() * 24.0;

            jam_desimal += location.timezone;
            if jam_desimal >= 24.0 {
                jam_desimal -= 24.0;
            } else if jam_desimal < 0.0 {
                jam_desimal += 24.0;
            }

            Ok(jam_desimal)
        }
    }

    fn calculate_sunrise(
        &self,
        location: &GeoLocation,
        date: &GregorianDate,
    ) -> Result<f64, AstroError> {
        let time = date_to_astro_time(date);
        let obs = create_observer(location);

        unsafe {
            let result = Astronomy_SearchRiseSetEx(
                astro_body_t_BODY_SUN,
                obs,
                astro_direction_t_DIRECTION_RISE,
                time,
                1.0,
                0.0,
            );

            if result.status != astro_status_t_ASTRO_SUCCESS {
                return Err(AstroError::PhenomenonAbsent(
                    "Matahari tidak terbit hari ini".into(),
                ));
            }

            let jd_event = result.time.ut + 2451545.0;
            let mut jam_desimal = (jd_event + 0.5).fract() * 24.0;

            jam_desimal += location.timezone;
            if jam_desimal >= 24.0 {
                jam_desimal -= 24.0;
            } else if jam_desimal < 0.0 {
                jam_desimal += 24.0;
            }

            Ok(jam_desimal)
        }
    }

    fn get_moon_phase(&self, jd: f64) -> Result<f64, AstroError> {
        let time = jd_to_astro_time(jd);
        unsafe {
            let phase_deg = Astronomy_MoonPhase(time);
            if phase_deg.status != astro_status_t_ASTRO_SUCCESS {
                return Err(AstroError::Calculation(
                    "Gagal menghitung fase bulan".into(),
                ));
            }

            let phase_rad = phase_deg.angle.to_radians();
            // Rumus Moon Phase dari sudut fasa = (1 - cos(phase_angle)) / 2
            let fraction = (1.0 - phase_rad.cos()) / 2.0;

            Ok(fraction)
        }
    }

    /// Delta T for EngineProvider - uses Espenak-Meeus 2024 for modern dates
    fn get_delta_t(&self, year: i32, month: u8) -> f64 {
        crate::astronomy::calculate_delta_t_model(year, month, DeltaTModel::EspenakMeeus2024)
    }

    /// Model Delta T yang digunakan: EspenakMeeus2024
    fn delta_t_model(&self) -> DeltaTModel {
        DeltaTModel::EspenakMeeus2024
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GeoLocation, GregorianDate};

    fn sukabumi() -> GeoLocation {
        GeoLocation {
            name: Some("Cibeas, Sukabumi".to_string()),
            latitude: -7.0739,
            longitude: 106.5314,
            elevation: 10.0,
            timezone: 7.0,
        }
    }

    #[test]
    fn test_engine_name() {
        let provider = EngineProvider;
        assert_eq!(provider.engine_name(), "JPL / Astronomy-Engine (Modern)");
    }

    #[test]
    fn test_sun_position_no_panic() {
        let provider = EngineProvider;
        let pos = provider.get_sun_position(2461062.0, &sukabumi()).unwrap();
        // Ekuator RA harus valid
        assert!(pos.right_ascension >= 0.0);
    }

    #[test]
    fn test_moon_phase_no_panic() {
        let provider = EngineProvider;
        let phase = provider.get_moon_phase(2461062.0).unwrap();
        assert!(phase >= 0.0 && phase <= 1.0);
    }
}
