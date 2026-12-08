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
/// VB6 MoonPosition receives D (local day with fractional time) and calculates:
/// dU = D - Tz/24 (UTC day)
/// Then uses dU for all astronomical calculations (JD, GMST, etc.)
pub fn get_moon_position_data(
    _location: &GeoLocation,
    y: i32,
    m: u8,
    d: f64,  // Local day with fractional time (dL = d_local + Tz/24)
    tz: f64, // Timezone offset
) -> MoonPosData {
    // VB6: dU = D - Tz/24
    let d_u = d - tz / 24.0;

    // Calculate JD from dU (UTC day with fractional time)
    // JD = YMD2JD(y, m, Int(dU)) + Frac(dU)
    let jd_int = ymd_to_jd(y, m, d_u.floor());
    let jd = jd_int + d_u.fract();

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
/// Uses parabolic interpolation and iterative correction (Meeus Ch.15).
///
/// CATATAN: Algoritma ini menghitung moonset relatif 0h UT hari d.
/// Untuk timezone negatif (barat, tz < -6), sore lokal jatuh di hari UT
/// berikutnya sehingga hasil moonset bisa salah hari.
/// Pemanggil (evaluate_odeh/yallop) harus menangani ini dengan memanggil
/// calculate_moonset(date+1) untuk tz < -6.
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

    // dL = d + Tz/24 (VB6 Astro.bas line 518)
    let d_l = d + tz / 24.0;

    // Get moon positions for M-1, M, M+1 (for interpolation)
    // VB6 passes dL directly to MoonPosition
    let moon0 = get_moon_position_data(location, y, m, d_l, tz);
    let moon1 = get_moon_position_data(location, y, m, d_l - 1.0, tz);
    let moon2 = get_moon_position_data(location, y, m, d_l + 1.0, tz);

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
    // EXACT PORT from VB6 Astro.bas line 540
    let m0 = modulus_vb6((moon0.ra - b - moon0.gmst) / 360.0, 1.0);

    // Mx = M0 + rad2deg(h0) / 360
    let mut mx = m0 + h0.to_degrees() / 360.0;

    // Iterative correction
    // EXACT PORT from VB6 - no modifications!
    // dm = 1
    // While dm > 0.0000001
    // CRITICAL: VB6 uses dm > 0.0000001 (positive only), NOT abs(dm)!
    let mut dm: f64 = 1.0;
    while dm > 0.0000001 {
        // theta = Moon0.GMST + 360.985647 * Mx
        let theta = moon0.gmst + 360.985647 * mx;

        // n = Mx + dt / 86400
        // VB6: n = Mx + dt / 86400# (dt is deltaT in seconds)
        let n = mx + dt / 86400.0;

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

    // CRITICAL FIX for Young Crescent (Hilal) calculations:
    // If dm became negative, the Meeus parabolic interpolation fails for this case.
    // This happens when the moon's position changes rapidly (young crescent near conjunction).
    // Use a robust binary search to find the moonset between 0h and 24h UT.
    if dm < 0.0 {
        // Calculate actual sunset time in mx units (days from 0h UT)
        // Sunset calculation from calculate_sunset function
        let sunset_hour = super::calculate_sunset(location, date);
        let sunset_ut = sunset_hour - tz;
        let sunset_mx = (sunset_ut / 24.0).max(0.0);

        mx = find_moonset_binary_search(
            location, y, m, d_l, tz, la, b, hset, dt, moon0.gmst, sunset_mx,
        );
    }

    // Moonset = ((JDE + Mx + Tz/24 - dt) - YMD2JD(y, m, Int(d))) * 24
    // EXACT PORT from VB6 Astro.bas line 553
    let jd_result = jde + mx + tz / 24.0 - dt;
    let jd_start_of_day = ymd_to_jd(y, m, d.floor());

    let moonset_hours = (jd_result - jd_start_of_day) * 24.0;

    // Normalize moonset to 0-24 hour range
    // This ensures consistent results regardless of which day the moonset occurs
    let moonset_normalized = if moonset_hours < 0.0 {
        moonset_hours + 24.0
    } else if moonset_hours >= 24.0 {
        moonset_hours - 24.0
    } else {
        moonset_hours
    };

    moonset_normalized
}

/// Binary search to find moonset time when Meeus parabolic interpolation fails.
/// Used for young crescent (Hilal) cases where the moon's position changes rapidly.
///
/// This function searches for the time when the moon's altitude equals hset
/// (the setting altitude accounting for refraction and parallax).
///
/// Returns Mx: days from 0h UT of the reference day to moonset.
/// This version specifically looks for moonset AFTER sunset for young crescent calculations.
fn find_moonset_binary_search(
    location: &GeoLocation,
    y: i32,
    m: u8,
    d_l: f64,       // Local day with timezone offset
    tz: f64,        // Timezone offset
    lat_rad: f64,   // Latitude in radians
    lon_deg: f64,   // Longitude in degrees
    hset_deg: f64,  // Setting altitude in degrees
    _dt_days: f64,  // Delta T in days (not used in binary search but kept for consistency)
    gmst0_deg: f64, // GMST at M0 (0h UT reference)
    sunset_mx: f64, // Actual sunset time in days from 0h UT
) -> f64 {
    // For young crescent, we need the moonset AFTER sunset on the observation date
    // Use the actual calculated sunset time as the starting point

    // Search range: from sunset to 1 day later (sufficient for moonset after sunset)

    // Helper function to calculate moon altitude at a given time offset from 0h UT
    let moon_altitude = |mx: f64| -> f64 {
        // Get moon position at this time
        // mx is days from 0h UT of reference day, so local time = d_l + mx
        let moon = get_moon_position_data(location, y, m, d_l + mx, tz);

        // Use the GMST directly from the moon position data
        // (get_moon_position_data already calculated GMST for the correct time)
        let theta = moon.gmst;

        // Hour angle = theta + longitude - right ascension
        let ha_deg = theta + lon_deg - moon.ra;
        let ha_rad = ha_deg.to_radians();
        let dec_rad = moon.dec.to_radians();

        // sin(alt) = sin(lat)*sin(dec) + cos(lat)*cos(dec)*cos(ha)
        let sin_alt = lat_rad.sin() * dec_rad.sin() + lat_rad.cos() * dec_rad.cos() * ha_rad.cos();

        sin_alt.asin().to_degrees()
    };

    // Binary search: find where altitude crosses hset
    // For moonset, we want the transition from above hset to below hset
    let mut low = sunset_mx.max(0.0);
    let mut high = 1.0; // Search within 1 day (sufficient for moonset after sunset)

    // Get initial altitudes
    let mut alt_low = moon_altitude(low);
    let mut alt_high = moon_altitude(high);

    for _ in 0..50 {
        // 50 iterations gives ~2^-50 precision
        let mid = (low + high) / 2.0;
        let alt_mid = moon_altitude(mid);

        // Check if moonset happens between low and mid, or mid and high
        // Moonset: altitude goes from > hset to < hset
        if alt_low > hset_deg && alt_mid < hset_deg {
            // Moonset between low and mid
            high = mid;
            alt_high = alt_mid;
        } else if alt_mid > hset_deg && alt_high < hset_deg {
            // Moonset between mid and high
            low = mid;
            alt_low = alt_mid;
        } else if alt_mid > hset_deg {
            // Both low and mid are above horizon, moonset must be later
            low = mid;
            alt_low = alt_mid;
        } else {
            // Both mid and high are below horizon (or both below hset)
            // Check if we need to search earlier
            if alt_low < hset_deg && alt_mid < hset_deg {
                // Both below hset, search earlier
                high = mid;
                alt_high = alt_mid;
            } else {
                // Moonset is between low and mid
                high = mid;
                alt_high = alt_mid;
            }
        }

        if (high - low) < 1e-10 {
            break;
        }
    }

    (low + high) / 2.0
}

/// Calculate lag time (difference between sunset and moonset) in minutes
/// Returns formatted string "h m s"
pub fn calculate_lag_time(sunset: f64, moonset: f64) -> String {
    let mut lag = moonset - sunset;

    // Handle day wrapping:
    // If Moonset is 00:10 and Sunset is 23:50 (Lag ~ +20m), difference is -23.6 -> Add 24
    // If Moonset is 17:50 and Sunset is 18:00 (Lag ~ -10m), difference is -0.16 -> Keep negative
    // Threshold: 12 hours (Hilal is always near Sun)
    if lag < -12.0 {
        lag += 24.0;
    } else if lag > 12.0 {
        lag -= 24.0;
    }

    let sign = if lag < 0.0 { "-" } else { "" };
    let abs_lag = lag.abs();

    // Convert to hours, minutes, seconds
    let hours = abs_lag.floor() as i32;
    let min_fraction = abs_lag - hours as f64;
    let minutes = (min_fraction * 60.0).floor() as i32;
    let sec_fraction = min_fraction * 60.0 - minutes as f64;
    let seconds = (sec_fraction * 60.0).round() as i32;

    format!("{}{}h {:02}m {:02}s", sign, hours, minutes, seconds)
}

/// Calculate illumination of the moon using VB6 exact formula
/// EVIDENCE from VB6 Visibility.bas lines 258-265:
/// ```vb
/// Elo = deg2rad(EV_GeoMoonElongation(Year, Month, Day))
/// r = VSOP_GeoSunDistance(Year, Month, Day) * 149597870.691
/// D = ELP_GeoMoonDistance(Year, Month, Day)
/// i = Atn2(D - r * cos(Elo), r * sin(Elo))  ' NOT the same as Phase Angle!
/// k = (1 + cos(i)) / 2#
/// EV_GeoMoonIllumination = k
/// ```
///
/// CRITICAL: VB6 uses DIFFERENT atan2 parameter order for illumination vs phase angle!
/// - Illumination: i = Atn2(D - r*cos(Elo), r*sin(Elo))
/// - Phase Angle:  PA = Atn2(x, Y) where x = delta - r*cos(Elo), Y = r*sin(Elo)
///
/// The parameter order to Atn2 is REVERSED! This means illumination angle != phase angle!
///
/// Returns fraction (0-1), NOT percentage
pub fn calculate_illumination(
    elongation_deg: f64,
    moon_distance_km: f64,
    sun_distance_au: f64,
) -> f64 {
    let elo_rad = elongation_deg.to_radians();
    let sun_distance_km = sun_distance_au * 149597870.691;

    // VB6 Visibility.bas lines 258-265
    // i = Atn2(D - r * cos(Elo), r * sin(Elo))
    // Note: This is OPPOSITE parameter order from phase angle calculation!
    let first_param = moon_distance_km - sun_distance_km * elo_rad.cos();
    let second_param = sun_distance_km * elo_rad.sin();

    // VB6 Atn2(first, second) = atan2(second, first) in Rust
    let i = second_param.atan2(first_param);

    // k = (1 + cos(i)) / 2
    let illumination = (1.0 + i.cos()) / 2.0;
    illumination // Return as fraction, not percentage
}

/// Calculate phase angle (GEOCENTRIC) using VB6 exact formula
/// Phase angle is the Sun-Moon-Earth angle
///
/// EVIDENCE from VB6 Visibility.bas lines 407-414:
/// ```vb
/// Elo = deg2rad(EV_GeoMoonElongation(Year, Month, Day))
/// delta = ELP_GeoMoonDistance(Year, Month, Day)
/// r = VSOP_GeoSunDistance(Year, Month, Day) * 149597871#
/// Y = r * sin(Elo)
/// x = delta - r * cos(Elo)
/// EV_GeoMoonPhaseAngle = rad2deg(Atn2(x, Y))
/// ```
pub fn calculate_phase_angle_geocentric(
    elongation_deg: f64,
    moon_distance_km: f64,
    sun_distance_au: f64,
) -> f64 {
    let elo_rad = elongation_deg.to_radians();
    let sun_distance_km = sun_distance_au * 149597871.0;

    let y = sun_distance_km * elo_rad.sin();
    let x = moon_distance_km - sun_distance_km * elo_rad.cos();

    // VB6 uses Atn2(x, Y) which matches atan2(Y, x) in most languages
    // Rust's atan2 is y.atan2(x), so we use y.atan2(x)
    y.atan2(x).to_degrees()
}

/// Convert geocentric declination to topocentric declination using rigorous formula
/// EVIDENCE from VB6 Transformasi.bas lines 53-77
///
/// Parameters:
/// - latitude_deg: Observer's latitude in degrees
/// - lst_hours: Local Sidereal Time in hours
/// - dec_geo_deg: Geocentric declination in degrees
/// - ra_geo_hours: Geocentric right ascension in hours
/// - parallax_deg: Horizontal parallax in degrees
///
/// Returns: Topocentric declination in degrees
pub fn geo2topo_declination(
    latitude_deg: f64,
    lst_hours: f64,
    dec_geo_deg: f64,
    ra_geo_hours: f64,
    parallax_deg: f64,
) -> f64 {
    // WGS84 ellipsoid parameters
    let a = 6378137.0; // Semi-major axis in meters
    let b = 6356752.314245; // Semi-minor axis in meters
    let f = 1.0 / 298.257223563; // Flattening

    let h = 0.0; // Height of observer (VB6 uses 0)

    // Convert to radians
    let par = parallax_deg.to_radians();
    // VB6: HA = deg2rad(15# * Modulus(LST - r / 15#, 24#))
    // ra_geo_hours is already in hours, so no need to divide by 15
    let ha = (15.0 * modulus_vb6(lst_hours - ra_geo_hours, 24.0)).to_radians();
    let dec = dec_geo_deg.to_radians();
    let la = latitude_deg.to_radians();

    // Calculate ellipsoid parameters
    let b_a = 1.0 - f;
    let u = (b_a * b_a * la.tan()).atan();

    let rsin = b_a * u.sin() + h * la.sin() / a;
    let rcos = u.cos() + h * la.cos() / a;

    let rsin_spar = rsin * par.sin();
    let rcos_spar = rcos * par.sin();

    // Calculate topocentric declination
    let dra = (-rcos_spar * ha.sin() / (dec.cos() - rcos_spar * ha.cos())).atan();
    let topo_dec =
        ((dec.sin() - rsin_spar) * dra.cos() / (dec.cos() - rcos_spar * ha.cos())).atan();

    topo_dec.to_degrees()
}

/// Convert geocentric right ascension to topocentric right ascension using rigorous formula
/// EVIDENCE from VB6 Transformasi.bas lines 79-102
///
/// Parameters:
/// - latitude_deg: Observer's latitude in degrees
/// - lst_hours: Local Sidereal Time in hours
/// - dec_geo_deg: Geocentric declination in degrees
/// - ra_geo_hours: Geocentric right ascension in hours
/// - parallax_deg: Horizontal parallax in degrees
///
/// Returns: Topocentric right ascension in hours
pub fn geo2topo_ra(
    latitude_deg: f64,
    lst_hours: f64,
    dec_geo_deg: f64,
    ra_geo_hours: f64,
    parallax_deg: f64,
) -> f64 {
    // WGS84 ellipsoid parameters
    let a = 6378137.0; // Semi-major axis in meters
    let b = 6356752.314245; // Semi-minor axis in meters
    let f = 1.0 / 298.257223563; // Flattening

    let h = 0.0; // Height of observer (VB6 uses 0)

    // Convert to radians
    let par = parallax_deg.to_radians();
    // VB6: HA = deg2rad(15# * Modulus(LST - r / 15#, 24#))
    // ra_geo_hours is already in hours, so no need to divide by 15
    let ha = (15.0 * modulus_vb6(lst_hours - ra_geo_hours, 24.0)).to_radians();
    let dec = dec_geo_deg.to_radians();
    let ra = (ra_geo_hours * 15.0).to_radians(); // Convert hours to degrees, then to radians
    let la = latitude_deg.to_radians();

    // Calculate ellipsoid parameters
    let b_a = 1.0 - f;
    let u = (b_a * b_a * la.tan()).atan();

    let rsin = b_a * u.sin() + h * la.sin() / a;
    let rcos = u.cos() + h * la.cos() / a;

    let rsin_spar = rsin * par.sin();
    let rcos_spar = rcos * par.sin();

    // Calculate topocentric right ascension
    let dra = (-rcos_spar * ha.sin() / (dec.cos() - rcos_spar * ha.cos())).atan();
    let topo_ra = modulus_vb6((ra + dra).to_degrees(), 360.0);

    topo_ra / 15.0 // Convert degrees back to hours
}

/// Calculate crescent width (hilal arc) in arcminutes
/// Width depends on elongation, moon semi-diameter, and sun semi-diameter
pub fn calculate_crescent_width(elongation_deg: f64, moon_sd_deg: f64, _sun_sd_deg: f64) -> f64 {
    // Crescent width formula: W = SD * (1 - cos(Elongation))
    // This gives the width of the illuminated part of the moon's disk
    // For small elongation (New Moon), cos(E) ~ 1, Width ~ 0.

    let elongation_rad = elongation_deg.to_radians();
    let width_deg = moon_sd_deg * (1.0 - elongation_rad.cos());

    // Convert to arcminutes
    width_deg * 60.0
}

/// Calculate crescent direction (angle from western horizon)
/// Based on moon azimuth - returns angle from west in degrees
/// VB6: "Arah Hilal" = 270° - Moon_Azimuth
pub fn calculate_crescent_direction(moon_azimuth: f64) -> f64 {
    // Calculate angle from western horizon (270°)
    // Positive = South of West (STB - Selatan Titik Barat)
    // Negative = North of West (UTB - Utara Titik Barat)
    let direction = 270.0 - moon_azimuth;

    // Normalize to -180 to 180
    if direction > 180.0 {
        direction - 360.0
    } else if direction < -180.0 {
        direction + 360.0
    } else {
        direction
    }
}

/// Calculate arah hilal in VB6 format (e.g. 13° 07' 15" STB)
/// Formula: 270° - Moon_Azimuth
/// Positive = STB (Selatan Titik Barat), Negative = UTB (Utara Titik Barat)
pub fn calculate_arah_hilal(moon_azimuth: f64) -> String {
    let direction = 270.0 - moon_azimuth;
    let (d, m, s) = decimal_to_dms(direction.abs());
    let label = if direction >= 0.0 { "STB" } else { "UTB" };
    format!("{}° {:02}' {:02}\" {}", d, m, s, label)
}

/// Calculate hilal position relative to sun in VB6 format (e.g. 1° 01' 31" SM)
/// Formula: Moon_Azimuth - Sun_Azimuth
/// Negative = SM (Selatan Matahari), Positive = UM (Utara Matahari)
/// (Note: Azimuth increases Eastward, so Sun at 257.9 and Moon at 256.8 means Moon is SOUTH of Sun)
pub fn calculate_kedudukan_hilal(moon_azimuth: f64, sun_azimuth: f64) -> String {
    let diff = moon_azimuth - sun_azimuth;
    let (d, m, s) = decimal_to_dms(diff.abs());
    let label = if diff < 0.0 { "SM" } else { "UM" };
    format!("{}° {:02}' {:02}\" {}", d, m, s, label)
}

/// Helper to convert decimal degrees to DMS (Degrees, Minutes, Seconds)
fn decimal_to_dms(decimal: f64) -> (i32, i32, i32) {
    let d = decimal.floor() as i32;
    let m_float = (decimal - d as f64) * 60.0;
    let m = m_float.floor() as i32;
    let s = ((m_float - m as f64) * 60.0).round() as i32;
    (d, m, s)
}

/// Calculate Delta T for a given year and month
/// Delta T = TT - UT in seconds
/// Calculate Delta T for a given year and month
/// Delta T = TT - UT in seconds
pub fn calculate_delta_t(year: i32, month: u8) -> f64 {
    // Delegate to the verified VB6 implementation
    // Use middle of month (day 15) as approximation
    super::sun_vb6::delta_t(year, month, 15.0)
}

/// Format Julian Date to datetime string
pub fn format_jd_to_datetime(jd: f64, timezone: f64) -> String {
    use crate::calendar::julian_day::jd_to_gregorian;

    // Extract time from fractional day
    let jd_adj = jd + 0.5;
    let z = jd_adj.floor();
    let f = jd_adj - z;

    let hour = (f * 24.0).floor() as i32;
    let min_fraction = f * 24.0 - hour as f64;
    let minute = (min_fraction * 60.0).floor() as i32;
    let sec_fraction = min_fraction * 60.0 - minute as f64;
    let second = (sec_fraction * 60.0).floor() as i32;

    // Adjust for timezone. Waktu lokal bisa melewati tengah malam (mis. UTC+9
    // untuk ijtima' 15:56 UT -> 00:56 hari berikutnya) atau mundur ke hari
    // sebelumnya (zona negatif): pergeseran hari ikut dibawa ke tanggal.
    let total_seconds = hour * 3600 + minute * 60 + second;
    let tz_seconds = (timezone * 3600.0) as i32;
    let adjusted_seconds = total_seconds + tz_seconds;

    let day_offset = adjusted_seconds.div_euclid(86400);
    let seconds_of_day = adjusted_seconds.rem_euclid(86400);
    let date = jd_to_gregorian(jd + day_offset as f64);

    let adj_hour = seconds_of_day / 3600;
    let adj_min = (seconds_of_day % 3600) / 60;
    let adj_sec = seconds_of_day % 60;

    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        date.year, date.month, date.day as u8, adj_hour, adj_min, adj_sec
    )
}

/// Calculate moonrise time for a given location and date
/// Returns hours from midnight in local time
pub fn calculate_moonrise(location: &GeoLocation, date: &GregorianDate) -> f64 {
    // This is a placeholder - the actual implementation would be similar to calculate_moonset
    // but using moonrise instead of moonset equations
    calculate_moonset(location, date) // For now, return moonset as placeholder
}

/// Format decimal hours to HH:MM:SS string
pub fn format_time_hms(hours_decimal: f64) -> String {
    let hours = hours_decimal.floor() as i32;
    let min_fraction = hours_decimal - hours as f64;
    let minutes = (min_fraction * 60.0).floor() as i32;
    let sec_fraction = min_fraction * 60.0 - minutes as f64;
    let seconds = (sec_fraction * 60.0).round() as i32;

    format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
}

#[cfg(test)]
mod format_jd_to_datetime_tests {
    use super::format_jd_to_datetime;

    // Ijtima' geosentrik Ramadhan 1448 H: 6 Februari 2027, 15:56:44 UT.
    const IJTIMA_1448_09: f64 = 2461443.1644054684;

    #[test]
    fn utc_plus_9_melewati_tengah_malam() {
        // Ambon / Fakfak (WIT): 00:56:44 tanggal 7 Februari, bukan 6 Februari.
        assert_eq!(format_jd_to_datetime(IJTIMA_1448_09, 9.0), "2027-02-07 00:56:44");
    }

    #[test]
    fn utc_plus_7_tetap_hari_yang_sama() {
        // Jakarta (WIB).
        assert_eq!(format_jd_to_datetime(IJTIMA_1448_09, 7.0), "2027-02-06 22:56:44");
    }

    #[test]
    fn utc_tanpa_zona() {
        assert_eq!(format_jd_to_datetime(IJTIMA_1448_09, 0.0), "2027-02-06 15:56:44");
    }

    #[test]
    fn zona_negatif() {
        assert_eq!(format_jd_to_datetime(IJTIMA_1448_09, -5.0), "2027-02-06 10:56:44");
        // 6 Februari 2027 03:22:30 UT (0,140625 hari, eksak di biner) dengan
        // zona -5 -> 5 Februari 22:22:30 (menit tidak boleh negatif).
        let jd = 2461442.5 + 0.140625;
        assert_eq!(format_jd_to_datetime(jd, -5.0), "2027-02-05 22:22:30");
    }

    #[test]
    fn zona_pecahan() {
        // UTC+5:30: 15:56:44 + 5:30 = 21:26:44 hari yang sama.
        assert_eq!(format_jd_to_datetime(IJTIMA_1448_09, 5.5), "2027-02-06 21:26:44");
    }
}
