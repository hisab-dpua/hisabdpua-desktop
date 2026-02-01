//! Module untuk logika visualisasi peta

use serde::{Deserialize, Serialize};

/// Tipe peta visibilitas: New Crescent (awal bulan) atau Old Crescent (akhir bulan)
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum VisibilityMapType {
    NewCrescent, // Awal bulan - setelah konjungsi
    OldCrescent, // Akhir bulan - sebelum konjungsi
}

impl Default for VisibilityMapType {
    fn default() -> Self {
        VisibilityMapType::NewCrescent
    }
}

/// Struktur untuk zona visibilitas hilal
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct VisibilityZone {
    pub latitude: f64,
    pub longitude_start: f64,
    pub longitude_end: f64,
    pub step: f64,
    pub is_visible: bool,
    pub q_value: f64,
    pub visibility_level: i32, // 1: Zone A (Easily Visible), 2: Zone B (Perfect Conditions), 3: Zone C (Optical Aid), 4: Zone D (Not Visible), 5: Impossible
    pub criteria: String,
    pub map_type: VisibilityMapType, // Tipe peta: New atau Old Crescent
}

/// Struktur untuk data hilal mendalam (digunakan oleh Detail view)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetailedHilalData {
    pub conjunction_jd: f64,
    pub conjunction_date: String,
    pub sunset_time: f64,
    pub moonset_time: f64,
    pub moon_age_hours: f64,
    pub moon_altitude: f64,
    pub moon_azimuth: f64,
    pub sun_altitude: f64,
    pub sun_azimuth: f64,
    pub elongation: f64,
    pub moon_distance_km: f64,
    pub sun_distance_km: f64,
    pub moon_semidiameter: f64,
    pub sun_semidiameter: f64,
    pub parallax: f64,
    pub refraction: f64,
    pub arcv: f64,
    pub crescent_width: f64,
    pub day_name: String,
}

/// Struktur untuk kurva jadwal shalat di peta
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrayerTimeCurve {
    pub name: String,
    pub points: Vec<(f64, f64)>, // (lat, lon) pairs
}

/// Fungsi untuk menghitung zona visibilitas (internal) - High Fidelity Version
///
/// # Arguments
/// * `observation_jd` - Julian Day tanggal observasi
/// * `criteria` - Kriteria visibilitas (ODEH, MABIMS, dll)
/// * `step_degrees` - Resolusi grid dalam derajat
/// * `map_type` - Tipe peta: NewCrescent (awal bulan) atau OldCrescent (akhir bulan)
pub fn calculate_visibility_zones_internal(
    observation_jd: f64,
    criteria: &str,
    step_degrees: f64,
    map_type: VisibilityMapType,
) -> Vec<VisibilityZone> {
    let mut zones = Vec::new();

    // 1. Cari Konjungsi terdekat
    let obs_date = crate::calendar::jd_to_gregorian(observation_jd);
    let conjunction = crate::astronomy::conjunction::find_conjunction(&obs_date);
    let conj_jd = conjunction.jd_utc;

    // Grid untuk latitude dan longitude
    let lat_start = -60.0;
    let lat_end = 60.0;
    let lon_start = -180.0;
    let lon_end = 180.0;

    let step = step_degrees.max(1.0).min(5.0);

    let mut lat = lat_start;
    while lat < lat_end {
        let mut lon = lon_start;
        while lon < lon_end {
            let location = crate::GeoLocation {
                name: None,
                latitude: lat,
                longitude: lon,
                elevation: 0.0,
                timezone: lon / 15.0, // Use approximate local timezone to handle day wrapping correctly
            };

            // Tentukan tanggal evaluasi berdasarkan tipe peta
            let eval_date = match map_type {
                VisibilityMapType::NewCrescent => {
                    // New Crescent: evaluasi pada tanggal observasi (setelah konjungsi)
                    obs_date.clone()
                }
                VisibilityMapType::OldCrescent => {
                    // Old Crescent: evaluasi pada tanggal SEBELUM observasi (sebelum konjungsi)
                    // Old crescent terlihat di akhir bulan, sehari sebelum konjungsi
                    let prev_jd = observation_jd - 1.0;
                    crate::calendar::jd_to_gregorian(prev_jd)
                }
            };

            // Hitung sunset di lokasi ini (UT)
            let sunset_hour = crate::astronomy::calculate_sunset(&location, &eval_date);

            // Perlakuan jika tidak ada sunset (kutub)
            if sunset_hour > 900.0 {
                lon += step;
                continue;
            }

            // Hitung JD lokal untuk kriteria yang membutuhkan JD (seperti MABIMS)
            // Kita gunakan waktu sunset sebagai pendekatan waktu observasi
            let jd_midnight = crate::calendar::gregorian_to_jd(&eval_date);
            let sunset_ut = sunset_hour - location.timezone;
            let obs_jd_local = jd_midnight + (sunset_ut / 24.0);

            // Evaluasi berdasarkan kriteria yang dipilih
            let (is_visible_criteria, level_criteria, q_value_criteria) = match criteria {
                "ODEH" => {
                    let res = crate::criteria::odeh::evaluate_odeh(&location, &eval_date);
                    let lvl = match res.visibility_type.as_str() {
                        "easily_visible" => 1,             // Zone A: Green
                        "visible_perfect_conditions" => 2, // Zone B: Yellow
                        "visible_with_optical_aid" => 3,   // Zone C: Orange
                        _ => 4,                            // Zone D: Red
                    };
                    (res.is_visible, lvl, res.q_value)
                }
                "MABIMS" => {
                    let res = crate::criteria::mabims::evaluate_new_mabims(
                        &location,
                        conj_jd,
                        obs_jd_local,
                    );
                    // Map visible -> 1 (Green), Not visible -> 4 (Red)
                    let lvl = if res.is_visible { 1 } else { 4 };
                    (res.is_visible, lvl, 0.0)
                }
                "TURKEY" => {
                    let res =
                        crate::criteria::turkey::evaluate_turkey(&location, &eval_date, false);
                    let lvl = if res.is_visible { 1 } else { 4 };
                    (res.is_visible, lvl, 0.0)
                }
                "LFNU" => {
                    let res = crate::criteria::lfnu::evaluate_lfnu(&location, &eval_date);
                    let lvl = if res.is_visible { 1 } else { 4 };
                    (res.is_visible, lvl, 0.0)
                }
                "WUJUDUL_HILAL" => {
                    // Wujudul Hilal membutuhkan conjunction_jd
                    let res = crate::criteria::wujudul_hilal::evaluate_wujudul_hilal(
                        &location, &eval_date, conj_jd,
                    );
                    let lvl = if res.is_visible { 1 } else { 4 };
                    (res.is_visible, lvl, 0.0)
                }
                "IQG" => {
                    // Ijtima Qobla Ghurub
                    let res = crate::criteria::ijtima_qobla_ghurub::evaluate_ijtima_qobla_ghurub(
                        &location, &eval_date, conj_jd,
                    );
                    let lvl = if res.is_visible { 1 } else { 4 };
                    (res.is_visible, lvl, 0.0)
                }
                "DANJON" => {
                    let res = crate::criteria::danjon::evaluate_danjon(&location, &eval_date);
                    let lvl = if res.is_visible { 1 } else { 4 };
                    (res.is_visible, lvl, 0.0)
                }
                "KHGT" => {
                    let res = crate::criteria::khgt::evaluate_khgt(&location, &eval_date, true);
                    let lvl = if res.is_visible { 1 } else { 4 };
                    (res.is_visible, lvl, 0.0)
                }
                _ => {
                    // Fallback to Odeh or basic check?
                    // Use basic check from old map implementation if unknown
                    let basic_visible =
                        check_visibility_at_location(&location, &eval_date, criteria);
                    let lvl = if basic_visible { 1 } else { 4 };
                    (basic_visible, lvl, 0.0)
                }
            };

            let mut level = level_criteria;

            // Check for geometric impossibility (Zone 5)
            // This overrides the Odeh calculation if the sighting is geometrically impossible
            let is_impossible = check_impossible_sighting(&location, &eval_date, map_type, conj_jd);

            if is_impossible {
                level = 5; // Zone 5: Impossible (Dark Red)
            }
            // NOTE: We don't check moon_altitude <= 0 here because:
            // 1. Odeh's q-value already accounts for altitude
            // 2. If altitude <= 0, q will be very negative and fall into Zone D (Not Visible)
            // 3. Zone 5 should ONLY be for geometrically impossible cases (moonset before sunset, etc.)

            // NOTE: Level reflects the selected criteria's visibility status.
            // For Odeh: 1-4 (Green to Red)
            // For Others: 1 (Visible/Green) or 4 (Not Visible/Red)

            zones.push(VisibilityZone {
                latitude: lat,
                longitude_start: lon,
                longitude_end: lon + step,
                step,
                is_visible: is_visible_criteria && !is_impossible,
                q_value: q_value_criteria,
                visibility_level: level,
                criteria: criteria.to_string(),
                map_type,
            });

            lon += step;
        }
        lat += step;
    }

    // DEBUG: Log level distribution before returning
    let mut level_counts = [0usize; 6]; // Index 0-5
    for zone in &zones {
        if zone.visibility_level >= 1 && zone.visibility_level <= 5 {
            level_counts[zone.visibility_level as usize] += 1;
        }
    }
    eprintln!(
        "[MAP DEBUG] Level distribution - L1(Green):{}, L2(Yellow):{}, L3(Orange):{}, L4(Pink):{}, L5(Impossible):{}",
        level_counts[1], level_counts[2], level_counts[3], level_counts[4], level_counts[5]
    );

    zones
}

/// Check if crescent sighting is geometrically impossible
///
/// Criteria for impossibility:
/// - NewCrescent (Waxing): Moon sets before Sun OR conjunction after sunset (topocentric)
/// - OldCrescent (Waning): Moon rises after Sun OR conjunction after sunrise (topocentric)
/// - Moon below horizon at observation time
fn check_impossible_sighting(
    location: &crate::GeoLocation,
    date: &crate::GregorianDate,
    map_type: VisibilityMapType,
    conj_jd: f64,
) -> bool {
    match map_type {
        VisibilityMapType::NewCrescent => {
            // For New Crescent (after conjunction)
            // Impossible if: moon sets before sun OR conjunction happens after sunset

            // Calculate sunset and moonset times
            let jd = crate::calendar::gregorian_to_jd(date);
            let sunset_hour = crate::astronomy::calculate_sunset(location, date);
            let moonset_hour = crate::astronomy::calculate_moonset(location, date);

            // Calculate sunset JD
            let sunset_hour_ut = sunset_hour - location.timezone;
            let sunset_jd = jd + (sunset_hour_ut / 24.0);

            // Debug logging (only for a few sample points to avoid spam)
            if (location.latitude - 0.0).abs() < 0.1 && (location.longitude - 0.0).abs() < 0.1 {
                eprintln!(
                    "[IMPOSSIBLE CHECK] NewCrescent at ({:.2}, {:.2})",
                    location.latitude, location.longitude
                );
                eprintln!(
                    "  sunset_hour: {:.4}, moonset_hour: {:.4}",
                    sunset_hour, moonset_hour
                );
                eprintln!("  conj_jd: {:.4}, sunset_jd: {:.4}", conj_jd, sunset_jd);
            }

            // Condition 1: Moonset before sunset (impossible to see)
            if moonset_hour < sunset_hour {
                return true;
            }

            // Condition 2: Conjunction after sunset (moon hasn't been "born" yet at sunset)
            if conj_jd > sunset_jd {
                return true;
            }

            false
        }
        VisibilityMapType::OldCrescent => {
            // For Old Crescent (before conjunction)
            // Impossible if: moon rises after sun OR conjunction happens before sunrise

            // Calculate sunrise and moonrise times
            let jd = crate::calendar::gregorian_to_jd(date);
            let sunrise_hour = crate::astronomy::calculate_sunrise(location, date);
            let moonrise_hour = crate::astronomy::calculate_moonrise(location, date);

            // Calculate sunrise JD
            let sunrise_hour_ut = sunrise_hour - location.timezone;
            let sunrise_jd = jd + (sunrise_hour_ut / 24.0);

            // Debug logging (only for a few sample points to avoid spam)
            if (location.latitude - 0.0).abs() < 0.1 && (location.longitude - 0.0).abs() < 0.1 {
                eprintln!(
                    "[IMPOSSIBLE CHECK] OldCrescent at ({:.2}, {:.2})",
                    location.latitude, location.longitude
                );
                eprintln!(
                    "  sunrise_hour: {:.4}, moonrise_hour: {:.4}",
                    sunrise_hour, moonrise_hour
                );
                eprintln!("  conj_jd: {:.4}, sunrise_jd: {:.4}", conj_jd, sunrise_jd);
            }

            // Condition 1: Moonrise after sunrise (impossible to see)
            if moonrise_hour > sunrise_hour {
                return true;
            }

            // Condition 2: Conjunction before sunrise (moon already "died")
            if conj_jd < sunrise_jd {
                return true;
            }

            false
        }
    }
}

/// Check visibilitas di lokasi tertentu menggunakan algoritma akurat
fn check_visibility_at_location(
    location: &crate::GeoLocation,
    date: &crate::GregorianDate,
    criteria: &str,
) -> bool {
    // Gunakan perhitungan toposentris yang akurat (sesuai VB6/AHC)
    // Altitude
    let altitude = crate::astronomy::hilal::altitude_at_sunset(location, date, true);

    // Jika altitude sudah pasti di bawah limit minimum kriteria terendah (-10), skip perhitungan berat lainnya
    if altitude < -10.0 {
        return false;
    }

    // Elongation
    let elongation = crate::astronomy::hilal::elongation_at_sunset(location, date, true);

    // Moon Age
    let moon_age = crate::astronomy::hilal::moon_age_at_sunset(location, date);

    // Evaluasi berdasarkan kriteria
    // TODO: Update dengan kriteria yang lebih lengkap/akurat sesuai setting
    match criteria {
        "MABIMS" => {
            // MABIMS Baru (Neo-MABIMS 2016): Alt >= 3.0 && Elong >= 6.4
            // MABIMS Lama (2-3-8): Alt >= 2.0 && Elong >= 3.0 && Age >= 8.0

            // Implementasi Default: Neo-MABIMS (karena lebih standar sekarang)
            // Namun code sebelumnya mengimplikasikan MABIMS Lama.
            // Mari kita support keduanya atau gunakan yang lebih umum.
            // Untuk keamanan, kita gunakan Neo-MABIMS sebagai "MABIMS" default jika tidak dispesifikasikan

            // Cek jika user mengharapkan old criteria dari UI?
            // CriteriaPanel.js menyebutkan "Alt >= 3, Age >= 8" -> Ini campuran aneh.
            // Mari gunakan Neo-MABIMS yang standar: 3 derajat & 6.4 derajat elongasi
            altitude >= 3.0 && elongation >= 6.4
        }
        "ODEH" => {
            // Odeh Criteria (Visual)
            // Kompleks, tapi simplifikasinya:
            // V = ARCV - ( -0.1018*width^3 + 0.7319*width^2 - 6.3226*width + 7.1651 )
            // Jika V >= 5.65 -> Visible

            // Gunakan simplifikasi parameter input saja untuk peta cepat:
            // Alt >= 2.0 && Elong >= 8.0 (sesuai kode sebelumnya)
            altitude >= 5.0 && elongation >= 8.0 // Kode sebelumnya 5 & 8
        }
        "LFNU" => {
            // LFNU (Lembaga Falakiyah NU)
            // Imkanur Rukyat NU: Alt >= 3 derajat & Elong >= 6.4 derajat (Sama dengan Neo-MABIMS)
            // Atau Qat'iyur Rukyat: Alt >= 4 derajat
            altitude >= 3.0 && elongation >= 6.4
        }
        "TURKEY" => altitude >= 5.0 && elongation >= 8.0,
        "WujudulHilal" => {
            // Muhammadiyah: Disk piringan atas > 0 setelah matahari terbenam
            // Moonset > Sunset
            // Secara matematis: Altitude (geocentric) > 0 ATAU Altitude (topocentric) > 0?
            // Biasanya Wujudul Hilal menggunakan Geocentric center > 0
            // Tapi untuk peta visibilitas umum, Topo > 0 cukup mendekati logika "wujud"
            altitude > 0.0
        }
        _ => altitude >= 2.0 && elongation >= 3.0, // Fallback conservative
    }
}

/// Fungsi untuk menghitung kurva jadwal shalat
pub fn calculate_prayer_curves(_date_jd: f64, _timezone: f64) -> Vec<PrayerTimeCurve> {
    // TODO: Implementasi perhitungan kurva shalat
    vec![]
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_sacramento_moonset() {
        let lat = 38.58;
        let lon = -121.49;
        let date = crate::GregorianDate {
            year: 2026,
            month: 2,
            day: 17.0,
        };
        let location = crate::GeoLocation {
            name: Some("Sac".into()),
            latitude: lat,
            longitude: lon,
            elevation: 0.0,
            timezone: lon / 15.0,
        };

        let moonset = crate::astronomy::calculate_moonset(&location, &date);
        let sunset = crate::astronomy::calculate_sunset(&location, &date);

        println!("Sacramento 17 Feb 2026:");
        println!("Sunset: {}", sunset);
        println!("Moonset: {}", moonset);

        let diff = moonset - sunset;
        println!("Lag (hours): {}", diff);

        // Moonset should be after Sunset for visibility (positive lag)
        // And generally within 1-2 hours for a new crescent
        if moonset > sunset {
            println!("✅ Moonset after Sunset (Visible Candidate)");
        } else {
            println!("❌ Moonset before Sunset (Impossible)");
        }
    }
}
