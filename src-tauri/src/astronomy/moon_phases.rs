//! Jean Meeus Chapter 47 - Phases of the Moon
//! Exact port dari VB6 Astronomy.bas, Corrections.bas, Astro.bas, JeanMeeus.bas
//! untuk perhitungan new moon yang akurat

use std::f64::consts::PI;

/// Convert degrees to radians
fn deg2rad(deg: f64) -> f64 {
    deg * PI / 180.0
}

/// VB6 YMD2JD - Convert Year, Month, Day to Julian Day
/// Reference: Astronomical Algorithm, hal. 61
fn ymd2jd(year: i32, month: u8, day: f64) -> f64 {
    let mut y = year;
    let mut m = month as i32;

    let aa = 10000.0 * y as f64 + 100.0 * m as f64 + day;

    if m < 3 {
        m += 12;
        y -= 1;
    }

    let b = if aa <= 15821004.99999 {
        0.0
    } else {
        let a = (y as f64 / 100.0).floor();
        2.0 - a + (a / 4.0).floor()
    };

    (365.25 * (y + 4716) as f64).floor() + (30.6001 * (m + 1) as f64).floor() + day + b - 1524.5
}

/// VB6 nilai_K - Calculate k (lunation number)
/// k mengindikasikan new moon yang ke k dihitung sejak awal tahun 2000
/// Reference: Astronomical Algorithm, Jean Meeus, hal. 320
///
/// BUG FIX: Must use Dec 31 of PREVIOUS year (YMD2JD(Year, 1, 0) in VB6)
/// Not Jan 1 of current year!
fn calculate_k(year: i32, month: u8, day: f64, phase: f64) -> f64 {
    let jd = ymd2jd(year, month, day);
    // VB6: YMD2JD(Year, 1, 0) = JD of Dec 31 of PREVIOUS year
    // Note: In VB6, "January 0" means December 31 of the previous year
    let jd_dec31_prev = ymd2jd(year - 1, 12, 31.0);

    // VB6: Tahun = Year + (JD - JD_Dec31_prev) / 365.25
    let tahun = year as f64 + (jd - jd_dec31_prev) / 365.25;

    // VB6: nilai_K = Round((Tahun - 2000#) * 12.3685) + Fase
    ((tahun - 2000.0) * 12.3685).round() + phase
}

/// VB6 nilai_T - Calculate T (time in Julian centuries)
/// Reference: Astronomical Algorithm, Jean Meeus, hal. 320
fn calculate_t(year: i32, month: u8, day: f64, phase: f64) -> f64 {
    let k = calculate_k(year, month, day, phase);
    k / 1236.85
}

/// VB6 nilai_E - Calculate E (eccentricity correction factor)
/// Reference: Astronomical Algorithm, Jean Meeus, hal. 308
fn calculate_e(year: i32, month: u8, day: f64, phase: f64) -> f64 {
    let t = calculate_t(year, month, day, phase);
    1.0 - 0.002516 * t - 0.0000074 * t.powi(2)
}

/// VB6 nilai_M - Sun's mean anomaly at time JDE
/// Reference: Astronomical Algorithm, Jean Meeus, hal. 320
fn calculate_m(year: i32, month: u8, day: f64, phase: f64) -> f64 {
    let k = calculate_k(year, month, day, phase);
    let t = calculate_t(year, month, day, phase);
    // VB6: nilai_M = 2.5534 + 29.10535669 * k - 0.0000218 * T ^ 2 - 0.00000011 * T ^ 3
    2.5534 + 29.10535669 * k - 0.0000218 * t.powi(2) - 0.00000011 * t.powi(3)
}

/// VB6 nilai_M1 - Moon's mean anomaly at time JDE
/// Reference: Astronomical Algorithm, Jean Meeus, hal. 320
fn calculate_m1(year: i32, month: u8, day: f64, phase: f64) -> f64 {
    let k = calculate_k(year, month, day, phase);
    let t = calculate_t(year, month, day, phase);
    // VB6: nilai_M1 = 201.5643 + 385.81693528 * k + 0.0107438 * T ^ 2 + 0.00001239 * T ^ 3 - 0.000000058 * T ^ 4
    201.5643 + 385.81693528 * k + 0.0107438 * t.powi(2) + 0.00001239 * t.powi(3)
        - 0.000000058 * t.powi(4)
}

/// VB6 nilai_F - Moon's argument of latitude at time JDE
/// Reference: Astronomical Algorithm, Jean Meeus, hal. 320
fn calculate_f(year: i32, month: u8, day: f64, phase: f64) -> f64 {
    let k = calculate_k(year, month, day, phase);
    let t = calculate_t(year, month, day, phase);
    // VB6: nilai_F = 160.7108 + 390.67050274 * k - 0.0016341 * T ^ 2 - 0.00000227 * T ^ 3 + 0.000000011 * T ^ 4
    160.7108 + 390.67050274 * k - 0.0016341 * t.powi(2) - 0.00000227 * t.powi(3)
        + 0.000000011 * t.powi(4)
}

/// VB6 nilai_O - Longitude of the ascending node of the lunar orbit
/// Reference: Astronomical Algorithm, Jean Meeus, hal. 320
fn calculate_omega(year: i32, month: u8, day: f64, phase: f64) -> f64 {
    let k = calculate_k(year, month, day, phase);
    let t = calculate_t(year, month, day, phase);
    // VB6: nilai_O = 124.7746 - 1.5637558 * k + 0.0020691 * T ^ 2 + 0.00000215 * T ^ 3
    124.7746 - 1.5637558 * k + 0.0020691 * t.powi(2) + 0.00000215 * t.powi(3)
}

/// VB6 nilai_JDE - Julian Ephemeris Day saat terjadinya fase-fase bulan
/// Reference: Astronomical Algorithm, Jean Meeus, hal. 319
fn calculate_jde_initial(year: i32, month: u8, day: f64, phase: f64) -> f64 {
    let k = calculate_k(year, month, day, phase);
    let t = calculate_t(year, month, day, phase);
    // VB6: nilai_JDE = 2451550.09765 + 29.530588853 * k + 0.0001337 * T ^ 2 - 0.00000015 * T ^ 3 + 0.00000000073 * T ^ 4
    2451550.09765 + 29.530588853 * k + 0.0001337 * t.powi(2) - 0.00000015 * t.powi(3)
        + 0.00000000073 * t.powi(4)
}

/// VB6 KoreksiNewMoon - Koreksi untuk New Moon
/// Reference: Astronomical Algorithm, Jean Meeus, hal. 321 dan 322
fn correction_new_moon(year: i32, month: u8, day: f64) -> f64 {
    let e = calculate_e(year, month, day, 0.0);
    let m = deg2rad(calculate_m(year, month, day, 0.0));
    let m1 = deg2rad(calculate_m1(year, month, day, 0.0));
    let f = deg2rad(calculate_f(year, month, day, 0.0));
    let o = deg2rad(calculate_omega(year, month, day, 0.0));

    let mut df = 0.0;
    df -= 0.4072 * m1.sin();
    df += 0.17241 * e * m.sin();
    df += 0.01608 * (2.0 * m1).sin();
    df += 0.01039 * (2.0 * f).sin();
    df += 0.00739 * e * (m1 - m).sin();
    df -= 0.00514 * e * (m1 + m).sin();
    df += 0.00208 * e * e * (2.0 * m).sin();
    df -= 0.00111 * (m1 - 2.0 * f).sin();
    df -= 0.00057 * (m1 + 2.0 * f).sin();
    df += 0.00056 * e * (2.0 * m1 + m).sin();
    df -= 0.00042 * (3.0 * m1).sin();
    df += 0.00042 * e * (m + 2.0 * f).sin();
    df += 0.00038 * e * (m - 2.0 * f).sin();
    df -= 0.00024 * e * (2.0 * m1 - m).sin();
    df -= 0.00017 * o.sin();
    df -= 0.00007 * (m1 + 2.0 * m).sin();
    df += 0.00004 * (2.0 * (m1 - f)).sin();
    df += 0.00004 * (3.0 * m).sin();
    df += 0.00003 * (m1 + m - 2.0 * f).sin();
    df += 0.00003 * (2.0 * (m1 + f)).sin();
    df -= 0.00003 * (m1 + m + 2.0 * f).sin();
    df += 0.00003 * (m1 - m + 2.0 * f).sin();
    df -= 0.00002 * (m1 - m - 2.0 * f).sin();
    df -= 0.00002 * (3.0 * m1 + m).sin();
    df += 0.00002 * (4.0 * m1).sin();

    df
}

/// VB6 Koreksi_PlanetaryArguments - Planetary arguments correction
/// Reference: Astronomical Algorithm, Jean Meeus, hal. 321 dan 322
fn correction_planetary_arguments(year: i32, month: u8, day: f64, phase: f64) -> f64 {
    let k = calculate_k(year, month, day, phase);
    let t = calculate_t(year, month, day, phase);

    // Planetary arguments (page 321)
    let a01 = deg2rad(299.77 + 0.107408 * k - 0.009173 * t.powi(2));
    let a02 = deg2rad(251.88 + 0.016321 * k);
    let a03 = deg2rad(251.83 + 26.651886 * k);
    let a04 = deg2rad(349.42 + 36.412478 * k);
    let a05 = deg2rad(84.66 + 18.206239 * k);
    let a06 = deg2rad(141.74 + 53.303771 * k);
    let a07 = deg2rad(207.14 + 2.453732 * k);
    let a08 = deg2rad(154.84 + 7.30686 * k);
    let a09 = deg2rad(34.52 + 27.261239 * k);
    let a10 = deg2rad(207.19 + 0.121824 * k);
    let a11 = deg2rad(291.34 + 1.844379 * k);
    let a12 = deg2rad(161.72 + 24.198154 * k);
    let a13 = deg2rad(239.56 + 25.513099 * k);
    let a14 = deg2rad(331.55 + 3.592518 * k);

    // Additional correction for all phases
    let mut cp = 0.0;
    cp += 0.000325 * a01.sin();
    cp += 0.000165 * a02.sin();
    cp += 0.000164 * a03.sin();
    cp += 0.000126 * a04.sin();
    cp += 0.00011 * a05.sin();
    cp += 0.000062 * a06.sin();
    cp += 0.00006 * a07.sin();
    cp += 0.000056 * a08.sin();
    cp += 0.000047 * a09.sin();
    cp += 0.000042 * a10.sin();
    cp += 0.00004 * a11.sin();
    cp += 0.000037 * a12.sin();
    cp += 0.000035 * a13.sin();
    cp += 0.000023 * a14.sin();

    cp
}

/// VB6 deltaT - Calculate Delta T correction
/// Delta T = TD - UT (in seconds)
/// Reference: Jean Meeus, Astronomical Algorithm, hal 71
pub fn estimate_delta_t(year: i32, month: u8, day: f64) -> f64 {
    // VB6: mY = y + (YMD2JD(y, m, d) - YMD2JD(y, 1, 0)) / 365.25
    let jd = ymd2jd(year, month, day);
    let jd_jan0 = ymd2jd(year, 1, 0.0);
    let my = year as f64 + (jd - jd_jan0) / 365.25;

    // untuk tahun sebelum 500 B.C
    if my <= -500.0 {
        let c = my / 100.0;
        return -20.0 + 32.0 * (c - 18.2).powi(2);
    }

    // untuk tahun 500 B.C sampai 500 C.
    if my > -500.0 && my <= 500.0 {
        let c = my / 100.0;
        let mut dt = 10583.6 - 1014.41 * c + 33.78311 * c.powi(2);
        dt -= 5.952053 * c.powi(3) - 0.1798452 * c.powi(4);
        dt += 0.022174192 * c.powi(5) + 0.0090316521 * c.powi(6);
        return dt;
    }

    // untuk tahun 500 C sampai 1600 C.
    if my > 500.0 && my <= 1600.0 {
        let c = my / 100.0 - 10.0;
        let mut dt = 1574.2 - 556.01 * c + 71.23472 * c.powi(2) + 0.319781 * c.powi(3);
        dt -= 0.8503463 * c.powi(4) - 0.005050998 * c.powi(5) + 0.0083572073 * c.powi(6);
        return dt;
    }

    // untuk tahun 1600 C sampai 1700 C.
    if my > 1600.0 && my <= 1700.0 {
        let c = my - 1600.0;
        return 120.0 - 0.9808 * c - 0.01532 * c.powi(2) + c.powi(3) / 7129.0;
    }

    // untuk tahun 1700 C sampai 1800 C.
    if my > 1700.0 && my <= 1800.0 {
        let c = my - 1700.0;
        return 8.83 + 0.1603 * c - 0.0059285 * c.powi(2) + 0.00013336 * c.powi(3)
            - c.powi(4) / 1174000.0;
    }

    // untuk tahun 1800 C sampai 1860 C.
    if my > 1800.0 && my <= 1860.0 {
        let c = my - 1800.0;
        let mut dt = 13.72 - 0.332447 * c + 0.0068612 * c.powi(2) + 0.0041116 * c.powi(3)
            - 0.00037436 * c.powi(4);
        dt += 0.0000121272 * c.powi(5) - 0.0000001699 * c.powi(6) + 0.000000000875 * c.powi(7);
        return dt;
    }

    // untuk tahun 1860 C sampai 1900 C.
    if my > 1860.0 && my <= 1900.0 {
        let c = my - 1860.0;
        return 7.62 + 0.5737 * c - 0.251754 * c.powi(2) + 0.01680668 * c.powi(3)
            - 0.0004473624 * c.powi(4)
            + c.powi(5) / 233174.0;
    }

    // untuk tahun 1900 C sampai 1920 C.
    if my > 1900.0 && my <= 1920.0 {
        let c = my - 1900.0;
        return -2.79 + 1.494119 * c - 0.0598939 * c.powi(2) + 0.0061966 * c.powi(3)
            - 0.000197 * c.powi(4);
    }

    // untuk tahun 1920 C sampai 1941 C.
    if my > 1920.0 && my <= 1941.0 {
        let c = my - 1920.0;
        return 21.2 + 0.84493 * c - 0.0761 * c.powi(2) + 0.0020936 * c.powi(3);
    }

    // untuk tahun 1941 C sampai 1961 C.
    if my > 1941.0 && my <= 1961.0 {
        let c = my - 1950.0;
        return 29.07 + 0.407 * c - c.powi(2) / 233.0 + c.powi(3) / 2547.0;
    }

    // untuk tahun 1961 C sampai 1986 C.
    if my > 1961.0 && my <= 1986.0 {
        let c = my - 1975.0;
        return 45.45 + 1.067 * c - c.powi(2) / 260.0 - c.powi(3) / 718.0;
    }

    // untuk tahun 1986 C sampai 2005 C.
    if my > 1986.0 && my <= 2005.0 {
        let c = my - 2000.0;
        return 63.86 + 0.3345 * c - 0.060374 * c.powi(2)
            + 0.0017275 * c.powi(3)
            + 0.000651814 * c.powi(4)
            + 0.00002373599 * c.powi(5);
    }

    // untuk tahun 2005 C sampai 2050 C.
    if my > 2005.0 && my <= 2050.0 {
        let c = my - 2000.0;
        return 62.92 + 0.32217 * c + 0.005589 * c.powi(2);
    }

    // untuk tahun 2050 C sampai 2150 C.
    if my > 2050.0 && my <= 2150.0 {
        let c = (my - 1820.0) / 100.0;
        return -20.0 + 32.0 * c.powi(2) - 0.5628 * (2150.0 - my);
    }

    // untuk tahun 2150 C dan berikutnya.
    let c = (my - 1820.0) / 100.0;
    -20.0 + 32.0 * c.powi(2)
}

/// VB6 JM_GeoNewMoon - Calculate geocentric new moon time
/// Reference: Astronomical Algorithm, Jean Meeus, Bab. 47
///
/// Fungsi ini mencari new moon yang terjadi PADA atau SETELAH tanggal input.
pub fn calculate_new_moon_jde(year: i32, month: u8, day: f64) -> f64 {
    let mut d_day = 0.0;
    let k = 0.0; // New Moon phase

    loop {
        let mut d = day + d_day;
        let jde_input = ymd2jd(year, month, d);
        let dt = estimate_delta_t(year, month, d) / 86400.0;

        let mut i = 0;
        let mut jdex;
        let mut delta;

        loop {
            // VB6: JDEo = nilai_JDE(Y, M, D, k)
            let jde_o = calculate_jde_initial(year, month, d, k);
            // VB6: CP = KoreksiNewMoon(Y, M, D)
            let cp = correction_new_moon(year, month, d);
            // VB6: C = Koreksi_PlanetaryArguments(Y, M, D, k)
            let c = correction_planetary_arguments(year, month, d, k);
            // VB6: JDEx = JDEo + CP + C
            jdex = jde_o + cp + c;
            delta = jdex - jde_input;

            if delta > 29.0 {
                // If delta is between 29 and 30, try with D - 5
                if delta < 30.0 {
                    let jde_o2 = calculate_jde_initial(year, month, d - 5.0, k);
                    let cp2 = correction_new_moon(year, month, d - 5.0);
                    let c2 = correction_planetary_arguments(year, month, d - 5.0, k);
                    jdex = jde_o2 + cp2 + c2;
                }
                d -= 10.0;
            } else {
                d += 10.0;
            }

            i += 1;

            // VB6: Loop While ((JDEx < JDE) Or (delta > 29#)) And (i < 5)
            if !((jdex < jde_input || delta > 29.0) && i < 5) {
                break;
            }
        }

        // VB6: JM_GeoNewMoon = JDEx - dt
        let result = jdex - dt;

        // VB6: Koreksi jika Hasil hitungnya konjungsi sebelum tanggal yang diinputkan
        if result < jde_input {
            d_day += 5.0;
            if d_day > 60.0 {
                // Safety limit
                return result;
            }
            continue;
        }

        return result;
    }
}

/// Simplified version that takes year only (for backward compatibility)
pub fn estimate_delta_t_year(year: i32) -> f64 {
    estimate_delta_t(year, 6, 15.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ymd2jd() {
        // Test case from VB6 comments: 12 Feb 2010, 13:30:15 UT
        // D = 12.56267361111111
        // Expected: 2455240.062673610000
        let jd = ymd2jd(2010, 2, 12.56267361111111);
        assert!((jd - 2455240.0626736).abs() < 0.0001, "JD = {}", jd);
    }

    #[test]
    fn test_calculate_k() {
        // Test for Feb 2026
        let k = calculate_k(2026, 2, 17.0, 0.0);
        println!("k for Feb 17, 2026 = {}", k);
        // k should be around 323 (lunations since Jan 2000)
        assert!(k > 320.0 && k < 330.0, "k = {}", k);
    }

    #[test]
    fn test_delta_t_2026() {
        // For Feb 2026, Delta T should be around 75 seconds
        let dt = estimate_delta_t(2026, 2, 17.0);
        println!("Delta T for Feb 17, 2026 = {} seconds", dt);
        // VB6 reference shows 75.16 seconds
        assert!((dt - 75.16).abs() < 1.0, "Delta T = {}", dt);
    }

    #[test]
    fn test_new_moon_calculation_example_47a() {
        // Astronomical Algorithms Example 47.a
        // Calculate the instant of New Moon in February 1977
        let jde = calculate_new_moon_jde(1977, 2, 15.0);

        // Expected: JDE 2443192.65 (18 Feb 1977 03:36:54 UT)
        println!("New Moon Feb 1977: JDE = {:.6}", jde);
        assert!(
            (jde - 2443192.65).abs() < 0.01,
            "New Moon JDE {:.2} differs from expected 2443192.65",
            jde
        );
    }

    #[test]
    fn test_new_moon_feb_2026() {
        // Test for our validation case - Feb 2026
        // VB6 reference: Conjunction (Geo): 19:01:02 LT (WIB) = 12:01:02 UT
        let jde = calculate_new_moon_jde(2026, 2, 17.0);

        println!("New Moon Feb 2026: JDE = {:.6}", jde);

        // Convert to time
        let jd_feb17_0h = ymd2jd(2026, 2, 17.0);
        let time_ut = (jde - jd_feb17_0h) * 24.0;
        println!(
            "Time UT = {:.4} hours = {}:{:02}:{:02}",
            time_ut,
            time_ut as i32,
            ((time_ut.fract() * 60.0) as i32),
            ((time_ut.fract() * 60.0).fract() * 60.0) as i32
        );

        // Expected around 12:01:02 UT (from VB6 reference: 19:01:02 LT = 12:01:02 UT)
        // That's 12.017222... hours
        let expected_time = 12.0 + 1.0 / 60.0 + 2.0 / 3600.0;
        assert!(
            (time_ut - expected_time).abs() < 0.1, // Within 6 minutes
            "Time UT {:.4} differs from expected {:.4}",
            time_ut,
            expected_time
        );
    }
}
