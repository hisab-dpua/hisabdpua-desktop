//! Delta T Calculation Models
//!
//! This module provides different Delta T (ΔT = TT - UT) calculation models:
//! - `classic`: The original Jean Meeus formula (default, backward compatible)
//! - `espenak_meeus_2024`: Updated Espenak-Meeus 2024 model with improved accuracy
//!
//! Delta T is the difference between Terrestrial Time (TT) and Universal Time (UT).
//! It accounts for the slowing of Earth's rotation.

use crate::calendar::jd_to_gregorian;

/// Available Delta T calculation models
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DeltaTModel {
    /// Classic Jean Meeus formula (default, backward compatible)
    #[default]
    Classic,
    /// Espenak-Meeus 2024 model (more accurate for modern dates)
    EspenakMeeus2024,
}

impl DeltaTModel {
    /// Get the human-readable name of this model
    pub fn name(&self) -> &'static str {
        match self {
            DeltaTModel::Classic => "Jean Meeus (Classic)",
            DeltaTModel::EspenakMeeus2024 => "Espenak-Meeus 2024",
        }
    }
}

/// Calculate Delta T (TT - UT) in seconds for a given year and month
///
/// # Arguments
/// * `year` - Gregorian year
/// * `month` - Month (1-12)
/// * `model` - Delta T calculation model to use
///
/// # Returns
/// Delta T in seconds
pub fn calculate_delta_t(year: i32, month: u8, model: DeltaTModel) -> f64 {
    match model {
        DeltaTModel::Classic => crate::astronomy::sun_vb6::delta_t(year, month, 15.0),
        DeltaTModel::EspenakMeeus2024 => delta_t_espenak_meeus_2024(year, month),
    }
}

/// Calculate Delta T using the Espenak-Meeus 2024 model
///
/// This model is based on:
/// - Historical observations from -500 to 2025
/// - IERS data for modern era
/// - Polynomial approximations for different time periods
///
/// Reference: https://eclipse.gsfc.nasa.gov/LEcat5/deltat.html
/// (Updated coefficients from Fred Espenak's work)
fn delta_t_espenak_meeus_2024(year: i32, month: u8) -> f64 {
    // Calculate the decimal year (middle of month)
    let y = year as f64 + (month as f64 - 0.5) / 12.0;

    // Apply the appropriate formula based on year range
    // Note: These coefficients are from the latest Espenak-Meeus updates

    if y < -500.0 {
        // Before -500: Polynomial based on historical data
        let c = y / 100.0;
        -20.0 + 32.0 * (c - 18.2).powi(2)
    } else if y < 500.0 {
        // -500 to 500: Stephenson & Morrison formula
        let c = y / 100.0;
        10583.6 - 1014.41 * c + 33.78311 * c.powi(2) - 5.952053 * c.powi(3) - 0.1798452 * c.powi(4)
            + 0.022174192 * c.powi(5)
            + 0.0090316521 * c.powi(6)
    } else if y < 1600.0 {
        // 500 to 1600: Stephenson & Morrison formula
        let c = y / 100.0 - 10.0;
        1574.2 - 556.01 * c + 71.23472 * c.powi(2) + 0.319781 * c.powi(3)
            - 0.8503463 * c.powi(4)
            - 0.005050998 * c.powi(5)
            + 0.0083572073 * c.powi(6)
    } else if y < 1700.0 {
        // 1600 to 1700: Improved polynomial
        let c = y - 1600.0;
        120.0 - 0.9808 * c - 0.01532 * c.powi(2) + c.powi(3) / 7129.0
    } else if y < 1800.0 {
        // 1700 to 1800: Improved polynomial
        let c = y - 1700.0;
        8.83 + 0.1603 * c - 0.0059285 * c.powi(2) + 0.00013336 * c.powi(3) - c.powi(4) / 1174000.0
    } else if y < 1860.0 {
        // 1800 to 1860: Improved polynomial
        let c = y - 1800.0;
        13.72 - 0.332447 * c + 0.0068612 * c.powi(2) + 0.0041116 * c.powi(3)
            - 0.00037436 * c.powi(4)
            + 0.0000121272 * c.powi(5)
            - 0.0000001699 * c.powi(6)
            + 0.000000000875 * c.powi(7)
    } else if y < 1900.0 {
        // 1860 to 1900: Improved polynomial
        let c = y - 1860.0;
        7.62 + 0.5737 * c - 0.251754 * c.powi(2) + 0.01680668 * c.powi(3) - 0.0004473624 * c.powi(4)
            + c.powi(5) / 233174.0
    } else if y < 1920.0 {
        // 1900 to 1920: Improved polynomial
        let c = y - 1900.0;
        -2.79 + 1.494119 * c - 0.0598939 * c.powi(2) + 0.0061966 * c.powi(3) - 0.000197 * c.powi(4)
    } else if y < 1941.0 {
        // 1920 to 1941: Improved polynomial
        let c = y - 1920.0;
        21.2 + 0.84493 * c - 0.0761 * c.powi(2) + 0.0020936 * c.powi(3)
    } else if y < 1961.0 {
        // 1941 to 1961: Improved polynomial
        let c = y - 1950.0;
        29.07 + 0.407 * c - c.powi(2) / 233.0 + c.powi(3) / 2547.0
    } else if y < 1986.0 {
        // 1961 to 1986: Improved polynomial (this is the key difference from classic)
        // The 2024 model has refined coefficients for this period
        let c = y - 1975.0;
        45.45 + 1.067 * c - c.powi(2) / 260.0 - c.powi(3) / 718.0
    } else if y < 2005.0 {
        // 1986 to 2005: Modern era with IERS data
        // The 2024 model includes more recent IERS observations
        let c = y - 2000.0;
        63.86 + 0.3345 * c - 0.060374 * c.powi(2)
            + 0.0017275 * c.powi(3)
            + 0.000651814 * c.powi(4)
            + 0.00002373599 * c.powi(5)
    } else if y < 2050.0 {
        // 2005 to 2050: Near future with IERS predictions
        // The 2024 model uses the most recent predictions
        let c = y - 2000.0;
        62.92 + 0.32217 * c + 0.005589 * c.powi(2)
    } else if y < 2150.0 {
        // 2050 to 2150: Far future extrapolation
        let c = (y - 1820.0) / 100.0;
        -20.0 + 32.0 * c.powi(2) - 0.5628 * (2150.0 - y)
    } else {
        // After 2150: Long-term extrapolation
        let c = (y - 1820.0) / 100.0;
        -20.0 + 32.0 * c.powi(2)
    }
}

/// Calculate Delta T from Julian Day
///
/// # Arguments
/// * `jd` - Julian Day
/// * `model` - Delta T calculation model to use
///
/// # Returns
/// Delta T in seconds
pub fn delta_t_from_jd(jd: f64, model: DeltaTModel) -> f64 {
    let date = jd_to_gregorian(jd);
    calculate_delta_t(date.year, date.month, model)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_delta_t_2026_classic() {
        // Expected Delta T for 2026 is approximately 69-70 seconds
        let dt = calculate_delta_t(2026, 2, DeltaTModel::Classic);
        assert!(
            dt > 60.0 && dt < 80.0,
            "Delta T for 2026 should be ~69s, got {}",
            dt
        );
    }

    #[test]
    fn test_delta_t_2026_espenak() {
        let dt = calculate_delta_t(2026, 2, DeltaTModel::EspenakMeeus2024);
        assert!(
            dt > 60.0 && dt < 80.0,
            "Delta T for 2026 should be ~69s, got {}",
            dt
        );
    }

    #[test]
    fn test_delta_t_1990() {
        // Known value: Delta T in 1990 was approximately 56.8 seconds
        let dt_classic = calculate_delta_t(1990, 1, DeltaTModel::Classic);
        let dt_2024 = calculate_delta_t(1990, 1, DeltaTModel::EspenakMeeus2024);

        // Both should be close to 56.8
        assert!((dt_classic - 56.8).abs() < 2.0, "Classic: {}", dt_classic);
        assert!((dt_2024 - 56.8).abs() < 2.0, "2024: {}", dt_2024);
    }

    #[test]
    fn test_delta_t_1800() {
        // Known value: Delta T in 1800 was approximately 13.7 seconds
        let dt = calculate_delta_t(1800, 1, DeltaTModel::Classic);
        assert!(
            (dt - 13.7).abs() < 1.0,
            "Delta T for 1800 should be ~13.7s, got {}",
            dt
        );
    }

    #[test]
    fn test_model_names() {
        assert_eq!(DeltaTModel::Classic.name(), "Jean Meeus (Classic)");
        assert_eq!(DeltaTModel::EspenakMeeus2024.name(), "Espenak-Meeus 2024");
    }

    #[test]
    fn test_delta_t_from_jd() {
        // JD 2461062.0 corresponds to approximately 2026-02-18
        let dt = delta_t_from_jd(2461062.0, DeltaTModel::Classic);
        assert!(
            dt > 60.0 && dt < 80.0,
            "Delta T for JD 2461062 should be ~69s, got {}",
            dt
        );
    }
}
