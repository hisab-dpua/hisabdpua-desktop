//! Corrected moonset calculation based on VB6 algorithm analysis
//! This file is kept for reference but calculate_moonset is now in ephemeris_utils.rs

use crate::{GeoLocation, GregorianDate};

/// Calculate moonset time using corrected algorithm
/// Returns hours from midnight in local time
pub fn calculate_moonset_corrected(location: &GeoLocation, date: &GregorianDate) -> f64 {
    use crate::astronomy::ephemeris_utils::{
        get_moon_position_data, modulus_vb6, refraction_apparent_altitude, ymd_to_jd,
    };
    use crate::astronomy::sun_vb6::delta_t;

    let l = location.latitude;
    let b = location.longitude;
    let tz = location.timezone;
    let y = date.year;
    let m = date.month as u8;
    let d = date.day;

    let la = l.to_radians();

    // Delta T in days
    let dt = delta_t(y, m, d) / 86400.0;

    // JDE for the date
    let jde = ymd_to_jd(y, m, d);

    // dL = d + Tz/24 (VB6 Astro.bas line 518)
    let d_l = d + tz / 24.0;

    // Get moon position data - now with timezone parameter
    let moon0 = get_moon_position_data(location, y, m, d_l, tz);
    let moon1 = get_moon_position_data(location, y, m, d_l - 1.0, tz);
    let moon2 = get_moon_position_data(location, y, m, d_l + 1.0, tz);

    // hset = 0.7275 * Moon0.Par - RefractionApparentAltitude(0, 1010, 10) / 60
    let refraction_at_horizon = refraction_apparent_altitude(0.0, 1010.0, 10.0) / 60.0;
    let hset = 0.7275 * moon0.parallax - refraction_at_horizon;

    // h0 = Acos((sin(deg2rad(hset)) - sin(La) * sin(deg2rad(Moon0.aD0))) /
    //           (cos(La) * cos(deg2rad(Moon0.aD0))))
    let dec0_rad = moon0.dec.to_radians();
    let cos_h0 =
        (hset.to_radians().sin() - la.sin() * dec0_rad.sin()) / (la.cos() * dec0_rad.cos());
    let cos_h0 = cos_h0.clamp(-1.0, 1.0);
    let h0 = cos_h0.acos();

    // Interpolation coefficients for declination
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

    // Interpolation coefficients for right ascension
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

    // Mx = M0 + rad2deg(h0) / 360
    let mut mx = m0 + h0.to_degrees() / 360.0;

    // Iterative correction
    let mut dm: f64 = 1.0;
    while dm.abs() > 0.0000001 {
        let theta = moon0.gmst + 360.985647 * mx;
        let n = mx + dt / 86400.0;
        let dx = (moon0.dec + 0.5 * n * (a1 + b1 + n * c1)).to_radians();
        let h = (theta + b - (moon0.ra + 0.5 * n * (a2 + b2 + n * c2))).to_radians();
        let sin_alt = la.sin() * dx.sin() + la.cos() * dx.cos() * h.cos();
        let hh = sin_alt.asin().to_degrees();

        let denominator = 360.0 * la.cos() * dx.cos() * h.sin();
        if denominator.abs() < 1e-10 {
            break;
        }
        dm = (hh - hset) / denominator;
        mx += dm;
    }

    // Moonset = ((JDE + Mx + Tz/24 - dt) - YMD2JD(y, m, Int(d))) * 24
    let jd_result = jde + mx + tz / 24.0 - dt;
    let jd_start_of_day = ymd_to_jd(y, m, d.floor());

    let mut moonset_hours = (jd_result - jd_start_of_day) * 24.0;
    while moonset_hours > 24.0 {
        moonset_hours -= 24.0;
    }
    while moonset_hours < 0.0 {
        moonset_hours += 24.0;
    }

    moonset_hours
}
