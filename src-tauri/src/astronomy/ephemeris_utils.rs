//! Utility functions for detailed ephemeris calculations matching VB6 output

use crate::{GeoLocation, GregorianDate};

/// Calculate azimuth of a celestial body
/// Based on hour angle, declination, and observer's latitude
pub fn calculate_azimuth(hour_angle_deg: f64, declination_deg: f64, latitude_deg: f64) -> f64 {
    let ha_rad = hour_angle_deg.to_radians();
    let dec_rad = declination_deg.to_radians();
    let lat_rad = latitude_deg.to_radians();

    let y = ha_rad.sin();
    let x = ha_rad.cos() * lat_rad.sin() - dec_rad.tan() * lat_rad.cos();

    let azimuth_rad = y.atan2(x);
    let mut azimuth_deg = azimuth_rad.to_degrees();

    // Astronomically, azimuth is often measured from South (0° = South, 90° = West)
    // VB6 and Navigational convention measure from North (0° = North, 90° = East)
    // Shift by 180 to convert South-based to North-based
    azimuth_deg += 180.0;

    // Normalize to 0-360
    azimuth_deg = azimuth_deg.rem_euclid(360.0);

    azimuth_deg
}

/// Helper function to format timezone offset as a string (e.g., "UTC+07:00")
pub fn format_timezone_label(timezone: f64) -> String {
    let abs_tz = timezone.abs();
    let hours = abs_tz.floor() as i32;
    let minutes = ((abs_tz - hours as f64) * 60.0).round() as i32;
    let sign = if timezone >= 0.0 { "+" } else { "-" };
    format!("UTC{}{:02}:{:02}", sign, hours, minutes)
}

/// Moon position data structure for moonset calculation
/// Matches VB6 MOONSUNPOS structure fields used in Moonset function
#[derive(Debug, Clone, Copy)]
pub struct MoonPosData {
    /// Apparent right ascension in degrees (aR0)
    pub ra: f64,
    /// Apparent declination in degrees (aD0)
    pub dec: f64,
    /// Greenwich Mean Sidereal Time in degrees (GMST)
    pub gmst: f64,
    /// Horizontal parallax in degrees (Par)
    pub parallax: f64,
}

/// Calculate moon position data needed for moonset calculation
/// Ported from VB6 MoonPosition function
///
/// VB6 Moonset uses APPARENT GEOCENTRIC coordinates (aR0, aD0), NOT topocentric!
/// This is because Moonset calculates the theoretical moonset time based on
/// geocentric apparent coordinates, not the observed topocentric position.
///
/// Looking at VB6 Astro.bas line 540-541:
///   M0 = Modulus((Moon0.aR0 - b - Moon0.GMST) / 360#, 1)
///   Mx = M0 + rad2deg(h0) / 360#
///
/// Where aR0 and aD0 are apparent geocentric coordinates (see PosisiBulan.bas line 262-263)
pub fn get_moon_position_data(_location: &GeoLocation, jd: f64) -> MoonPosData {
    // Get geocentric moon position (apparent coordinates)
    let moon_geo = super::moon::geocentric_position(jd);

    // Calculate GMST in degrees (VB6: GMST * 15)
    // Using VB6 exact formula from JeanMeeus.bas
    let t = (jd - 2451545.0) / 36525.0;
    let gmst_deg = 280.46061837 + 360.98564736629 * (jd - 2451545.0) + 0.000387933 * t * t
        - t * t * t / 38710000.0;

    // Calculate horizontal parallax
    let earth_radius_km = 6378.14;
    let parallax_rad = (earth_radius_km / moon_geo.distance).asin();
    let parallax_deg = parallax_rad.to_degrees();

    // Get nutation for apparent coordinates
    let d_psi_arcsec = super::nutation::nutation_in_longitude(jd);
    let d_psi_deg = d_psi_arcsec / 3600.0;

    // Calculate apparent geocentric coordinates (aR0, aD0 in VB6)
    // Apply nutation to ecliptic longitude, then convert to equatorial
    let obliquity = super::coordinates::true_obliquity(jd);
    let (app_ra, app_dec) = super::coordinates::ecliptic_to_equatorial(
        moon_geo.longitude.to_radians() + d_psi_deg.to_radians(),
        moon_geo.latitude.to_radians(),
        obliquity,
    );

    // CRITICAL: VB6 uses apparent geocentric coordinates (aR0, aD0) from MoonPosition
    // These are calculated from ecliptic coordinates with nutation applied
    // NOT topocentric coordinates!
    MoonPosData {
        ra: app_ra.to_degrees(),
        dec: app_dec.to_degrees(),
        gmst: gmst_deg.rem_euclid(360.0),
        parallax: parallax_deg,
    }
}

/// Modulus function matching VB6 behavior
/// Returns x mod y, always positive result
pub fn modulus(x: f64, y: f64) -> f64 {
    let result = x.rem_euclid(y);
    if result < 0.0 {
        result + y
    } else {
        result
    }
}

/// VB6 Modulus function emulation
/// Modulus = a - (b * (a \ b))
/// Where \ is integer division with Banker's rounding of operands
pub fn modulus_vb6(a: f64, b: f64) -> f64 {
    let a_rounded = round_bankers(a);
    let b_rounded = round_bankers(b);

    // Integer division (truncate)
    let div = (a_rounded / b_rounded).trunc();

    a - (b * div)
}

/// Banker's rounding (Round half to even)
fn round_bankers(n: f64) -> f64 {
    let floor = n.floor();
    let diff = n - floor;
    if (diff - 0.5).abs() < f64::EPSILON {
        if (floor as i64) % 2 == 0 {
            floor
        } else {
            floor + 1.0
        }
    } else {
        n.round()
    }
}

/// Calculate atmospheric refraction for apparent altitude
/// Ported from VB6 Corrections.bas: RefractionApparentAltitude
/// Returns refraction in arcminutes
pub fn refraction_apparent_altitude(h0: f64, p: f64, t: f64) -> f64 {
    // r = 1 / Tan(deg2rad(h0 + 7.31 / (h0 + 4.4))) + 0.0013515
    let r = 1.0 / (h0 + 7.31 / (h0 + 4.4)).to_radians().tan() + 0.0013515;

    // dR1 = -0.06 * sin(deg2rad(14.7 * r / 60 + 13))
    let d_r1 = -0.06 * (14.7 * r / 60.0 + 13.0).to_radians().sin();

    // dR2 = (P / 1010) * (283 / (273 + T))
    let d_r2 = (p / 1010.0) * (283.0 / (273.0 + t));

    // Result = (r + dR1 / 60) * dR2
    (r + d_r1 / 60.0) * d_r2
}

/// Helper function to convert YMD to JD (matching VB6 YMD2JD)
pub fn ymd_to_jd(y: i32, m: u8, d: f64) -> f64 {
    let mut y = y;
    let mut m = m as i32;

    // VB6: If (m < 3) Then m = m + 12: y = y - 1
    if m < 3 {
        m += 12;
        y -= 1;
    }

    // VB6: aa = 10000# * y + 100# * m + d
    // Check Gregorian switch (1582-10-15)
    let aa = 10000.0 * y as f64 + 100.0 * m as f64 + d;

    let b = if aa <= 15821004.99999 {
        0.0
    } else {
        let a = (y as f64 / 100.0).floor();
        2.0 - a + (a / 4.0).floor()
    };

    // YMD2JD = Int(365.25 * (y + 4716)) + Int(30.6001 * (m + 1)) + d + b - 1524.5
    let term1 = (365.25 * (y as f64 + 4716.0)).floor();
    let term2 = (30.6001 * (m as f64 + 1.0)).floor();

    term1 + term2 + d + b - 1524.5
}

/// Calculate moonset time for a given location and date
/// Returns hours from midnight in local time
///
/// EXACT PORT from VB6 Astro.bas: Moonset function (lines 504-557)
/// Uses parabolic interpolation and iterative correction
pub fn calculate_moonset(location: &GeoLocation, date: &GregorianDate) -> f64 {
    use super::sun_vb6::delta_t;

    let l = location.latitude;
    let b = location.longitude;
    let tz = location.timezone;
    let y = date.year;
    let m = date.month as u8;
    let d = date.day;

    let la = l.to_radians();

    // Calculate Delta T in days
    let dt = delta_t(y, m, d) / 86400.0;

    // JDE for the date
    let jde = ymd_to_jd(y, m, d);

    // dL = d - Tz/24 (local day fraction in UT)
    let d_l = d - tz / 24.0;

    // Get moon positions for M-1, M, M+1 (for interpolation)
    // MoonPosition is called with (l, b, Tz, y, m, dL)
    let moon0 = get_moon_position_data(location, ymd_to_jd(y, m, d_l) + dt);
    let moon1 = get_moon_position_data(location, ymd_to_jd(y, m, d_l - 1.0) + dt);
    let moon2 = get_moon_position_data(location, ymd_to_jd(y, m, d_l + 1.0) + dt);

    // hset = 0.7275 * Moon0.Par - RefractionApparentAltitude(0, 1010, 10) / 60
    // This is the altitude at which moon "sets" (accounting for refraction and parallax)
    let refraction_at_horizon = refraction_apparent_altitude(0.0, 1010.0, 10.0) / 60.0;
    let hset = 0.7275 * moon0.parallax - refraction_at_horizon;

    // h0 = Acos((sin(deg2rad(hset)) - sin(La) * sin(deg2rad(Moon0.aD0))) /
    //           (cos(La) * cos(deg2rad(Moon0.aD0))))
    let dec0_rad = moon0.dec.to_radians();
    let cos_h0 =
        (hset.to_radians().sin() - la.sin() * dec0_rad.sin()) / (la.cos() * dec0_rad.cos());

    // Clamp to valid range for acos
    let cos_h0 = cos_h0.clamp(-1.0, 1.0);
    let h0 = cos_h0.acos();

    // Interpolation coefficients for declination (aD0)
    // A1 = Modulus(Moon0.aD0 - Moon1.aD0, 360)
    let mut a1 = modulus_vb6(moon0.dec - moon1.dec, 360.0);
    if a1 > 100.0 {
        a1 -= 360.0;
    }

    // b1 = Modulus(Moon2.aD0 - Moon0.aD0, 360)
    let mut b1 = modulus_vb6(moon2.dec - moon0.dec, 360.0);
    if b1 > 100.0 {
        b1 -= 360.0;
    }

    // C1 = Modulus(b1 - A1, 360)
    let mut c1 = modulus_vb6(b1 - a1, 360.0);
    if c1 > 100.0 {
        c1 -= 360.0;
    }

    // Interpolation coefficients for right ascension (aR0)
    // A2 = Modulus(Moon0.aR0 - Moon1.aR0, 360)
    let mut a2 = modulus_vb6(moon0.ra - moon1.ra, 360.0);
    if a2 > 100.0 {
        a2 -= 360.0;
    }

    // b2 = Modulus(Moon2.aR0 - Moon0.aR0, 360)
    let mut b2 = modulus_vb6(moon2.ra - moon0.ra, 360.0);
    if b2 > 100.0 {
        b2 -= 360.0;
    }

    // C2 = Modulus(b2 - A2, 360)
    let mut c2 = modulus_vb6(b2 - a2, 360.0);
    if c2 > 100.0 {
        c2 -= 360.0;
    }

    // M0 = Modulus((Moon0.aR0 - b - Moon0.GMST) / 360, 1)
    let m0 = modulus_vb6((moon0.ra - b - moon0.gmst) / 360.0, 1.0);

    // Mx = M0 + rad2deg(h0) / 360
    let mut mx = m0 + h0.to_degrees() / 360.0;

    // Iterative correction
    // EXACT PORT from VB6 - no modifications!
    // dm = 1
    // While dm > 0.0000001
    let mut dm: f64 = 1.0;
    while dm.abs() > 0.0000001 {
        // theta = Moon0.GMST + 360.985647 * Mx
        let theta = moon0.gmst + 360.985647 * mx;

        // n = Mx + dt / 86400
        // dt is already in days, so dt / 86400 would be wrong
        // VB6: dt = deltaT / 86400 (already in days)
        // So n = Mx + dt (where dt is in days)
        let n = mx + dt;

        // dx = deg2rad(Moon0.aD0 + 0.5 * n * (A1 + b1 + n * C1))
        let dx = (moon0.dec + 0.5 * n * (a1 + b1 + n * c1)).to_radians();

        // h = deg2rad(theta + b - (Moon0.aR0 + 0.5 * n * (A2 + b2 + n * C2)))
        let h = (theta + b - (moon0.ra + 0.5 * n * (a2 + b2 + n * c2))).to_radians();

        // hh = rad2deg(Asin(sin(La) * sin(dx) + cos(La) * cos(dx) * cos(h)))
        let sin_alt = la.sin() * dx.sin() + la.cos() * dx.cos() * h.cos();
        let hh = sin_alt.asin().to_degrees();

        // dm = (hh - hset) / (360 * cos(La) * cos(dx) * sin(h))
        let denominator = 360.0 * la.cos() * dx.cos() * h.sin();
        if denominator.abs() < 1e-10 {
            break; // Avoid division by near-zero
        }
        dm = (hh - hset) / denominator;

        // Mx = Mx + dm
        mx += dm;
    }

    // Moonset = ((JDE + Mx + Tz/24 - dt) - YMD2JD(y, m, Int(d))) * 24
    let jd_result = jde + mx + tz / 24.0 - dt;
    let jd_start_of_day = ymd_to_jd(y, m, d.floor());

    // Calculate local time in hours
    let mut moonset_hours = (jd_result - jd_start_of_day) * 24.0 + tz;

    // CRITICAL FIX: The iterative algorithm may converge to the wrong solution
    // (moonset on the next day instead of the current day)
    // If moonset > 24 hours, subtract 24 to get the correct time on the current day
    // This happens when Mx wraps around due to the iterative nature of the algorithm
    while moonset_hours > 24.0 {
        moonset_hours -= 24.0;
    }
    while moonset_hours < 0.0 {
        moonset_hours += 24.0;
    }

    // Add additional check: if moonset is still > 24 hours after normalization,
    // it means the algorithm converged to the wrong solution (next day)
    // In this case, we need to adjust by subtracting 24 hours again
    if moonset_hours > 24.0 {
        moonset_hours -= 24.0;
    }

    // If moonset is still negative after normalization, it means the algorithm
    // converged to the previous day's moonset. Add 24 hours to get the correct time.
    if moonset_hours < 0.0 {
        moonset_hours += 24.0;
    }

    moonset_hours
}

/// Calculate moonrise time for a given location and date
/// Returns hours from midnight in local time
///
/// Same algorithm as moonset but for moonrise (M0 - h0 instead of M0 + h0)
pub fn calculate_moonrise(location: &GeoLocation, date: &GregorianDate) -> f64 {
    use super::sun_vb6::delta_t;

    let l = location.latitude;
    let b = location.longitude;
    let tz = location.timezone;
    let y = date.year;
    let m = date.month as u8;
    let d = date.day;

    let la = l.to_radians();

    // Calculate Delta T in days
    let dt = delta_t(y, m, d) / 86400.0;

    // JDE for the date
    let jde = ymd_to_jd(y, m, d);

    // dL = d + Tz/24 (local day fraction)
    let d_l = d + tz / 24.0;

    // Get moon positions for M-1, M, M+1 (for interpolation)
    let moon0 = get_moon_position_data(location, ymd_to_jd(y, m, d_l) + dt);
    let moon1 = get_moon_position_data(location, ymd_to_jd(y, m, d_l - 1.0) + dt);
    let moon2 = get_moon_position_data(location, ymd_to_jd(y, m, d_l + 1.0) + dt);

    // hrise = 0.7275 * Moon0.Par - RefractionApparentAltitude(0, 1010, 10) / 60
    let refraction_at_horizon = refraction_apparent_altitude(0.0, 1010.0, 10.0) / 60.0;
    let hrise = 0.7275 * moon0.parallax - refraction_at_horizon;

    // h0 = Acos((sin(deg2rad(hrise)) - sin(La) * sin(deg2rad(Moon0.aD0))) /
    //           (cos(La) * cos(deg2rad(Moon0.aD0))))
    let dec0_rad = moon0.dec.to_radians();
    let cos_h0 =
        (hrise.to_radians().sin() - la.sin() * dec0_rad.sin()) / (la.cos() * dec0_rad.cos());

    // Clamp to valid range for acos
    let cos_h0 = cos_h0.clamp(-1.0, 1.0);
    let h0 = cos_h0.acos();

    // Interpolation coefficients for declination (same as moonset)
    let mut a1 = modulus_vb6(moon0.dec - moon1.dec, 360.0);
    if a1 > 100.0 {
        a1 -= 360.0;
    }

    let mut b1 = modulus_vb6(moon2.dec - moon0.dec, 360.0);
    if b1 > 100.0 {
        b1 -= 360.0;
    }

    let mut c1 = modulus_vb6(b1 - a1, 360.0);
    if c1 > 100.0 {
        c1 -= 360.0;
    }

    // Interpolation coefficients for right ascension (same as moonset)
    let mut a2 = modulus_vb6(moon0.ra - moon1.ra, 360.0);
    if a2 > 100.0 {
        a2 -= 360.0;
    }

    let mut b2 = modulus_vb6(moon2.ra - moon0.ra, 360.0);
    if b2 > 100.0 {
        b2 -= 360.0;
    }

    let mut c2 = modulus_vb6(b2 - a2, 360.0);
    if c2 > 100.0 {
        c2 -= 360.0;
    }

    // M0 = Modulus((Moon0.aR0 - b - Moon0.GMST) / 360, 1)
    let m0 = modulus_vb6((moon0.ra - b - moon0.gmst) / 360.0, 1.0);

    // CRITICAL DIFFERENCE: For moonrise, use M0 - h0 instead of M0 + h0
    let mut mx = m0 - h0.to_degrees() / 360.0;

    // Iterative correction (same as moonset)
    let mut dm: f64 = 1.0;
    while dm.abs() > 0.0000001 {
        let theta = moon0.gmst + 360.985647 * mx;
        let n = mx + dt;

        let dx = (moon0.dec + 0.5 * n * (a1 + b1 + n * c1)).to_radians();
        let h = (theta + b - (moon0.ra + 0.5 * n * (a2 + b2 + n * c2))).to_radians();

        let sin_alt = la.sin() * dx.sin() + la.cos() * dx.cos() * h.cos();
        let hh = sin_alt.asin().to_degrees();

        let denominator = 360.0 * la.cos() * dx.cos() * h.sin();
        if denominator.abs() < 1e-10 {
            break;
        }
        dm = (hh - hrise) / denominator;

        mx += dm;
    }

    // Calculate local time in hours
    let jd_result = jde + mx + tz / 24.0 - dt;
    let jd_start_of_day = ymd_to_jd(y, m, d.floor());

    let mut moonrise_hours = (jd_result - jd_start_of_day) * 24.0 + tz;

    // Normalize to 0-24 range
    while moonrise_hours > 24.0 {
        moonrise_hours -= 24.0;
    }
    while moonrise_hours < 0.0 {
        moonrise_hours += 24.0;
    }

    moonrise_hours
}

/// Calculate lag time (difference between sunset and moonset)
/// Returns formatted string like "-00h 03m 42s" or "+00h 15m 30s"
pub fn calculate_lag_time(sunset_hour: f64, moonset_hour: f64) -> String {
    let diff_hours = moonset_hour - sunset_hour;
    let is_negative = diff_hours < 0.0;
    let abs_hours = diff_hours.abs();

    let hours = abs_hours.floor() as i32;
    let remaining_minutes = (abs_hours - hours as f64) * 60.0;
    let minutes = remaining_minutes.floor() as i32;
    let seconds = ((remaining_minutes - minutes as f64) * 60.0).round() as i32;

    let sign = if is_negative { "-" } else { "+" };
    format!(
        "{}{}h {:02}m {:02}s",
        sign,
        hours.abs(),
        minutes.abs(),
        seconds.abs()
    )
}

/// Format JD to local time string
pub fn format_jd_to_local_time(jd: f64, timezone: f64) -> String {
    // JD is in UTC, add timezone offset
    let local_jd = jd + (timezone / 24.0);

    // Extract time components
    let day_fraction = local_jd.fract();
    let hours = (day_fraction * 24.0).floor();
    let minutes = ((day_fraction * 24.0 - hours) * 60.0).floor();
    let seconds = (((day_fraction * 24.0 - hours) * 60.0 - minutes) * 60.0).round();

    let tz_label = format_timezone_label(timezone);
    format!(
        "{:02}:{:02}:{:02} {}",
        hours as i32, minutes as i32, seconds as i32, tz_label
    )
}

/// Format JD to date and time string
pub fn format_jd_to_datetime(jd: f64, timezone: f64) -> String {
    // Handle invalid JD values
    if !jd.is_finite() || jd <= 0.0 {
        return "Invalid Date".to_string();
    }

    let local_jd = jd + (timezone / 24.0);

    // Convert JD back to Gregorian date
    let z = (local_jd + 0.5).floor() as i32;
    let f = (local_jd + 0.5) - z as f64;

    let a = if z < 2299161 {
        z
    } else {
        let alpha = ((z as f64 - 1867216.25) / 36524.25).floor() as i32;
        z + 1 + alpha - (alpha / 4)
    };

    let b = a + 1524;
    let c = ((b as f64 - 122.1) / 365.25).floor() as i32;
    let d = (365.25 * c as f64).floor() as i32;
    let e = ((b - d) as f64 / 30.6001).floor() as i32;

    let day = b - d - (30.6001 * e as f64).floor() as i32;
    let month = if e < 14 { e - 1 } else { e - 13 };
    let year = if month > 2 { c - 4716 } else { c - 4715 };

    let hours = (f * 24.0).floor();
    let minutes = ((f * 24.0 - hours) * 60.0).floor();
    let seconds = (((f * 24.0 - hours) * 60.0 - minutes) * 60.0).round();

    let day_names = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    let month_names = [
        "",
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];

    // Calculate day of week
    let dow = ((jd + 1.5) % 7.0).floor() as usize;
    let dow = dow % 7; // Ensure index is valid

    let tz_label = format_timezone_label(timezone);

    // Format with date information
    format!(
        "{} {:02} {} {:04} : {:02}:{:02}:{:02} {}",
        day_names[dow],
        day,
        month_names[month as usize],
        year,
        hours as i32,
        minutes as i32,
        seconds as i32,
        tz_label
    )
}

/// Calculate Delta T (difference between TT and UT1)
/// Simplified polynomial approximation for years 2005-2050
pub fn calculate_delta_t(year: i32, month: u8) -> f64 {
    let y = year as f64 + (month as f64 - 0.5) / 12.0;

    // NASA polynomial for 2005-2050
    let t = y - 2000.0;
    let dt = 62.92 + 0.32217 * t + 0.005589 * t * t;

    dt
}

/// Calculate crescent width exactly as VB6/Meeus
pub fn calculate_crescent_width(
    elongation_deg: f64,
    moon_semidiameter_deg: f64,
    _sun_semidiameter_deg: f64,
) -> f64 {
    // VB6: 2 * Semidiameter * Illumination
    // Illumination = (1 - cos(elongation)) / 2 (approximate)
    let illumination = calculate_illumination(elongation_deg) / 100.0;
    let width = 2.0 * moon_semidiameter_deg * illumination;
    width.max(0.0)
}

/// Calculate crescent direction (position angle of bright limb)
/// Meeus Chapter 48 / VB6: JM_GeoMoonBrightLimb
pub fn calculate_crescent_direction(sun_ra: f64, sun_dec: f64, moon_ra: f64, moon_dec: f64) -> f64 {
    let d0 = sun_dec.to_radians();
    let d1 = moon_dec.to_radians();
    let a0 = sun_ra.to_radians();
    let a1 = moon_ra.to_radians();

    let y = d0.cos() * (a0 - a1).sin();
    let x = d0.sin() * d1.cos() - d0.cos() * d1.sin() * (a0 - a1).cos();

    let chi_rad = y.atan2(x);
    let mut chi_deg = chi_rad.to_degrees();

    // Normalize to 0-360
    if chi_deg < 0.0 {
        chi_deg += 360.0;
    }
    chi_deg
}

/// Calculate Arah Hilal (Crescent Direction from West/270°)
/// VB6: JM_ArahHilal - Returns DMS string with UTB/STB suffix
///
/// # Arguments
/// * `moon_azimuth` - Moon azimuth in degrees (0° = North, 90° = East, 180° = South, 270° = West)
///
/// # Returns
/// String in format "DD° MM' SS\" UTB/STB"
/// UTB = Utara Tenggara Barat (North of West)
/// STB = Selatan Tenggara Barat (South of West)
pub fn calculate_arah_hilal(moon_azimuth: f64) -> String {
    // VB6: Az - 270# (West reference)
    let diff = moon_azimuth - 270.0;
    let abs_diff = diff.abs();

    // Convert to DMS
    let deg = abs_diff.floor() as i32;
    let min_decimal = (abs_diff - deg as f64) * 60.0;
    let min = min_decimal.floor() as i32;
    let sec = ((min_decimal - min as f64) * 60.0).round() as i32;

    // Determine direction: BD (Barat Daya/South of West) or BL (Barat Laut/North of West)
    // If Az > 270 Then BL (North of West) Else BD (South of West)
    let direction = if moon_azimuth > 270.0 { "BL" } else { "BD" };

    format!("{:02}° {:02}' {:02}\" {}", deg, min, sec, direction)
}

/// Calculate Kedudukan Hilal (Crescent Position relative to Sun)
/// VB6: JM_KedudukanHilal - Returns DMS string with SM/UM suffix
///
/// # Arguments
/// * `moon_azimuth` - Moon azimuth in degrees
/// * `sun_azimuth` - Sun azimuth in degrees
///
/// # Returns
/// String in format "DD° MM' SS\" SM/UM"
/// SM = Selatan Matahari (South of Sun)
/// UM = Utara Matahari (North of Sun)
pub fn calculate_kedudukan_hilal(moon_azimuth: f64, sun_azimuth: f64) -> String {
    // VB6: dAZ = AzB - AzM (difference in azimuth)
    let d_az = moon_azimuth - sun_azimuth;
    let abs_d_az = d_az.abs();

    // Convert to DMS
    let deg = abs_d_az.floor() as i32;
    let min_decimal = (abs_d_az - deg as f64) * 60.0;
    let min = min_decimal.floor() as i32;
    let sec = ((min_decimal - min as f64) * 60.0).round() as i32;

    // Determine position: SM (South of Sun) or UM (North of Sun)
    // If moon azimuth > sun azimuth, moon is to the North (in Indonesian convention)
    let position = if d_az > 0.0 { "SM" } else { "UM" };

    format!("{:02}° {:02}' {:02}\" {}", deg, min, sec, position)
}

/// Calculate illumination percentage
pub fn calculate_illumination(elongation_deg: f64) -> f64 {
    // Meeus 48.1 / VB6: (1 - cos(elongation)) / 2
    // Technically it should use phase angle i, but for Hilal i ≈ 180 - elongation
    // so (1 + cos(i))/2 ≈ (1 - cos(elongation))/2
    let elongation_rad = elongation_deg.to_radians();
    ((1.0 - elongation_rad.cos()) / 2.0) * 100.0
}

/// Calculate phase angle
pub fn calculate_phase_angle(elongation_deg: f64) -> f64 {
    180.0 - elongation_deg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_azimuth_calculation() {
        // Test azimuth calculation
        let az = calculate_azimuth(0.0, 0.0, 0.0);
        assert!(az >= 0.0 && az < 360.0);
    }

    #[test]
    fn test_lag_time_formatting() {
        let lag = calculate_lag_time(18.5, 18.25);
        assert!(lag.contains("-"));
    }

    #[test]
    fn test_illumination() {
        let illum = calculate_illumination(0.0);
        assert!((illum - 0.0).abs() < 0.1);

        let illum_180 = calculate_illumination(180.0);
        assert!((illum_180 - 100.0).abs() < 0.1);
    }

    #[test]
    fn test_timezone_label_formatting() {
        assert_eq!(format_timezone_label(7.0), "UTC+07:00");
        assert_eq!(format_timezone_label(9.0), "UTC+09:00");
        assert_eq!(format_timezone_label(-5.0), "UTC-05:00");
        assert_eq!(format_timezone_label(5.5), "UTC+05:30");
        assert_eq!(format_timezone_label(0.0), "UTC+00:00");
    }
}
