//! VB6-to-Rust Verification Framework

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::Display;
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CalculationType {
    JulianDay,
    Position,
    Conjunction,
    Visibility,
    DeltaT,
    PrayerTimes,
    MoonPhase,
    CrescentWidth,
    Arcv,
}

#[derive(Debug, Clone)]
pub struct ToleranceConfig {
    pub position_arcmin: f64,
    pub visibility_deg: f64,
    pub conjunction_days: f64,
    pub jd_seconds: f64,
    pub time_minutes: f64,
}

impl Default for ToleranceConfig {
    fn default() -> Self {
        Self {
            position_arcmin: 1.0,
            visibility_deg: 0.01,
            conjunction_days: 1.0 / 1440.0,
            jd_seconds: 0.5,
            time_minutes: 1.0,
        }
    }
}

impl ToleranceConfig {
    pub fn get_tolerance(&self, calc_type: CalculationType) -> f64 {
        match calc_type {
            CalculationType::JulianDay => self.jd_seconds / 86400.0,
            CalculationType::Position => self.position_arcmin / 60.0,
            CalculationType::Conjunction => self.conjunction_days,
            CalculationType::Visibility => self.visibility_deg,
            CalculationType::DeltaT => 0.5,
            CalculationType::PrayerTimes => self.time_minutes / 1440.0,
            CalculationType::MoonPhase => 0.01,
            CalculationType::CrescentWidth => 0.1,
            CalculationType::Arcv => self.visibility_deg,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonResult {
    pub test_name: String,
    pub vb6_value: f64,
    pub rust_value: f64,
    pub difference: f64,
    pub tolerance: f64,
    pub is_within_tolerance: bool,
    pub details: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchComparisonResult {
    pub total_tests: usize,
    pub passed: usize,
    pub failed: usize,
    pub results: Vec<ComparisonResult>,
    pub summary: String,
}

impl BatchComparisonResult {
    pub fn pass_rate(&self) -> f64 {
        if self.total_tests == 0 {
            0.0
        } else {
            self.passed as f64 / self.total_tests as f64 * 100.0
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VB6TestCase {
    pub id: String,
    pub description: String,
    pub calculation_type: CalculationType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonReport {
    pub generated_at: String,
    pub framework_version: String,
    pub test_cases_count: usize,
    pub overall_pass_rate: f64,
    pub results_by_category: HashMap<String, BatchComparisonResult>,
    pub failed_tests: Vec<ComparisonResult>,
    pub recommendations: Vec<String>,
}

pub struct VB6ComparisonEngine {
    tolerance: ToleranceConfig,
    results: Vec<ComparisonResult>,
}

impl VB6ComparisonEngine {
    pub fn new() -> Self {
        Self {
            tolerance: ToleranceConfig::default(),
            results: Vec::new(),
        }
    }

    pub fn with_tolerance(tolerance: ToleranceConfig) -> Self {
        Self {
            tolerance,
            results: Vec::new(),
        }
    }

    pub fn get_tolerance(&self) -> &ToleranceConfig {
        &self.tolerance
    }

    pub fn compare_value(
        &self,
        test_name: &str,
        vb6_value: f64,
        rust_value: f64,
        calc_type: CalculationType,
        details: Option<&str>,
    ) -> ComparisonResult {
        let tolerance = self.tolerance.get_tolerance(calc_type);
        let difference = (vb6_value - rust_value).abs();
        let is_within = difference <= tolerance;

        ComparisonResult {
            test_name: test_name.to_string(),
            vb6_value,
            rust_value,
            difference,
            tolerance,
            is_within_tolerance: is_within,
            details: details.map(|s| s.to_string()),
        }
    }

    pub fn run_all_tests(
        &self,
        test_cases: &[(&str, f64, f64, CalculationType)],
    ) -> BatchComparisonResult {
        let mut results = Vec::new();
        for (name, vb6, rust, calc_type) in test_cases {
            let result = self.compare_value(name, *vb6, *rust, *calc_type, None);
            results.push(result);
        }
        let total = results.len();
        let passed = results.iter().filter(|r| r.is_within_tolerance).count();
        BatchComparisonResult {
            total_tests: total,
            passed,
            failed: total - passed,
            results,
            summary: format!("Passed: {}/{}", passed, total),
        }
    }

    pub fn set_tolerance(&mut self, tolerance: ToleranceType, value: f64) {
        match tolerance {
            ToleranceType::PositionArcmin => self.tolerance.position_arcmin = value,
            ToleranceType::VisibilityDeg => self.tolerance.visibility_deg = value,
            ToleranceType::ConjunctionMinutes => self.tolerance.conjunction_days = value / 1440.0,
            ToleranceType::JDSeconds => self.tolerance.jd_seconds = value,
            ToleranceType::TimeMinutes => self.tolerance.time_minutes = value,
        }
    }

    pub fn export_json(&self, results: &BatchComparisonResult, path: &Path) -> io::Result<()> {
        let json = serde_json::to_string_pretty(results)?;
        let mut file = File::create(path)?;
        file.write_all(json.as_bytes())?;
        Ok(())
    }

    pub fn export_csv(&self, results: &BatchComparisonResult, path: &Path) -> io::Result<()> {
        let mut file = File::create(path)?;
        writeln!(
            file,
            "Test Name,VB6 Value,Rust Value,Difference,Tolerance,Status"
        )?;
        for result in &results.results {
            let status = if result.is_within_tolerance {
                "PASS"
            } else {
                "FAIL"
            };
            writeln!(
                file,
                "{},{},{},{},{},{}",
                result.test_name,
                result.vb6_value,
                result.rust_value,
                result.difference,
                result.tolerance,
                status
            )?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ToleranceType {
    PositionArcmin,
    VisibilityDeg,
    ConjunctionMinutes,
    JDSeconds,
    TimeMinutes,
}

impl Default for VB6ComparisonEngine {
    fn default() -> Self {
        Self::new()
    }
}

pub mod angular {
    pub fn deg_to_arcmin(deg: f64) -> f64 {
        deg * 60.0
    }
    pub fn arcmin_to_deg(arcmin: f64) -> f64 {
        arcmin / 60.0
    }
    pub fn deg_to_arcsec(deg: f64) -> f64 {
        deg * 3600.0
    }
    pub fn arcsec_to_deg(arcsec: f64) -> f64 {
        arcsec / 3600.0
    }
    pub fn hours_to_deg(hours: f64) -> f64 {
        hours * 15.0
    }
    pub fn deg_to_hours(deg: f64) -> f64 {
        deg / 15.0
    }
    pub fn format_dms(deg: f64) -> String {
        let sign = if deg < 0.0 { "-" } else { "" };
        let abs_deg = deg.abs();
        let d = abs_deg.floor() as i64;
        let m_float = (abs_deg - d as f64) * 60.0;
        let m = m_float.floor() as i64;
        let s = (m_float - m as f64) * 60.0;
        format!("{}{}° {}' {:.2}\"", sign, d, m, s)
    }
    pub fn format_hms(deg: f64) -> String {
        let hours = deg / 15.0;
        let h = hours.floor() as i64;
        let m_float = (hours - h as f64) * 60.0;
        let m = m_float.floor() as i64;
        let s = (m_float - m as f64) * 60.0;
        format!("{}h {}m {:.2}s", h, m, s)
    }
}

impl Display for ComparisonResult {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let status = if self.is_within_tolerance {
            "PASS"
        } else {
            "FAIL"
        };
        write!(
            f,
            "{} | {}: VB6={:.6}, Rust={:.6}, Diff={:.6}",
            status, self.test_name, self.vb6_value, self.rust_value, self.difference
        )
    }
}

impl Display for BatchComparisonResult {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        writeln!(f, "{}", self.summary)?;
        writeln!(f, "Passed: {}, Failed: {}", self.passed, self.failed)?;
        for result in &self.results {
            if !result.is_within_tolerance {
                writeln!(f, "  {}", result)?;
            }
        }
        Ok(())
    }
}
