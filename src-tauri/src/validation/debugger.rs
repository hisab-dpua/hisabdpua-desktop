//! Discrepancy Debugging System

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::{self, Display};
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DebugLevel {
    Minimal,
    Standard,
    Detailed,
    Verbose,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebugLogEntry {
    pub timestamp: String,
    pub level: String,
    pub category: String,
    pub message: String,
    pub data: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepComparison {
    pub step_number: usize,
    pub step_name: String,
    pub vb6_intermediate: Option<f64>,
    pub rust_intermediate: Option<f64>,
    pub difference: f64,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscrepancyReport {
    pub test_id: String,
    pub test_description: String,
    pub calculation_type: String,
    pub vb6_final: f64,
    pub rust_final: f64,
    pub total_difference: f64,
    pub tolerance: f64,
    pub exceeds_tolerance: bool,
    pub step_comparisons: Vec<StepComparison>,
    pub contributing_factors: Vec<String>,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoordinateDiff {
    pub coordinate_name: String,
    pub vb6_value: f64,
    pub rust_value: f64,
    pub difference: f64,
    pub unit: String,
    pub visual_representation: String,
}

pub struct VB6DiscrepancyDebugger {
    debug_level: DebugLevel,
    logs: Vec<DebugLogEntry>,
    step_counter: usize,
}

impl VB6DiscrepancyDebugger {
    pub fn new() -> Self {
        Self {
            debug_level: DebugLevel::Standard,
            logs: Vec::new(),
            step_counter: 0,
        }
    }

    pub fn with_level(level: DebugLevel) -> Self {
        Self {
            debug_level: level,
            logs: Vec::new(),
            step_counter: 0,
        }
    }

    pub fn set_debug_level(&mut self, level: DebugLevel) {
        self.debug_level = level;
    }

    pub fn log(&mut self, level: DebugLevel, category: &str, message: &str) {
        if level as usize <= self.debug_level as usize {
            let entry = DebugLogEntry {
                timestamp: chrono::Utc::now().to_rfc3339(),
                level: format!("{:?}", level),
                category: category.to_string(),
                message: message.to_string(),
                data: None,
            };
            self.logs.push(entry);
        }
    }

    pub fn log_data(
        &mut self,
        level: DebugLevel,
        category: &str,
        message: &str,
        data: HashMap<String, serde_json::Value>,
    ) {
        if level as usize <= self.debug_level as usize {
            let entry = DebugLogEntry {
                timestamp: chrono::Utc::now().to_rfc3339(),
                level: format!("{:?}", level),
                category: category.to_string(),
                message: message.to_string(),
                data: Some(data),
            };
            self.logs.push(entry);
        }
    }

    pub fn start_step(&mut self, name: &str) {
        self.step_counter += 1;
        self.log(
            DebugLevel::Detailed,
            "STEP",
            &format!("Step {}: {}", self.step_counter, name),
        );
    }

    pub fn record_intermediate(
        &mut self,
        name: &str,
        vb6_value: f64,
        rust_value: f64,
        notes: Option<&str>,
    ) {
        let diff = (vb6_value - rust_value).abs();
        let mut data = HashMap::new();
        data.insert("vb6_value".to_string(), serde_json::json!(vb6_value));
        data.insert("rust_value".to_string(), serde_json::json!(rust_value));
        data.insert("difference".to_string(), serde_json::json!(diff));

        self.log_data(
            DebugLevel::Verbose,
            "INTERMEDIATE",
            &format!(
                "{}: VB6={:.8}, Rust={:.8}, Diff={:.8}",
                name, vb6_value, rust_value, diff
            ),
            data,
        );

        if let Some(note) = notes {
            self.log(DebugLevel::Verbose, "NOTE", note);
        }
    }

    pub fn create_discrepancy_report(
        &self,
        test_id: &str,
        description: &str,
        calc_type: &str,
        vb6_final: f64,
        rust_final: f64,
        tolerance: f64,
    ) -> DiscrepancyReport {
        let diff = (vb6_final - rust_final).abs();
        let exceeds = diff > tolerance;

        DiscrepancyReport {
            test_id: test_id.to_string(),
            test_description: description.to_string(),
            calculation_type: calc_type.to_string(),
            vb6_final,
            rust_final,
            total_difference: diff,
            tolerance,
            exceeds_tolerance: exceeds,
            step_comparisons: Vec::new(),
            contributing_factors: Vec::new(),
            recommendations: Vec::new(),
        }
    }

    pub fn analyze_contributing_factors(&self, report: &mut DiscrepancyReport) {
        let factors = vec![
            "Delta T calculation difference",
            "Julian Day conversion method",
            "Trigonometric function precision",
            "Rounding in intermediate steps",
            "Time zone handling",
            "Coordinate system convention",
            "Refraction model difference",
            "Parallax correction method",
        ];
        report.contributing_factors = factors.into_iter().map(|s| s.to_string()).collect();
    }

    pub fn add_recommendations(&self, report: &mut DiscrepancyReport) {
        if report.exceeds_tolerance {
            report.recommendations = vec![
                "Check delta T value used in both calculations".to_string(),
                "Verify Julian Day conversion formula".to_string(),
                "Compare intermediate values step by step".to_string(),
                "Review trigonometric function implementations".to_string(),
                "Check for rounding errors in intermediate calculations".to_string(),
            ];
        } else {
            report.recommendations =
                vec!["Results are within tolerance - no action needed".to_string()];
        }
    }

    pub fn create_coordinate_diff(
        &self,
        name: &str,
        vb6: f64,
        rust: f64,
        unit: &str,
    ) -> CoordinateDiff {
        let diff = (vb6 - rust).abs();
        let _bars = (diff * 100.0).min(50.0) as usize;
        let visual = format!("|{:─<50}| {:.4} {}", "", diff, unit);

        CoordinateDiff {
            coordinate_name: name.to_string(),
            vb6_value: vb6,
            rust_value: rust,
            difference: diff,
            unit: unit.to_string(),
            visual_representation: visual,
        }
    }

    pub fn export_logs_json(&self, path: &Path) -> io::Result<()> {
        let json = serde_json::to_string_pretty(&self.logs)?;
        let mut file = File::create(path)?;
        file.write_all(json.as_bytes())?;
        Ok(())
    }

    pub fn export_logs_text(&self, path: &Path) -> io::Result<()> {
        let mut file = File::create(path)?;
        writeln!(file, "VB6-Rust Comparison Debug Log")?;
        writeln!(file, "================================\n")?;

        for entry in &self.logs {
            writeln!(
                file,
                "[{}] [{}] {}: {}",
                entry.timestamp, entry.level, entry.category, entry.message
            )?;
        }

        Ok(())
    }

    pub fn get_logs(&self) -> &Vec<DebugLogEntry> {
        &self.logs
    }

    pub fn clear_logs(&mut self) {
        self.logs.clear();
        self.step_counter = 0;
    }

    pub fn print_summary(&self) {
        println!("\n=== Debug Summary ===");
        println!("Total log entries: {}", self.logs.len());
    }
}

impl Default for VB6DiscrepancyDebugger {
    fn default() -> Self {
        Self::new()
    }
}

pub struct VisualDiffFormatter;

impl VisualDiffFormatter {
    pub fn format_bar(diff: f64, max_diff: f64, width: usize) -> String {
        let ratio = (diff / max_diff).min(1.0);
        let filled = (ratio * width as f64) as usize;
        let empty = width - filled;
        format!("[{}{}] {:.4}", "#".repeat(filled), " ".repeat(empty), diff)
    }

    pub fn format_coordinate_comparison(name: &str, vb6: f64, rust: f64, unit: &str) -> String {
        let diff = (vb6 - rust).abs();
        format!(
            "{}: VB6={:.6} {}, Rust={:.6} {}, Diff={:.6}",
            name, vb6, unit, rust, unit, diff
        )
    }

    pub fn format_percentage_diff(vb6: f64, rust: f64) -> String {
        if vb6.abs() < 1e-10 {
            return "N/A (VB6 value is zero)".to_string();
        }
        let pct = ((vb6 - rust).abs() / vb6.abs()) * 100.0;
        format!("{:.6}%", pct)
    }
}

pub struct ComparisonReportExporter;

impl ComparisonReportExporter {
    pub fn export_json(report: &DiscrepancyReport, path: &Path) -> io::Result<()> {
        let json = serde_json::to_string_pretty(report)?;
        let mut file = File::create(path)?;
        file.write_all(json.as_bytes())?;
        Ok(())
    }

    pub fn export_text(report: &DiscrepancyReport, path: &Path) -> io::Result<()> {
        let mut file = File::create(path)?;

        writeln!(file, "VB6-Rust Discrepancy Report")?;
        writeln!(file, "===========================\n")?;
        writeln!(file, "Test ID: {}", report.test_id)?;
        writeln!(file, "Description: {}", report.test_description)?;
        writeln!(file, "Calculation Type: {}\n", report.calculation_type)?;
        writeln!(file, "Results:")?;
        writeln!(file, "  VB6 Final:  {:.8}", report.vb6_final)?;
        writeln!(file, "  Rust Final: {:.8}", report.rust_final)?;
        writeln!(file, "  Difference: {:.8}", report.total_difference)?;
        writeln!(file, "  Tolerance:  {:.8}", report.tolerance)?;
        writeln!(file, "  Exceeds:    {}\n", report.exceeds_tolerance)?;

        Ok(())
    }
}

impl Display for DiscrepancyReport {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "Discrepancy Report: {}", self.test_id)?;
        writeln!(
            f,
            "  VB6: {:.8}, Rust: {:.8}",
            self.vb6_final, self.rust_final
        )?;
        writeln!(
            f,
            "  Diff: {:.8}, Tolerance: {:.8}",
            self.total_difference, self.tolerance
        )?;
        writeln!(f, "  Exceeds: {}", self.exceeds_tolerance)?;
        Ok(())
    }
}

impl Display for CoordinateDiff {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{}: VB6={:.6}, Rust={:.6}, Diff={:.6} {}",
            self.coordinate_name, self.vb6_value, self.rust_value, self.difference, self.unit
        )?;
        writeln!(f, "\n  Visual: {}", self.visual_representation)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_debugger_creation() {
        let debugger = VB6DiscrepancyDebugger::new();
        assert_eq!(debugger.get_logs().len(), 0);
    }

    #[test]
    fn test_debugger_logging() {
        let mut debugger = VB6DiscrepancyDebugger::with_level(DebugLevel::Verbose);
        debugger.log(DebugLevel::Verbose, "TEST", "Test message");
        assert_eq!(debugger.get_logs().len(), 1);
    }

    #[test]
    fn test_discrepancy_report() {
        let debugger = VB6DiscrepancyDebugger::new();
        let mut report = debugger.create_discrepancy_report(
            "test_001",
            "Test calculation",
            "POSITION",
            281.05,
            281.06,
            0.1,
        );

        assert!((report.total_difference - 0.01).abs() < 1e-10);
        assert!(!report.exceeds_tolerance);
    }

    #[test]
    fn test_visual_diff_formatter() {
        let bar = VisualDiffFormatter::format_bar(0.5, 1.0, 20);
        assert!(bar.contains("#"));
    }

    #[test]
    fn test_coordinate_diff() {
        let debugger = VB6DiscrepancyDebugger::new();
        let diff = debugger.create_coordinate_diff("Sun RA", 281.05, 281.06, "degrees");
        assert!((diff.difference - 0.01).abs() < 1e-10);
    }
}
