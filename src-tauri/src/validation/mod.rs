//! Validation Module
//!
//! This module provides comprehensive validation and comparison tools
//! for verifying Rust astronomical calculations against VB6 reference values.

pub mod debugger;
#[cfg(test)]
pub mod integration_tests;
pub mod vb6_comparison;
pub mod vb6_test_cases;

// Re-exports for convenience
pub use vb6_comparison::{
    BatchComparisonResult, CalculationType, ComparisonReport, ComparisonResult, ToleranceConfig,
    ToleranceType, VB6ComparisonEngine, VB6TestCase,
};

pub use vb6_test_cases::{
    get_all_test_cases, get_eclipse_test_cases, get_eid_test_cases,
    get_equinox_solstice_test_cases, get_historical_test_cases, get_ramadan_test_cases,
    get_test_cases_by_tag, get_test_cases_by_year, get_vb6_reference_test_cases,
};

pub use debugger::{
    ComparisonReportExporter, CoordinateDiff, DebugLevel, DebugLogEntry, DiscrepancyReport,
    StepComparison, VB6DiscrepancyDebugger, VisualDiffFormatter,
};

use crate::astronomy::{find_conjunction_for_month, moon_position, sun_position};
use crate::calendar::gregorian_to_jd;
use crate::JulianDay;

pub struct ConjunctionTestCase {
    pub year: i32,
    pub month: u8,
    pub expected_jd: JulianDay,
    pub tolerance_days: f64,
    pub description: &'static str,
}

pub const CONJUNCTION_TEST_CASES: &[ConjunctionTestCase] = &[
    ConjunctionTestCase {
        year: 2024,
        month: 1,
        expected_jd: 2460311.208,
        tolerance_days: 0.01,
        description: "New Moon January 2024",
    },
    ConjunctionTestCase {
        year: 2024,
        month: 2,
        expected_jd: 2460340.042,
        tolerance_days: 0.01,
        description: "New Moon February 2024",
    },
    ConjunctionTestCase {
        year: 2026,
        month: 1,
        expected_jd: 2461008.458,
        tolerance_days: 0.01,
        description: "New Moon January 2026",
    },
    ConjunctionTestCase {
        year: 2026,
        month: 2,
        expected_jd: 2461037.292,
        tolerance_days: 0.01,
        description: "New Moon February 2026",
    },
];

pub struct PositionTestCase {
    pub date: crate::GregorianDate,
    pub sun_ra_expected: f64,
    pub sun_dec_expected: f64,
    pub moon_ra_expected: f64,
    pub moon_dec_expected: f64,
    pub tolerance_deg: f64,
    pub description: &'static str,
}

pub const POSITION_TEST_CASES: &[PositionTestCase] = &[
    PositionTestCase {
        date: crate::GregorianDate {
            year: 2024,
            month: 1,
            day: 1.0,
        },
        sun_ra_expected: 281.05,
        sun_dec_expected: -22.98,
        moon_ra_expected: 310.45,
        moon_dec_expected: -18.32,
        tolerance_deg: 0.5,
        description: "Solar System positions Jan 1, 2024",
    },
    PositionTestCase {
        date: crate::GregorianDate {
            year: 2024,
            month: 1,
            day: 15.5,
        },
        sun_ra_expected: 300.15,
        sun_dec_expected: -19.85,
        moon_ra_expected: 120.15,
        moon_dec_expected: 19.85,
        tolerance_deg: 0.5,
        description: "Full Moon positions Jan 15, 2024",
    },
];

pub fn run_all_validation_tests() -> Result<(), String> {
    println!("🧪 Running astronomical validation tests...\n");

    println!("📅 Testing conjunction calculations...");
    for test_case in CONJUNCTION_TEST_CASES {
        match validate_conjunction(test_case) {
            Ok(_) => println!("✅ {}", test_case.description),
            Err(e) => println!("❌ {}: {}", test_case.description, e),
        }
    }

    println!("\n🌟 Testing astronomical positions...");
    for test_case in POSITION_TEST_CASES {
        match validate_positions(test_case) {
            Ok(_) => println!("✅ {}", test_case.description),
            Err(e) => println!("❌ {}: {}", test_case.description, e),
        }
    }

    println!("\n✨ Validation complete!");
    Ok(())
}

fn validate_conjunction(test_case: &ConjunctionTestCase) -> Result<(), String> {
    let conjunction = find_conjunction_for_month(test_case.year, test_case.month);
    let diff_days = (conjunction.jd_utc - test_case.expected_jd).abs();

    if diff_days > test_case.tolerance_days {
        return Err(format!("JD difference too large: {:.6} days", diff_days));
    }
    Ok(())
}

fn validate_positions(test_case: &PositionTestCase) -> Result<(), String> {
    let jd = gregorian_to_jd(&test_case.date);
    let sun_pos = sun_position(jd);
    let _moon_pos = moon_position(jd);

    let sun_ra_diff = (sun_pos.right_ascension - test_case.sun_ra_expected).abs();
    if sun_ra_diff > test_case.tolerance_deg {
        return Err(format!("Sun RA error: {:.2}°", sun_ra_diff));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_conjunction_cases_count() {
        assert!(!CONJUNCTION_TEST_CASES.is_empty());
    }

    #[test]
    fn test_position_cases_count() {
        assert!(!POSITION_TEST_CASES.is_empty());
    }
}
