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
    pub visibility_level: i32, // 1: Easily Visible, 2: Perfect Conditions, 3: Optical Aid, 4: Not Visible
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
                timezone: 0.0, // UT reference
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

            // Use the existing Odeh criteria evaluation for consistency
            let odeh_result = crate::criteria::odeh::evaluate_odeh(&location, &eval_date);

            // DEBUG: Log zone calculation
            eprintln!("[MAP DEBUG] Location: ({:.2}, {:.2}), q: {:.4}, visibility_type: {}, moon_alt: {:.2}",
                      lat, lon, odeh_result.q_value, odeh_result.visibility_type, odeh_result.moon_altitude);

            // Get the visibility level from the Odeh evaluation
            // The evaluate_odeh function returns q_value and visibility_type
            // We map these to the 4-level system for the map visualization
            // Based on Odeh (2006) standard zones:
            // Zone A (Easily Visible): q >= 5.65 -> Green
            // Zone B (Perfect Conditions): 2 <= q < 5.65 -> Yellow
            // Zone C (Optical Aid): -0.96 <= q < 2 -> Orange
            // Zone D (Not Visible): q < -0.96 -> Red
            let mut level = match odeh_result.visibility_type.as_str() {
                "easily_visible" => 1,             // Zone A: Green
                "visible_perfect_conditions" => 2, // Zone B: Yellow
                "visible_with_optical_aid" => 3,   // Zone C: Orange
                _ => 4,                            // Zone D: Red (not_visible)
            };

            // If moon is below horizon, force not visible
            if odeh_result.moon_altitude <= 0.0 {
                level = 4;
            }

            // NOTE: Untuk visualisasi peta, selalu gunakan gradasi Odeh (4 zona)
            // karena memberikan informasi yang lebih kaya tentang kondisi visibilitas.
            // Kriteria spesifik (MABIMS, LFNU, dll) tetap dihitung di panel hasil,
            // tapi peta selalu menampilkan zona visibilitas standar Odeh.

            zones.push(VisibilityZone {
                latitude: lat,
                longitude_start: lon,
                longitude_end: lon + step,
                step,
                is_visible: odeh_result.is_visible,
                q_value: odeh_result.q_value,
                visibility_level: level,
                criteria: criteria.to_string(),
                map_type,
            });

            lon += step;
        }
        lat += step;
    }

    // DEBUG: Log level distribution before returning
    let mut level_counts = [0usize; 5]; // Index 0-4
    for zone in &zones {
        if zone.visibility_level >= 1 && zone.visibility_level <= 4 {
            level_counts[zone.visibility_level as usize] += 1;
        }
    }
    eprintln!(
        "[MAP DEBUG] Level distribution - L1(Green):{}, L2(Yellow):{}, L3(Orange):{}, L4(Pink):{}",
        level_counts[1], level_counts[2], level_counts[3], level_counts[4]
    );

    zones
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
