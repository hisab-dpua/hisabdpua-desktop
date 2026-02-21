// Odeh & Yallop Criteria Verification Command
// Membandingkan hasil perhitungan Metode Map (Best Time) vs Metode Menu (Sunset/Best Time)
// untuk memverifikasi konsistensi implementasi kedua metode

use crate::map::color::VisibilityCode;
use crate::{GeoLocation, GregorianDate};

/// Konversi VisibilityCode ke String
fn code_to_str(code: &VisibilityCode) -> String {
    match code {
        VisibilityCode::A => "A".to_string(),
        VisibilityCode::B => "B".to_string(),
        VisibilityCode::C => "C".to_string(),
        VisibilityCode::D => "D".to_string(),
        VisibilityCode::E => "E".to_string(),
        VisibilityCode::F => "F".to_string(),
        VisibilityCode::G => "G".to_string(),
        VisibilityCode::H => "H".to_string(),
        VisibilityCode::I => "I".to_string(),
        VisibilityCode::J => "J".to_string(),
    }
}

/// Hasil verifikasi untuk satu lokasi
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LocationVerificationResult {
    pub location_name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: f64,

    // === ODEH MAP (Metode Peta - Best Time = Sunset + 4/9 * LagTime) ===
    pub odeh_map_code: String,
    pub odeh_map_arcl: f64,
    pub odeh_map_arcv: f64,
    pub odeh_map_daz: f64,
    pub odeh_map_width: f64,
    pub odeh_map_v_value: f64,
    pub odeh_map_best_time_jd: f64,
    pub odeh_map_lag_hours: f64,
    pub odeh_map_moon_alt_at_best: f64,

    // === ODEH MENU (Metode Menu - Best Time) ===
    pub odeh_menu_code: String,
    pub odeh_menu_arcv: f64,
    pub odeh_menu_width: f64,
    pub odeh_menu_v_value: f64,
    pub odeh_menu_best_time_jd: f64,
    pub odeh_menu_moon_alt: f64,

    pub odeh_codes_match: bool,
    pub odeh_arcv_diff: f64,
    pub odeh_width_diff: f64,

    // === YALLOP MAP (Metode Peta - Best Time) ===
    pub yallop_map_code: String,
    pub yallop_map_arcl: f64,
    pub yallop_map_arcv: f64,
    pub yallop_map_width: f64,
    pub yallop_map_q_value: f64,
    pub yallop_map_best_time_jd: f64,
    pub yallop_map_lag_hours: f64,
    pub yallop_map_moon_alt_at_best: f64,

    // === YALLOP MENU (Metode Menu - Best Time) ===
    pub yallop_menu_code: String,
    pub yallop_menu_arcv: f64,
    pub yallop_menu_width: f64,
    pub yallop_menu_q_value: f64,
    pub yallop_menu_best_time_jd: f64,
    pub yallop_menu_moon_alt: f64,

    pub yallop_codes_match: bool,
    pub yallop_arcv_diff: f64,
    pub yallop_width_diff: f64,
    pub yallop_q_diff: f64,
}

/// Hasil keseluruhan verifikasi Odeh & Yallop untuk semua lokasi uji
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct OdehYallopVerificationResult {
    pub date: String,
    pub conjunction_jd: f64,
    pub is_evening: bool,
    pub locations: Vec<LocationVerificationResult>,
    pub odeh_matches: u32,
    pub yallop_matches: u32,
    pub total_locations: u32,
    pub odeh_match_pct: f64,
    pub yallop_match_pct: f64,
    pub summary: String,
}

/// Command Tauri untuk menjalankan verifikasi Odeh & Yallop
///
/// Membandingkan Map (referensi) vs Menu (yang diuji):
/// - Odeh Map (Best Time) vs Odeh Menu (Best Time) - seharusnya konsisten
/// - Yallop Map (Best Time) vs Yallop Menu (Best Time) - seharusnya konsisten
///
/// Lokasi uji: 8 lokasi representatif per zone (C/D, E, F, I, J)
/// dipilih berdasarkan hasil scan peta 17 Feb 2026
#[tauri::command]
pub fn run_odeh_yallop_verification(
    year: i32,
    month: u8,
    day: u8,
    is_evening: bool,
) -> Result<OdehYallopVerificationResult, String> {
    println!(
        "[RUST] run_odeh_yallop_verification: {}-{:02}-{:02}, is_evening={}",
        year, month, day, is_evening
    );

    // Lokasi uji: 8 titik representatif per zone berdasarkan scan peta 17 Feb 2026
    // Format: (nama, lat, lon, timezone)
    // Zone C/D (visible): Kiribati IDL - barat paling jauh, hilal sudah visible
    // Zone E  (borderline): Pasifik Tengah - batas visibility
    // Zone F  (not visible): Amerika & Eropa - jelas tidak visible
    // Zone I  (geometric impossible - setelah konjungsi, lag negatif): Samudra Hindia Selatan
    // Zone J  (before new moon + lag negatif): Asia Tenggara
    let test_locations: Vec<(&str, f64, f64, f64)> = vec![
        ("Kiribati (IDL)",     20.0,  -180.0, -12.0), // Zone C (Odeh) / D (Yallop)
        ("Pasifik Ekuator",     0.0,  -180.0, -12.0), // Zone E (Odeh) / E (Yallop)
        ("Samoa",             -10.0,  -170.0, -11.0), // Zone E (Odeh) / F (Yallop)
        ("Hawaii",             20.0,  -160.0, -10.0), // Zone E (Odeh) / F (Yallop)
        ("Los Angeles",        34.0,  -118.2,  -8.0), // Zone F (Odeh) / F (Yallop)
        ("London",             51.5,    -0.1,   0.0), // Zone F (Odeh) / F (Yallop)
        ("Samudra Hindia",    -60.0,    80.0,   5.0), // Zone I (Odeh) / I (Yallop)
        ("Jakarta",            -6.2,   106.8,   7.0), // Zone J (Odeh) / J (Yallop)
    ];

    let date = GregorianDate {
        year,
        month,
        day: day as f64,
    };

    // Cari JD konjungsi bulan ini dan bulan sebelumnya
    let conjunction = crate::astronomy::find_conjunction_for_month(year, month);
    let conj_jd_next = conjunction.jd_utc;

    let prev_month = if month == 1 { 12 } else { month - 1 };
    let prev_year = if month == 1 { year - 1 } else { year };
    let conj_prev = crate::astronomy::find_conjunction_for_month(prev_year, prev_month);
    let conj_jd_prev = conj_prev.jd_utc;

    println!(
        "[RUST] Conjunction JD next: {:.6}, prev: {:.6}",
        conj_jd_next, conj_jd_prev
    );

    let mut results: Vec<LocationVerificationResult> = Vec::new();
    let mut odeh_matches = 0u32;
    let mut yallop_matches = 0u32;

    for (name, lat, lon, tz) in &test_locations {
        let location = GeoLocation {
            name: Some(name.to_string()),
            latitude: *lat,
            longitude: *lon,
            elevation: 10.0,
            timezone: *tz,
        };

        println!("[RUST] Processing location: {} ({}, {})", name, lat, lon);

        // --- Odeh Map (Best Time) ---
        let odeh_map = crate::criteria::odeh_map::evaluate_odeh_for_map_detailed(
            &location,
            &date,
            is_evening,
            conj_jd_prev,
            conj_jd_next,
        );

        // --- Odeh Menu (Best Time) ---
        let odeh_menu = crate::criteria::evaluate_odeh(&location, &date, is_evening, conj_jd_next);

        // --- Yallop Map (Best Time) ---
        let yallop_map = crate::criteria::yallop_map::evaluate_yallop_for_map_detailed(
            &location,
            &date,
            is_evening,
            conj_jd_prev,
            conj_jd_next,
        );

        // --- Yallop Menu (Best Time) ---
        let yallop_menu =
            crate::criteria::evaluate_yallop(&location, &date, is_evening, conj_jd_next);

        // Konversi kode visibilitas ke string
        let odeh_map_code = code_to_str(&odeh_map.visibility_code);
        let odeh_menu_code = code_to_str(&odeh_menu.visibility_code);
        let yallop_map_code = code_to_str(&yallop_map.visibility_code);
        let yallop_menu_code = code_to_str(&yallop_menu.visibility_code);

        let odeh_match = odeh_map_code == odeh_menu_code;
        let yallop_match = yallop_map_code == yallop_menu_code;

        if odeh_match {
            odeh_matches += 1;
        }
        if yallop_match {
            yallop_matches += 1;
        }

        let result = LocationVerificationResult {
            location_name: name.to_string(),
            latitude: *lat,
            longitude: *lon,
            timezone: *tz,

            // Odeh Map
            odeh_map_code,
            odeh_map_arcl: odeh_map.arcl,
            odeh_map_arcv: odeh_map.arcv,
            odeh_map_daz: odeh_map.daz,
            odeh_map_width: odeh_map.crescent_width,
            odeh_map_v_value: odeh_map.v_value,
            odeh_map_best_time_jd: odeh_map.best_time_jd,
            odeh_map_lag_hours: odeh_map.lag_time_hours,
            odeh_map_moon_alt_at_best: odeh_map.moon_altitude_at_best,

            // Odeh Menu (q_value di OdehResult sebenarnya adalah V-value = ARCV - threshold)
            odeh_menu_code,
            odeh_menu_arcv: odeh_menu.arcv,
            odeh_menu_width: odeh_menu.crescent_width,
            odeh_menu_v_value: odeh_menu.q_value, // q_value di OdehResult = V-value Odeh
            odeh_menu_best_time_jd: odeh_menu.observation_jd,
            odeh_menu_moon_alt: odeh_menu.moon_altitude,

            odeh_codes_match: odeh_match,
            odeh_arcv_diff: odeh_map.arcv - odeh_menu.arcv,
            odeh_width_diff: odeh_map.crescent_width - odeh_menu.crescent_width,

            // Yallop Map
            yallop_map_code,
            yallop_map_arcl: yallop_map.arcl,
            yallop_map_arcv: yallop_map.arcv,
            yallop_map_width: yallop_map.crescent_width,
            yallop_map_q_value: yallop_map.q_value,
            yallop_map_best_time_jd: yallop_map.best_time_jd,
            yallop_map_lag_hours: yallop_map.lag_time_hours,
            yallop_map_moon_alt_at_best: yallop_map.moon_altitude_at_best,

            // Yallop Menu
            yallop_menu_code,
            yallop_menu_arcv: yallop_menu.arcv,
            yallop_menu_width: yallop_menu.crescent_width,
            yallop_menu_q_value: yallop_menu.q_value,
            yallop_menu_best_time_jd: yallop_menu.observation_jd,
            yallop_menu_moon_alt: yallop_menu.moon_altitude,

            yallop_codes_match: yallop_match,
            yallop_arcv_diff: yallop_map.arcv - yallop_menu.arcv,
            yallop_width_diff: yallop_map.crescent_width - yallop_menu.crescent_width,
            yallop_q_diff: yallop_map.q_value - yallop_menu.q_value,
        };

        results.push(result);
    }

    let total = test_locations.len() as u32;
    let odeh_pct = (odeh_matches as f64 / total as f64) * 100.0;
    let yallop_pct = (yallop_matches as f64 / total as f64) * 100.0;

    let summary = format!(
        "Odeh: {}/{} match ({:.0}%) | Yallop: {}/{} match ({:.0}%)",
        odeh_matches, total, odeh_pct, yallop_matches, total, yallop_pct
    );

    println!("[RUST] Verification complete: {}", summary);

    Ok(OdehYallopVerificationResult {
        date: format!("{}-{:02}-{:02}", year, month, day),
        conjunction_jd: conj_jd_next,
        is_evening,
        locations: results,
        odeh_matches,
        yallop_matches,
        total_locations: total,
        odeh_match_pct: odeh_pct,
        yallop_match_pct: yallop_pct,
        summary,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scan grid koordinat untuk 17 Feb 2026, temukan satu titik representatif per zone
    #[test]
    fn test_scan_zones_17feb2026() {
        let date = GregorianDate { year: 2026, month: 2, day: 17.0 };
        let conj_next = crate::astronomy::find_conjunction_for_month(2026, 2).jd_utc;
        let conj_prev = crate::astronomy::find_conjunction_for_month(2026, 1).jd_utc;

        // Track zone representatif yang sudah ditemukan (Odeh)
        let mut found_odeh: std::collections::HashMap<String, (f64, f64, String)> = std::collections::HashMap::new();
        let mut found_yallop: std::collections::HashMap<String, (f64, f64, String)> = std::collections::HashMap::new();

        // Grid scan: lat dari -60 s/d 70, lon dari -180 s/d 180, step 10 derajat
        let lats: Vec<f64> = (-6..=7).map(|i| i as f64 * 10.0).collect();
        let lons: Vec<f64> = (-18..=18).map(|i| i as f64 * 10.0).collect();

        for lat in &lats {
            for lon in &lons {
                // Estimasi timezone dari longitude
                let tz = (lon / 15.0).round().clamp(-12.0, 14.0);
                let loc = GeoLocation {
                    name: None,
                    latitude: *lat,
                    longitude: *lon,
                    elevation: 10.0,
                    timezone: tz,
                };

                // Odeh Map
                let odeh_map = crate::criteria::odeh_map::evaluate_odeh_for_map_detailed(
                    &loc, &date, true, conj_prev, conj_next,
                );
                let odeh_code = code_to_str(&odeh_map.visibility_code);
                if !found_odeh.contains_key(&odeh_code) {
                    found_odeh.insert(odeh_code.clone(), (*lat, *lon, format!("tz={}", tz)));
                }

                // Yallop Map
                let yallop_map = crate::criteria::yallop_map::evaluate_yallop_for_map_detailed(
                    &loc, &date, true, conj_prev, conj_next,
                );
                let yallop_code = code_to_str(&yallop_map.visibility_code);
                if !found_yallop.contains_key(&yallop_code) {
                    found_yallop.insert(yallop_code.clone(), (*lat, *lon, format!("tz={}", tz)));
                }
            }
        }

        println!("\n=== ZONE SCAN: 17 Feb 2026 (Evening) ===");
        println!("\nODEH - Zone representatif:");
        let mut odeh_zones: Vec<_> = found_odeh.iter().collect();
        odeh_zones.sort_by_key(|(k, _)| k.clone());
        for (zone, (lat, lon, info)) in &odeh_zones {
            println!("  Zone {:2} → lat={:>7.1}, lon={:>8.1}  ({})", zone, lat, lon, info);
        }

        println!("\nYALLOP - Zone representatif:");
        let mut yallop_zones: Vec<_> = found_yallop.iter().collect();
        yallop_zones.sort_by_key(|(k, _)| k.clone());
        for (zone, (lat, lon, info)) in &yallop_zones {
            println!("  Zone {:2} → lat={:>7.1}, lon={:>8.1}  ({})", zone, lat, lon, info);
        }

        // Debug: cetak sunset & moonset hours untuk lokasi barat
        println!("\n--- Debug: sunset & moonset hours (jam lokal) ---");
        println!("{:<20} {:>5} {:>5} | {:>8} {:>8} {:>10}",
            "Lokasi", "Lat", "Lon", "Sunset", "Moonset", "Lag(mnt)");
        let debug_locs: &[(&str, f64, f64, f64)] = &[
            ("Kiribati (IDL)", 20.0, -180.0, -12.0),
            ("Pasifik Ekuator",  0.0, -180.0, -12.0),
            ("Samoa",          -10.0, -170.0, -11.0),
            ("Hawaii",          20.0, -160.0, -10.0),
            ("Los Angeles",     34.0, -118.2,  -8.0),
            ("London",          51.5,   -0.1,   0.0),
            ("Jakarta",         -6.2,  106.8,   7.0),
        ];
        for (name, lat, lon, tz) in debug_locs {
            let loc = GeoLocation { name: None, latitude: *lat, longitude: *lon, elevation: 10.0, timezone: *tz };
            let sunset = crate::astronomy::calculate_sunset(&loc, &date);
            // Untuk tz < -6, panggil moonset dengan date+1 (sore lokal = UT hari berikutnya)
            let moonset = if *tz < -6.0 {
                let next_date = GregorianDate { year: 2026, month: 2, day: 18.0 };
                crate::astronomy::ephemeris_utils::calculate_moonset(&loc, &next_date)
            } else {
                crate::astronomy::ephemeris_utils::calculate_moonset(&loc, &date)
            };
            let lag_min = (moonset - sunset) * 60.0;
            println!("{:<20} {:>5.1} {:>5.1} | {:>8.3} {:>8.3} {:>10.1}",
                name, lat, lon, sunset, moonset, lag_min);
        }

        println!("\nZone Odeh ditemukan: {:?}", {
            let mut keys: Vec<_> = found_odeh.keys().collect();
            keys.sort();
            keys
        });
        println!("Zone Yallop ditemukan: {:?}", {
            let mut keys: Vec<_> = found_yallop.keys().collect();
            keys.sort();
            keys
        });

        // Scan detail di Pasifik Barat (area visible) untuk cari boundary zone
        println!("\n--- Detail scan Pasifik (lon=-180 s/d -120) ---");
        println!("{:<8} {:<8} | {:>6} {:>8} {:>8} | {:>6} {:>8} {:>8}",
            "Lat", "Lon", "Odeh", "ARCV", "V-val", "Yallop", "ARCV", "q");
        for lat in [-30.0_f64, -20.0, -10.0, 0.0, 10.0, 20.0, 30.0].iter() {
            for lon in [-180.0_f64, -170.0, -160.0, -150.0, -140.0, -130.0, -120.0].iter() {
                let tz = (lon / 15.0).round().clamp(-12.0, 14.0);
                let loc = GeoLocation {
                    name: None,
                    latitude: *lat,
                    longitude: *lon,
                    elevation: 10.0,
                    timezone: tz,
                };
                let om = crate::criteria::odeh_map::evaluate_odeh_for_map_detailed(&loc, &date, true, conj_prev, conj_next);
                let ym = crate::criteria::yallop_map::evaluate_yallop_for_map_detailed(&loc, &date, true, conj_prev, conj_next);
                let oc = code_to_str(&om.visibility_code);
                let yc = code_to_str(&ym.visibility_code);
                println!("{:<8.1} {:<8.1} | {:>6} {:>8.3} {:>8.3} | {:>6} {:>8.3} {:>8.3}",
                    lat, lon, oc, om.arcv, om.v_value, yc, ym.arcv, ym.q_value);
            }
        }
    }

    #[test]
    fn test_run_odeh_yallop_verification() {
        // Test dengan tanggal Ramadan 1447 (17 Feb 2026)
        let result = run_odeh_yallop_verification(2026, 2, 17, true);
        assert!(result.is_ok());

        let data = result.unwrap();
        assert_eq!(data.date, "2026-02-17");
        assert_eq!(data.total_locations, 8);
        assert!(data.odeh_match_pct >= 0.0 && data.odeh_match_pct <= 100.0);
        assert!(data.yallop_match_pct >= 0.0 && data.yallop_match_pct <= 100.0);

        println!("\n=== VERIFIKASI ODEH & YALLOP: {} ===", data.date);
        println!("Conjunction JD: {:.6}", data.conjunction_jd);
        println!("Summary: {}", data.summary);
        println!("\n{:<15} | {:<8} | {:<8} | {:<6} | {:<8} | {:<8} | {:<6}",
            "Lokasi", "OdehMap", "OdehMenu", "Match?", "YlpMap", "YlpMenu", "Match?");
        println!("{}", "-".repeat(75));

        for loc in &data.locations {
            println!("{:<15} | {:<8} | {:<8} | {:<6} | {:<8} | {:<8} | {:<6}",
                loc.location_name,
                loc.odeh_map_code,
                loc.odeh_menu_code,
                if loc.odeh_codes_match { "YA" } else { "TIDAK" },
                loc.yallop_map_code,
                loc.yallop_menu_code,
                if loc.yallop_codes_match { "YA" } else { "TIDAK" },
            );
            // Detail numerik untuk semua lokasi
            println!("  Odeh:  ARCV map={:.3} menu={:.3} (diff={:.3}) | W map={:.4} menu={:.4} | V map={:.3} menu={:.3}",
                loc.odeh_map_arcv, loc.odeh_menu_arcv, loc.odeh_arcv_diff,
                loc.odeh_map_width, loc.odeh_menu_width,
                loc.odeh_map_v_value, loc.odeh_menu_v_value);
            println!("  Yallop: ARCV map={:.3} menu={:.3} (diff={:.3}) | W map={:.4} menu={:.4} | q map={:.3} menu={:.3}",
                loc.yallop_map_arcv, loc.yallop_menu_arcv, loc.yallop_arcv_diff,
                loc.yallop_map_width, loc.yallop_menu_width,
                loc.yallop_map_q_value, loc.yallop_menu_q_value);
            println!("  BestTime JD: Odeh map={:.6} menu={:.6} | Yallop map={:.6} menu={:.6}",
                loc.odeh_map_best_time_jd, loc.odeh_menu_best_time_jd,
                loc.yallop_map_best_time_jd, loc.yallop_menu_best_time_jd);
            println!("  Lag(h): Odeh map={:.4}", loc.odeh_map_lag_hours);
        }
    }
}
