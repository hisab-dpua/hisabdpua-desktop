//! Module untuk berbagai kriteria visibilitas hilal
//!
//! Modul ini menyediakan implementasi berbagai kriteria visibilitas hilal
//! yang digunakan oleh berbagai organisasi Islam di seluruh dunia

pub mod additional;
pub mod danjon;
pub mod ijtima_qobla_ghurub;
pub mod khgt;
pub mod lfnu;
pub mod mabims;
pub mod mabims_map;
pub mod odeh;
pub mod odeh_map;
pub mod turkey;
pub mod turkey_map;
pub mod wujudul_hilal;
pub mod yallop;
pub mod yallop_map; // Map-specific Yallop (uses longitude offset, no timezone)

// Re-export tipe data dan fungsi
pub use additional::{evaluate_kig, evaluate_kriteria_29, KigResult, Kriteria29Result};
pub use ijtima_qobla_ghurub::{evaluate_ijtima_qobla_ghurub, IjtimaQoblaGhuribResult};
pub use khgt::{evaluate_khgt, KhgtResult};
pub use lfnu::{evaluate_lfnu, LfnuResult};
pub use mabims::{evaluate_criteria as evaluate_mabims, evaluate_new_mabims, MabimsResult};
pub use odeh::{evaluate_odeh, OdehResult};
pub use odeh_map::{evaluate_odeh_for_map, evaluate_odeh_for_map_detailed, OdehMapResult};
pub use turkey::{evaluate_turkey, TurkeyResult};
pub use wujudul_hilal::{evaluate_wujudul_hilal, WujudulHilalResult};
pub use yallop::{evaluate_yallop, YallopResult};
pub use yallop_map::{evaluate_yallop_for_map, evaluate_yallop_for_map_detailed, YallopMapResult};

use crate::{GeoLocation, GregorianDate};

/// Enum untuk tipe visibilitas
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize, PartialEq)]
pub enum VisibilityType {
    Visible,
    NotVisible,
    Uncertain,
}

/// Struktur untuk parameter individual dalam evaluasi kriteria
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CriterionParameter {
    /// Nama parameter (e.g., "Moon Altitude", "Elongation", "Moon Age")
    pub name: String,
    /// Nilai aktual yang dihitung
    pub value: f64,
    /// Satuan nilai (e.g., "°", "h", "'")
    pub unit: String,
    /// Nilai minimum yang disyaratkan
    pub threshold: f64,
    /// Apakah parameter ini lolos evaluasi
    pub passed: bool,
}

impl CriterionParameter {
    /// Membuat parameter baru dengan format value dan threshold yang sama
    pub fn new(name: &str, value: f64, unit: &str, threshold: f64) -> Self {
        Self {
            name: name.to_string(),
            value,
            unit: unit.to_string(),
            threshold,
            passed: value >= threshold,
        }
    }

    /// Membuat parameter boolean (untuk kondisi ya/tidak)
    pub fn boolean(name: &str, value: bool) -> Self {
        Self {
            name: name.to_string(),
            value: if value { 1.0 } else { 0.0 },
            unit: "".to_string(),
            threshold: 1.0,
            passed: value,
        }
    }
}

/// Struktur hasil evaluasi visibilitas secara umum dengan detail parameter
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct VisibilityResult {
    pub criteria_name: String,
    pub is_visible: bool,
    pub visibility_type: String,
    pub additional_info: String,
    /// Detail parameter yang dievaluasi (optional untuk backward compatibility)
    pub parameters: Option<Vec<CriterionParameter>>,
}

impl VisibilityResult {
    /// Membuat VisibilityResult baru dengan parameter
    pub fn with_parameters(
        criteria_name: &str,
        is_visible: bool,
        visibility_type: &str,
        additional_info: &str,
        parameters: Vec<CriterionParameter>,
    ) -> Self {
        Self {
            criteria_name: criteria_name.to_string(),
            is_visible,
            visibility_type: visibility_type.to_string(),
            additional_info: additional_info.to_string(),
            parameters: Some(parameters),
        }
    }

    /// Membuat VisibilityResult tanpa parameter (backward compatibility)
    pub fn simple(
        criteria_name: &str,
        is_visible: bool,
        visibility_type: &str,
        additional_info: &str,
    ) -> Self {
        Self {
            criteria_name: criteria_name.to_string(),
            is_visible,
            visibility_type: visibility_type.to_string(),
            additional_info: additional_info.to_string(),
            parameters: None,
        }
    }
}

/// Master function untuk mengevaluasi semua kriteria sekaligus
///
/// # Arguments
/// * `location` - Lokasi pengamatan
/// * `date` - Tanggal Gregorian
/// * `conjunction_jd` - Julian Day dari ijtimak (konjungsi bulan-matahari)
///
/// # Returns
/// HashMap dengan hasil evaluasi untuk setiap kriteria
pub fn evaluate_all_criteria(
    location: &GeoLocation,
    date: &GregorianDate,
    conjunction_jd: f64,
) -> std::collections::HashMap<String, VisibilityResult> {
    let mut results = std::collections::HashMap::new();

    let jd = crate::calendar::gregorian_to_jd(date);
    let sunset_hour = crate::astronomy::calculate_sunset(location, date);
    let sunset_hour_ut = sunset_hour - location.timezone;
    let sunset_jd = jd + (sunset_hour_ut / 24.0);

    println!(
        "📅 Observation date: {}-{}-{}",
        date.year, date.month, date.day
    );
    println!("🌙 Conjunction JD: {}", conjunction_jd);
    println!("🌅 Sunset JD: {}", sunset_jd);
    println!(
        "⏱️  Moon age: {} hours",
        (sunset_jd - conjunction_jd) * 24.0
    );

    // Evaluasi MABIMS Baru (3-6.4)
    let mabims_result = evaluate_new_mabims(location, conjunction_jd, sunset_jd);
    let mabims_params = vec![
        CriterionParameter::new("Moon Altitude", mabims_result.moon_altitude, "°", 3.0),
        CriterionParameter::new("Elongation", mabims_result.geocentric_elongation, "°", 6.4),
    ];
    results.insert(
        "MABIMS".to_string(),
        VisibilityResult::with_parameters(
            "MABIMS Baru",
            mabims_result.is_visible,
            if mabims_result.is_visible {
                "Visible"
            } else {
                "Not Visible"
            },
            &format!(
                "Altitude: {:.2}°, Elongation: {:.2}°",
                mabims_result.moon_altitude, mabims_result.geocentric_elongation
            ),
            mabims_params,
        ),
    );

    // Evaluasi Wujudul Hilal
    let wujudul_result = evaluate_wujudul_hilal(location, date, conjunction_jd);
    let wujudul_params = vec![
        CriterionParameter::boolean(
            "Ijtimak Before Maghrib",
            wujudul_result.ijtimak_before_maghrib,
        ),
        CriterionParameter::boolean("Moon Above Horizon", wujudul_result.moon_above_horizon),
        CriterionParameter::new("Moon Altitude", wujudul_result.moon_altitude, "°", 0.0),
    ];
    results.insert(
        "WujudulHilal".to_string(),
        VisibilityResult::with_parameters(
            "Wujudul Hilal",
            wujudul_result.is_visible,
            if wujudul_result.is_visible {
                "Visible"
            } else {
                "Not Visible"
            },
            &format!(
                "Ijtimak before maghrib: {}, Moon altitude: {:.2}°",
                wujudul_result.ijtimak_before_maghrib, wujudul_result.moon_altitude
            ),
            wujudul_params,
        ),
    );

    // Evaluasi Turkey (menggunakan topocentric)
    let turkey_result = evaluate_turkey(location, date, true);
    let turkey_params = vec![
        CriterionParameter::new("Moon Altitude", turkey_result.moon_altitude, "°", 5.0),
        CriterionParameter::new("Elongation", turkey_result.elongation, "°", 8.0),
    ];
    results.insert(
        "Turkey".to_string(),
        VisibilityResult::with_parameters(
            "Turkey (Diyanet)",
            turkey_result.is_visible,
            if turkey_result.is_visible {
                "Visible"
            } else {
                "Not Visible"
            },
            &format!(
                "Altitude: {:.2}°, Elongation: {:.2}°",
                turkey_result.moon_altitude, turkey_result.elongation
            ),
            turkey_params,
        ),
    );

    // Evaluasi Odeh - Default to true for is_evening as it's the standard for Hilal calculation
    let odeh_result = evaluate_odeh(location, date, true, conjunction_jd);
    // Label zona Odeh (2004). Kode warna dipetakan menurut arti zona (lihat
    // odeh::odeh_zone): A->A, B->B, C->D, D->F.
    let odeh_visibility_label = match below_horizon_reason(odeh_result.visibility_code) {
        Some(_) => "Not computed".to_string(),
        None => match odeh_result.visibility_code {
            crate::map::color::VisibilityCode::A => "Zone A: Visible by naked eye".to_string(),
            crate::map::color::VisibilityCode::B => {
                "Zone B: Visible by optical aid, could be seen by naked eye".to_string()
            }
            crate::map::color::VisibilityCode::D => "Zone C: Visible by optical aid only".to_string(),
            _ => "Zone D: Not visible even by optical aid".to_string(),
        },
    };
    let odeh_params = vec![
        CriterionParameter::new("ARCV", odeh_result.arcv, "°", 0.0),
        CriterionParameter::new("Crescent Width", odeh_result.crescent_width, "'", 0.0),
        // Batas bawah zona C (terlihat dengan alat optik), Odeh 2004.
        CriterionParameter::new("V-Value", odeh_result.q_value, "", -0.96),
    ];
    let odeh_details = match below_horizon_reason(odeh_result.visibility_code) {
        Some(reason) => format!("Not computed: {}", reason),
        None => format!(
            "ARCV: {:.2}°, Width: {:.2}', V: {:.3}",
            odeh_result.arcv, odeh_result.crescent_width, odeh_result.q_value
        ),
    };
    results.insert(
        "Odeh".to_string(),
        VisibilityResult::with_parameters(
            "Odeh",
            odeh_result.is_visible,
            &odeh_visibility_label,
            &odeh_details,
            odeh_params,
        ),
    );

    // Evaluasi Ijtima Qobla Ghurub
    let ijtima_result = evaluate_ijtima_qobla_ghurub(location, date, conjunction_jd);
    let ijtima_params = vec![CriterionParameter::boolean(
        "Ijtimak Before Maghrib",
        ijtima_result.ijtimak_before_maghrib,
    )];
    results.insert(
        "IjtimaQoblaGhurub".to_string(),
        VisibilityResult::with_parameters(
            "Ijtima Qobla Ghurub",
            ijtima_result.is_visible,
            if ijtima_result.is_visible {
                "Visible"
            } else {
                "Not Visible"
            },
            &format!(
                "Ijtimak sebelum maghrib: {}",
                ijtima_result.ijtimak_before_maghrib
            ),
            ijtima_params,
        ),
    );

    // Evaluasi KHGT (Global Scan — dari timur ke barat)
    let khgt_result = evaluate_khgt(location, date, true);
    let mut khgt_params = vec![
        CriterionParameter::boolean("Ijtima Before Midnight UTC", khgt_result.ijtima_ok),
        CriterionParameter::boolean("Global Visible", khgt_result.global_visible),
    ];
    // Tambahkan info lokasi paling timur yang memenuhi
    if khgt_result.global_visible {
        khgt_params.push(CriterionParameter::new("Earliest Altitude", khgt_result.earliest_altitude, "°", 5.0));
        khgt_params.push(CriterionParameter::new("Earliest Elongation", khgt_result.earliest_elongation, "°", 8.0));
        khgt_params.push(CriterionParameter::new("Earliest Lat", khgt_result.earliest_lat, "°", 0.0));
        khgt_params.push(CriterionParameter::new("Earliest Lon", khgt_result.earliest_lon, "°", 0.0));
    }
    // Info lokasi user
    khgt_params.push(CriterionParameter::new("Moon Altitude (lokal)", khgt_result.moon_altitude, "°", 5.0));
    khgt_params.push(CriterionParameter::new("Elongation (lokal)", khgt_result.elongation, "°", 8.0));

    let khgt_info = if khgt_result.is_visible {
        format!(
            "Global Visible — lokasi paling timur: ({:.0}°, {:.0}°) Alt: {:.2}°, Elo: {:.2}°",
            khgt_result.earliest_lat, khgt_result.earliest_lon,
            khgt_result.earliest_altitude, khgt_result.earliest_elongation
        )
    } else if !khgt_result.ijtima_ok {
        "Not Visible — Ijtimak belum terjadi sebelum 00:00 UTC".to_string()
    } else {
        "Not Visible — Tidak ada lokasi di dunia yang memenuhi kriteria".to_string()
    };

    results.insert(
        "KHGT".to_string(),
        VisibilityResult::with_parameters(
            "KHGT (Kalender Hijriah Global Tunggal)",
            khgt_result.is_visible,
            if khgt_result.is_visible {
                "Visible"
            } else {
                "Not Visible"
            },
            &khgt_info,
            khgt_params,
        ),
    );

    // Evaluasi Yallop
    let yallop_result = evaluate_yallop(location, date, true, conjunction_jd);
    let yallop_params = vec![
        CriterionParameter::new("ARCV", yallop_result.arcv, "°", 0.0),
        CriterionParameter::new("Crescent Width", yallop_result.crescent_width, "'", 0.0),
        // Batas bawah zona D (terlihat dengan alat optik), Yallop 1997.
        CriterionParameter::new("Q-Value", yallop_result.q_value, "", -0.232),
    ];
    let (yallop_label, yallop_details) = match below_horizon_reason(yallop_result.visibility_code) {
        Some(reason) => ("Not computed".to_string(), format!("Not computed: {}", reason)),
        None => (
            format!("Zone {}", yallop_result.visibility_type),
            format!(
                "ARCV: {:.2}°, Width: {:.2}', q-value: {:.3}",
                yallop_result.arcv, yallop_result.crescent_width, yallop_result.q_value
            ),
        ),
    };
    results.insert(
        "Yallop".to_string(),
        VisibilityResult::with_parameters(
            "Yallop",
            yallop_result.is_visible,
            &yallop_label,
            &yallop_details,
            yallop_params,
        ),
    );

    results
}

/// Hilal di bawah ufuk atau sebelum ijtima': q (Yallop) dan V (Odeh) tidak
/// terdefinisi karena best time Tb = Ts + 4/9 Lag memerlukan Lag > 0 (Yallop 1997,
/// pers. 4.1). Ditampilkan sebagai kategori tersendiri, seperti peta R.H. van Gent
/// ("moonset before sunset", "before conjunction") dan IAC.
fn below_horizon_reason(code: crate::map::color::VisibilityCode) -> Option<&'static str> {
    use crate::map::color::VisibilityCode as V;
    match code {
        V::I => Some("moonset before sunset"),
        V::J => Some("moonset before sunset, sunset before conjunction"),
        V::G => Some("sunset before conjunction"),
        V::H => Some("no sunset or moonset found"),
        _ => None,
    }
}
