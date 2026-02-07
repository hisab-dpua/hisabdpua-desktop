//! VB6-Rust Integration Tests

#[cfg(test)]
mod vb6_comparison_tests {
    use crate::validation::CalculationType;
    use crate::validation::ToleranceConfig;
    use crate::validation::VB6ComparisonEngine;

    #[test]
    fn test_engine_creation() {
        let engine = VB6ComparisonEngine::new();
        assert_eq!(engine.get_tolerance().position_arcmin, 1.0);
    }

    #[test]
    fn test_custom_tolerance() {
        let tolerance = ToleranceConfig {
            position_arcmin: 2.0,
            ..Default::default()
        };
        let engine = VB6ComparisonEngine::with_tolerance(tolerance);
        assert_eq!(engine.get_tolerance().position_arcmin, 2.0);
    }

    #[test]
    fn test_value_comparison() {
        let engine = VB6ComparisonEngine::new();
        let result = engine.compare_value(
            "test_position",
            281.05,
            281.04,
            CalculationType::Position,
            None,
        );
        assert!(result.is_within_tolerance);
    }

    #[test]
    fn test_value_comparison_failure() {
        let engine = VB6ComparisonEngine::new();
        let result = engine.compare_value(
            "test_position",
            281.05,
            285.0,
            CalculationType::Position,
            None,
        );
        assert!(!result.is_within_tolerance);
    }

    #[test]
    fn test_default_tolerance_values() {
        let tolerance = ToleranceConfig::default();
        assert!((tolerance.get_tolerance(CalculationType::Position) - 1.0 / 60.0).abs() < 1e-10);
    }

    #[test]
    fn test_deg_to_arcmin() {
        use crate::validation::vb6_comparison::angular::deg_to_arcmin;
        assert!((deg_to_arcmin(1.0) - 60.0).abs() < 1e-10);
    }

    #[test]
    fn test_hours_to_deg() {
        use crate::validation::vb6_comparison::angular::hours_to_deg;
        assert!((hours_to_deg(1.0) - 15.0).abs() < 1e-10);
    }
}

#[cfg(test)]
mod vb6_test_case_tests {
    use crate::validation::vb6_test_cases::*;

    #[test]
    fn test_ramadan_cases_exist() {
        let cases = get_ramadan_test_cases();
        assert!(!cases.is_empty());
    }

    #[test]
    fn test_eid_cases_exist() {
        let cases = get_eid_test_cases();
        assert!(!cases.is_empty());
    }

    #[test]
    fn test_all_cases_unique() {
        let all = get_all_test_cases();
        let mut ids: Vec<_> = all.iter().map(|c| c.id.clone()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), all.len());
    }
}

#[cfg(test)]
mod debugger_tests {
    use crate::validation::DebugLevel;
    use crate::validation::VB6DiscrepancyDebugger;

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
}

#[cfg(test)]
mod feature_tests {
    use crate::validation::CalculationType;
    use crate::validation::VB6ComparisonEngine;

    #[test]
    fn test_all_calculation_types() {
        let types = vec![
            CalculationType::JulianDay,
            CalculationType::Position,
            CalculationType::Conjunction,
            CalculationType::Visibility,
        ];
        let engine = VB6ComparisonEngine::new();
        let tolerance = engine.get_tolerance();
        for calc_type in types {
            let tol = tolerance.get_tolerance(calc_type);
            assert!(tol >= 0.0);
        }
    }
}

#[cfg(test)]
mod ci_cd_tests {
    use crate::validation::vb6_test_cases::get_all_test_cases;
    use crate::validation::CalculationType;
    use crate::validation::VB6ComparisonEngine;
    use std::time::Instant;

    #[test]
    fn pre_commit_quick_validation() {
        let engine = VB6ComparisonEngine::new();
        let result = engine.compare_value(
            "sanity_check",
            281.05,
            281.05,
            CalculationType::Position,
            None,
        );
        assert!(result.is_within_tolerance);
    }

    #[test]
    fn performance_benchmark_smoke() {
        let start = Instant::now();
        let engine = VB6ComparisonEngine::new();
        let cases = get_all_test_cases();
        assert!(!cases.is_empty());
        let _results = engine.run_all_tests(&[
            ("test1", 100.0, 100.01, CalculationType::Position),
            ("test2", 200.0, 200.02, CalculationType::Position),
        ]);
        let duration = start.elapsed();
        assert!(duration.as_secs() < 60);
    }
}
