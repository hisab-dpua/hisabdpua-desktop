//! VB6 Reference Test Cases Database
//! Contains test cases from VB6 calculations for verification

use super::vb6_comparison::{CalculationType, VB6TestCase};

/// Test case data extracted from VB6 output for Februari 17, 2026
/// Location: IIAC P. Ratu (7° 04' 26" S, 106° 31' 53" E), GMT +7
/// Source: "VB6 - Hari Ijtima' Hasil Hisab 17 Feb 2026-Sukabumi.txt"
#[derive(Debug, Clone)]
pub struct VB6HilalTestData {
    /// Location name
    pub location_name: String,
    /// Latitude in degrees (positive = north, negative = south)
    pub latitude: f64,
    /// Longitude in degrees (positive = east, negative = west)
    pub longitude: f64,
    /// Timezone offset from UTC
    pub timezone: f64,
    /// Gregorian date components
    pub year: i32,
    pub month: u32,
    pub day: u32,
    /// Sunset time in local hours (0-24)
    pub sunset_time: f64,
    /// Moonset time in local hours (0-24)
    pub moonset_time: f64,
    /// Lag time in hours (moonset - sunset)
    pub lag_time: f64,
    /// Julian Day at sunset calculation time
    pub jd_at_calculation: f64,
    /// Delta T in seconds
    pub delta_t: f64,
    /// Moon altitude (geocentric apparent) in degrees
    pub moon_altitude_geo: f64,
    /// Moon altitude (topocentric apparent) in degrees
    pub moon_altitude_topo: f64,
    /// Sun altitude (geocentric apparent) in degrees
    pub sun_altitude_geo: f64,
    /// Sun altitude (topocentric apparent) in degrees
    pub sun_altitude_topo: f64,
    /// Moon azimuth in degrees
    pub moon_azimuth: f64,
    /// Sun azimuth in degrees
    pub sun_azimuth: f64,
    /// Elongation (geocentric) in degrees
    pub elongation_geo: f64,
    /// Elongation (topocentric) in degrees
    pub elongation_topo: f64,
    /// Crescent illumination in percent
    pub illumination: f64,
    /// Crescent width in arc-minutes
    pub crescent_width: f64,
    /// Moon age in hours
    pub moon_age: f64,
}

impl VB6HilalTestData {
    /// Create test data for IIAC Pelabuhan Ratu - Februari 17, 2026
    pub fn sukabumi_17_feb_2026() -> Self {
        Self {
            location_name: "IIAC Pelabuhan Ratu".to_string(),
            latitude: -7.0744,   // 7° 04' 26" S
            longitude: 106.5314, // 106° 31' 53" E
            timezone: 7.0,
            year: 2026,
            month: 2,
            day: 17,
            sunset_time: 18.2892,  // 18:17:21 = 18 + 17/60 + 21/3600
            moonset_time: 18.2275, // 18:13:39 = 18 + 13/60 + 39/3600
            lag_time: -0.0617,     // -00h 03m 42s = -3.7/60
            jd_at_calculation: 2461088.970384,
            delta_t: 75.16,
            moon_altitude_geo: -0.7353,  // -0° 44' 05"
            moon_altitude_topo: -1.7014, // -1° 41' 05"
            sun_altitude_geo: -0.8578,   // -0° 51' 28"
            sun_altitude_topo: -0.8603,  // -0° 51' 37"
            moon_azimuth: 256.8792,      // 256° 52' 45"
            sun_azimuth: 257.9044,       // 257° 54' 16"
            elongation_geo: 1.0325,      // 1° 01' 57"
            elongation_topo: 1.3158,     // 1° 18' 58"
            illumination: 0.01,          // 0.01%
            crescent_width: 0.0,         // 00' 00" (below visibility threshold)
            moon_age: -0.7281,           // -00h 43m 41s (before new moon)
        }
    }

    /// Get GeoLocation struct
    pub fn to_geo_location(&self) -> crate::GeoLocation {
        crate::GeoLocation {
            name: Some(self.location_name.clone()),
            latitude: self.latitude,
            longitude: self.longitude,
            elevation: 10.0, // Default elevation
            timezone: self.timezone,
        }
    }

    /// Get GregorianDate struct
    pub fn to_gregorian_date(&self) -> crate::GregorianDate {
        crate::GregorianDate {
            year: self.year,
            month: self.month as u8,
            day: self.day as f64,
        }
    }
}

/// Get test cases for Ramadan 1447 H (Februari 2026)
pub fn get_ramadan_1447_test_cases() -> Vec<VB6TestCase> {
    vec![
        VB6TestCase {
            id: "RAMADAN_1447_IJTIMAK".to_string(),
            description: "Ijtimak/Ramadan 1447 H - February 17, 2026 17:02 UT".to_string(),
            calculation_type: CalculationType::Conjunction,
        },
        VB6TestCase {
            id: "RAMADAN_1447_SUKABUMI_HILAL".to_string(),
            description: "Hilal visibility at Pelabuhan Ratu - February 17, 2026".to_string(),
            calculation_type: CalculationType::Visibility,
        },
    ]
}

/// Get hilal calculation test data for VB6 verification
pub fn get_hilal_test_data() -> Vec<VB6HilalTestData> {
    vec![VB6HilalTestData::sukabumi_17_feb_2026()]
}

pub fn get_ramadan_test_cases() -> Vec<VB6TestCase> {
    vec![
        VB6TestCase {
            id: "RAMADAN_1445_START".to_string(),
            description: "Ramadan 1445 H begins - March 10, 2024".to_string(),
            calculation_type: CalculationType::Conjunction,
        },
        VB6TestCase {
            id: "RAMADAN_1446_START".to_string(),
            description: "Ramadan 1446 H begins - February 28, 2025".to_string(),
            calculation_type: CalculationType::Conjunction,
        },
        VB6TestCase {
            id: "RAMADAN_1447_START".to_string(),
            description: "Ramadan 1447 H begins - February 17, 2026".to_string(),
            calculation_type: CalculationType::Conjunction,
        },
    ]
}

pub fn get_eid_test_cases() -> Vec<VB6TestCase> {
    vec![
        VB6TestCase {
            id: "EID_1445".to_string(),
            description: "Eid al-Fitr 1445 H - April 10, 2024".to_string(),
            calculation_type: CalculationType::Conjunction,
        },
        VB6TestCase {
            id: "EID_1446".to_string(),
            description: "Eid al-Fitr 1446 H - March 30, 2025".to_string(),
            calculation_type: CalculationType::Conjunction,
        },
        VB6TestCase {
            id: "EID_1447".to_string(),
            description: "Eid al-Fitr 1447 H - March 19, 2026".to_string(),
            calculation_type: CalculationType::Conjunction,
        },
    ]
}

pub fn get_historical_test_cases() -> Vec<VB6TestCase> {
    vec![
        VB6TestCase {
            id: "HISTORIC_2000_EID".to_string(),
            description: "Eid al-Fitr 1421 H - January 6, 2000".to_string(),
            calculation_type: CalculationType::Conjunction,
        },
        VB6TestCase {
            id: "MILLENNIUM_2000".to_string(),
            description: "Y2K - January 1, 2000".to_string(),
            calculation_type: CalculationType::Position,
        },
    ]
}

pub fn get_eclipse_test_cases() -> Vec<VB6TestCase> {
    vec![
        VB6TestCase {
            id: "SOLAR_ECLIPSE_2024".to_string(),
            description: "Total Solar Eclipse - April 8, 2024".to_string(),
            calculation_type: CalculationType::Visibility,
        },
        VB6TestCase {
            id: "LUNAR_ECLIPSE_2025".to_string(),
            description: "Total Lunar Eclipse - March 14, 2025".to_string(),
            calculation_type: CalculationType::MoonPhase,
        },
    ]
}

pub fn get_equinox_solstice_test_cases() -> Vec<VB6TestCase> {
    vec![
        VB6TestCase {
            id: "EQUINOX_VERNAL_2024".to_string(),
            description: "Vernal Equinox - March 20, 2024".to_string(),
            calculation_type: CalculationType::Position,
        },
        VB6TestCase {
            id: "SOLSTICE_SUMMER_2024".to_string(),
            description: "Summer Solstice - June 21, 2024".to_string(),
            calculation_type: CalculationType::Position,
        },
        VB6TestCase {
            id: "SOLSTICE_WINTER_2024".to_string(),
            description: "Winter Solstice - December 21, 2024".to_string(),
            calculation_type: CalculationType::Position,
        },
    ]
}

pub fn get_vb6_reference_test_cases() -> Vec<VB6TestCase> {
    vec![
        VB6TestCase {
            id: "VB6_REF_20260217_ACEH".to_string(),
            description: "VB6 Reference - Aceh - Feb 17, 2026".to_string(),
            calculation_type: CalculationType::Visibility,
        },
        VB6TestCase {
            id: "VB6_REF_20260217_SUKABUMI".to_string(),
            description: "VB6 Reference - Pelabuhan Ratu - Feb 17, 2026".to_string(),
            calculation_type: CalculationType::Visibility,
        },
        VB6TestCase {
            id: "VB6_REF_20260217_SEMARANG".to_string(),
            description: "VB6 Reference - Semarang - Feb 17, 2026".to_string(),
            calculation_type: CalculationType::Visibility,
        },
        VB6TestCase {
            id: "VB6_REF_20260217_MATARAM".to_string(),
            description: "VB6 Reference - Mataram - Feb 17, 2026".to_string(),
            calculation_type: CalculationType::Visibility,
        },
    ]
}

pub fn get_all_test_cases() -> Vec<VB6TestCase> {
    let mut all_cases = Vec::new();
    all_cases.extend(get_ramadan_test_cases());
    all_cases.extend(get_eid_test_cases());
    all_cases.extend(get_historical_test_cases());
    all_cases.extend(get_eclipse_test_cases());
    all_cases.extend(get_equinox_solstice_test_cases());
    all_cases.extend(get_vb6_reference_test_cases());
    all_cases
}

pub fn get_test_cases_by_tag(_tag: &str) -> Vec<VB6TestCase> {
    get_all_test_cases()
}

pub fn get_test_cases_by_year(year: i32) -> Vec<VB6TestCase> {
    get_all_test_cases()
        .into_iter()
        .filter(|tc| tc.description.contains(&year.to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ramadan_cases_count() {
        let cases = get_ramadan_test_cases();
        assert_eq!(cases.len(), 3);
    }

    #[test]
    fn test_eid_cases_count() {
        let cases = get_eid_test_cases();
        assert_eq!(cases.len(), 3);
    }

    #[test]
    fn test_all_cases_unique() {
        let all = get_all_test_cases();
        let mut ids: Vec<_> = all.iter().map(|c| c.id.clone()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), all.len());
    }

    #[test]
    fn test_sukabumi_test_data() {
        let data = VB6HilalTestData::sukabumi_17_feb_2026();
        assert_eq!(data.location_name, "IIAC Pelabuhan Ratu");
        assert!((data.latitude - (-7.0744)).abs() < 0.0001);
        assert!((data.longitude - 106.5314).abs() < 0.0001);
        assert_eq!(data.year, 2026);
        assert_eq!(data.month, 2);
        assert_eq!(data.day, 17);
        // Verify sunset time: 18:17:21
        assert!((data.sunset_time - 18.2892).abs() < 0.0001);
    }

    #[test]
    fn test_hilal_test_data_count() {
        let data = get_hilal_test_data();
        assert_eq!(data.len(), 1);
    }
}
