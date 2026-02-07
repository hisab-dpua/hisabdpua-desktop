/// VB6-style k calculation (EXACT PORT from VB6 Astronomy.bas nilai_K function)
pub fn calculate_k_vb6(year: i32, month: u8, day: f64, phase: f64) -> f64 {
    let jd_date = crate::calendar::gregorian_to_jd(&crate::GregorianDate { year, month, day });
    let jd_dec31_prev = crate::calendar::gregorian_to_jd(&crate::GregorianDate {
        year: year - 1,
        month: 12,
        day: 31.0,
    });
    let tahun = year as f64 + (jd_date - jd_dec31_prev) / 365.25;
    ((tahun - 2000.0) * 12.3685).round() + phase
}

pub fn calculate_t_vb6(year: i32, month: u8, day: f64, phase: f64) -> f64 {
    calculate_k_vb6(year, month, day, phase) / 1236.85
}

/// Debug version with detailed output
pub fn debug_new_moon_calculation(year: i32, month: u8, day: f64) {
    println!(
        "\n=== Debug New Moon Calculation for Day {:.0}, Month {}, Year {} ===",
        day, month, year
    );

    let k = calculate_k_vb6(year, month, day, 0.0);
    let t = calculate_t_vb6(year, month, day, 0.0);
    println!("k = {:.6}", k);
    println!("T = {:.10}", t);

    // Calculate M, M1, F, Omega
    let m = 2.5534 + 29.10535670 * k - 0.0000014 * t.powi(2) - 0.00000011 * t.powi(3);
    let m_norm = m.rem_euclid(360.0);
    println!("M = {:.6} degrees", m_norm);

    let m1 = 201.5643 + 385.81693528 * k + 0.0107582 * t.powi(2) + 0.00001238 * t.powi(3)
        - 0.000000058 * t.powi(4);
    let m1_norm = m1.rem_euclid(360.0);
    println!("M1 = {:.6} degrees", m1_norm);

    let f = 160.7108 + 390.67050284 * k - 0.0016118 * t.powi(2) - 0.00000227 * t.powi(3)
        + 0.000000011 * t.powi(4);
    let f_norm = f.rem_euclid(360.0);
    println!("F = {:.6} degrees", f_norm);

    let omega = 124.7746 - 1.56375588 * k + 0.0020672 * t.powi(2) + 0.00000215 * t.powi(3);
    let omega_norm = omega.rem_euclid(360.0);
    println!("Omega = {:.6} degrees", omega_norm);

    // Eccentricity
    let e = 1.0 - 0.002516 * t - 0.0000074 * t.powi(2);
    println!("E = {:.10}", e);

    // JDE initial
    let jde_initial = 2451550.09765 + 29.530588853 * k + 0.0001337 * t.powi(2)
        - 0.00000015 * t.powi(3)
        + 0.00000000073 * t.powi(4);
    println!("\nJDE initial (TT) = {:.10}", jde_initial);

    // Convert to date
    let jd_for_date = jde_initial + 0.5; // Convert to JD at noon
    let result = crate::calendar::jd_to_gregorian(jd_for_date);
    println!("JDE initial corresponds to: {:?}", result);

    // Corrections
    let m_rad = m_norm.to_radians();
    let m1_rad = m1_norm.to_radians();
    let f_rad = f_norm.to_radians();
    let omega_rad = omega_norm.to_radians();

    let mut correction = 0.0;
    // VB6 KoreksiNewMoon - EXACT PORT from Corrections.bas lines 549-575

    // Term-by-term debug
    let term1 = -0.4072 * m1_rad.sin();
    correction += term1;
    println!("Term 1: -0.4072 * sin({:.4}°) = {:.6}", m1_norm, term1);

    let term2 = 0.17241 * e * m_rad.sin();
    correction += term2;
    println!(
        "Term 2: +0.17241 * {:.4} * sin({:.4}°) = {:.6}",
        e, m_norm, term2
    );

    let term3 = 0.01608 * (2.0 * m1_rad).sin();
    correction += term3;
    println!(
        "Term 3: +0.01608 * sin({:.4}°) = {:.6}",
        (2.0 * m1_norm).rem_euclid(360.0),
        term3
    );

    let term4 = 0.01039 * (2.0 * f_rad).sin();
    correction += term4;
    println!(
        "Term 4: +0.01039 * sin({:.4}°) = {:.6}",
        (2.0 * f_norm).rem_euclid(360.0),
        term4
    );

    let term5 = 0.00739 * e * (m1_rad - m_rad).sin();
    correction += term5;
    println!(
        "Term 5: +0.00739 * {:.4} * sin({:.4}°) = {:.6}",
        e,
        (m1_norm - m_norm).rem_euclid(360.0),
        term5
    );

    let term6 = -0.00514 * e * (m1_rad + m_rad).sin();
    correction += term6;
    println!(
        "Term 6: -0.00514 * {:.4} * sin({:.4}°) = {:.6}",
        e,
        (m1_norm + m_norm).rem_euclid(360.0),
        term6
    );
    correction += 0.00208 * e * e * (2.0 * m_rad).sin();
    correction -= 0.00111 * (m1_rad - 2.0 * f_rad).sin();
    correction -= 0.00057 * (m1_rad + 2.0 * f_rad).sin();
    correction += 0.00056 * e * (2.0 * m1_rad + m_rad).sin();
    correction -= 0.00042 * (3.0 * m1_rad).sin();
    correction += 0.00042 * e * (m_rad + 2.0 * f_rad).sin();
    correction += 0.00038 * e * (m_rad - 2.0 * f_rad).sin();
    correction -= 0.00024 * e * (2.0 * m1_rad - m_rad).sin();
    correction -= 0.00017 * omega_rad.sin();
    correction -= 0.00007 * (m1_rad + 2.0 * m_rad).sin();
    correction += 0.00004 * (2.0 * (m1_rad - f_rad)).sin();
    correction += 0.00004 * (3.0 * m_rad).sin();
    correction += 0.00003 * (m1_rad + m_rad - 2.0 * f_rad).sin();
    correction += 0.00003 * (2.0 * (m1_rad + f_rad)).sin();
    correction -= 0.00003 * (m1_rad + m_rad + 2.0 * f_rad).sin();
    correction += 0.00003 * (m1_rad - m_rad + 2.0 * f_rad).sin();
    correction -= 0.00002 * (m1_rad - m_rad - 2.0 * f_rad).sin();
    correction -= 0.00002 * (3.0 * m1_rad + m_rad).sin();
    correction += 0.00002 * (4.0 * m1_rad).sin();

    println!("\nCorrection (KoreksiNewMoon) = {:.10} days", correction);
    println!("Correction in hours = {:.6}", correction * 24.0);

    // Planetary correction
    let cp = calculate_correction_planetary_vb6(year, month, day);
    println!("\nPlanetary correction = {:.10} days", cp);
    println!("Planetary correction in hours = {:.6}", cp * 24.0);

    // Total corrections
    let total_correction = correction + cp;
    println!("\nTotal corrections = {:.10} days", total_correction);
    println!(
        "Total corrections in hours = {:.6}",
        total_correction * 24.0
    );

    // JDEX (with corrections)
    let jdex = jde_initial + total_correction;
    println!("\nJDEX (TT) = {:.10}", jdex);

    // Delta T
    let delta_t = delta_t_vb6(year, month, day);
    println!("\nDelta T = {:.6} seconds", delta_t);
    println!("Delta T = {:.10} days", delta_t / 86400.0);

    // Final JDE (UT)
    let jde_final = jdex - delta_t / 86400.0;
    println!("\nFinal JDE (UT) = {:.10}", jde_final);

    // Convert to date/time
    let jd_for_final = jde_final + 0.5;
    let result_final = crate::calendar::jd_to_gregorian(jd_for_final);
    println!("Final result: {:?}", result_final);

    // Expected value
    // Feb 17, 2026 at 17:01:02 LT = Feb 17, 2026 at 10:01:02 UT
    // JDE = 2461088.5 + 10.017/24 = 2461088.9174
    println!("\nExpected JDE (UT) = 2461088.9174");
    println!("Expected date: Feb 17, 2026 at 10:01:02 UT");
    println!(
        "Difference = {:.10} days = {:.2} hours",
        jde_final - 2461088.9174,
        (jde_final - 2461088.9174) * 24.0
    );
}

fn calculate_correction_planetary_vb6(year: i32, month: u8, day: f64) -> f64 {
    let k = calculate_k_vb6(year, month, day, 0.0);
    let t = calculate_t_vb6(year, month, day, 0.0);

    let a01 = (299.77 + 0.107408 * k - 0.009173 * t.powi(2)).to_radians();
    let a02 = (251.88 + 0.016321 * k).to_radians();
    let a03 = (251.83 + 26.651886 * k).to_radians();
    let a04 = (349.42 + 36.412478 * k).to_radians();
    let a05 = (84.66 + 18.206239 * k).to_radians();
    let a06 = (141.74 + 53.303771 * k).to_radians();
    let a07 = (207.14 + 2.453732 * k).to_radians();
    let a08 = (154.84 + 7.30686 * k).to_radians();
    let a09 = (34.52 + 27.261239 * k).to_radians();
    let a10 = (207.19 + 0.121824 * k).to_radians();
    let a11 = (291.34 + 1.844379 * k).to_radians();
    let a12 = (161.72 + 24.198154 * k).to_radians();
    let a13 = (239.56 + 25.513099 * k).to_radians();
    let a14 = (331.55 + 3.592518 * k).to_radians();

    let mut cp = 0.0;
    cp += 0.000325 * a01.sin();
    cp += 0.000165 * a02.sin();
    cp += 0.000164 * a03.sin();
    cp += 0.000126 * a04.sin();
    cp += 0.000110 * a05.sin();
    cp += 0.000062 * a06.sin();
    cp += 0.000060 * a07.sin();
    cp += 0.000056 * a08.sin();
    cp += 0.000047 * a09.sin();
    cp += 0.000042 * a10.sin();
    cp += 0.000040 * a11.sin();
    cp += 0.000037 * a12.sin();
    cp += 0.000035 * a13.sin();
    cp += 0.000023 * a14.sin();

    cp
}

pub fn delta_t_vb6(year: i32, month: u8, day: f64) -> f64 {
    let jd_date = crate::calendar::gregorian_to_jd(&crate::GregorianDate { year, month, day });
    let jd_dec31_prev = crate::calendar::gregorian_to_jd(&crate::GregorianDate {
        year: year - 1,
        month: 12,
        day: 31.0,
    });
    let m_y = year as f64 + (jd_date - jd_dec31_prev) / 365.25;
    let c = m_y - 2000.0;
    62.92 + 0.32217 * c + 0.005589 * c * c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_debug_feb_2026() {
        debug_new_moon_calculation(2026, 2, 17.0);
    }
}
