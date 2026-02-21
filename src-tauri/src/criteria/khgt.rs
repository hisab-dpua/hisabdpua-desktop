// Module untuk kriteria KHGT (Kalender Hijriah Global Tunggal)
// Berdasarkan kriteria Istanbul 2016 yang diadopsi Muhammadiyah
//
// Kriteria GLOBAL:
// 1. Ijtimak terjadi sebelum 00:00 UTC tanggal observasi +1
// 2. Di MANA PUN di dunia, pada saat maghrib lokal:
//    - Tinggi bulan (Toposentrik) ≥ 5°
//    - Elongasi (Geosentrik) ≥ 8°
//
// Jika ada SATU SAJA lokasi di dunia yang memenuhi, maka hasilnya Visible.
// Lokasi yang dilaporkan adalah lokasi PALING TIMUR yang memenuhi
// (sunset paling awal = pengamat pertama yang bisa melihat hilal).

use crate::{GeoLocation, GregorianDate};

/// Struktur hasil evaluasi KHGT criteria
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct KhgtResult {
    pub is_visible: bool,
    /// Altitude bulan di lokasi user (untuk informasi)
    pub moon_altitude: f64,
    /// Elongasi di lokasi user (untuk informasi)
    pub elongation: f64,
    /// Apakah altitude ≥ 5° di lokasi user
    pub altitude_ok: bool,
    /// Apakah elongasi ≥ 8° di lokasi user
    pub elongation_ok: bool,
    /// Apakah ijtimak sebelum midnight UTC
    pub ijtima_ok: bool,
    /// Apakah kriteria terpenuhi secara global (di mana pun di dunia)
    pub global_visible: bool,
    /// Altitude di lokasi paling timur yang memenuhi
    pub earliest_altitude: f64,
    /// Elongasi di lokasi paling timur yang memenuhi
    pub earliest_elongation: f64,
    /// Latitude lokasi paling timur yang memenuhi
    pub earliest_lat: f64,
    /// Longitude lokasi paling timur yang memenuhi
    pub earliest_lon: f64,
}

/// Evaluasi kriteria KHGT (Kalender Hijriah Global Tunggal)
/// Melakukan scan global untuk mencari apakah ada lokasi di dunia
/// yang memenuhi kriteria altitude ≥ 5° dan elongasi ≥ 8°.
///
/// Scan dimulai dari timur (longitude +180) ke barat (-180),
/// sehingga lokasi pertama yang memenuhi adalah yang sunset paling awal.
pub fn evaluate_khgt(
    location: &GeoLocation,
    date: &GregorianDate,
    _use_topocentric: bool,
) -> KhgtResult {
    // === 1. Cek ijtimak (syarat global) ===
    let jd_start = crate::calendar::gregorian_to_jd(date);
    let midnight_end_utc = jd_start + 1.0;

    let conj = crate::astronomy::conjunction::find_conjunction(date);
    let ijtima_ok = conj.jd_utc < midnight_end_utc;

    // === 2. Hitung nilai di lokasi user (untuk informasi) ===
    let moon_altitude = crate::astronomy::altitude_at_sunset(location, date, true);
    let elongation = crate::astronomy::elongation_at_sunset(location, date, false);
    let altitude_ok = moon_altitude >= 5.0;
    let elongation_ok = elongation >= 8.0;

    // === 3. Global scan — dari timur ke barat ===
    // Scan grid: setiap 15° longitude, setiap 15° latitude (-60 s/d 60)
    // Mulai dari lon +180 (paling timur) ke -165 (paling barat)
    // Lokasi pertama yang ditemukan = sunset paling awal
    let mut earliest_altitude: f64 = 0.0;
    let mut earliest_elongation: f64 = 0.0;
    let mut earliest_lat: f64 = 0.0;
    let mut earliest_lon: f64 = 0.0;
    let mut global_visible = false;

    if ijtima_ok {
        // Scan dari timur ke barat: 180, 165, 150, ..., -150, -165
        'outer: for lon_step in 0..24_i32 {
            let lon = 180.0 - lon_step as f64 * 15.0; // 180, 165, 150, ..., -165
            let tz = (lon / 15.0).round();

            for lat_step in -4..=4_i32 {
                let lat = lat_step as f64 * 15.0; // -60 s/d 60

                let scan_loc = GeoLocation {
                    name: None,
                    latitude: lat,
                    longitude: lon,
                    elevation: 0.0,
                    timezone: tz,
                };

                let alt = crate::astronomy::altitude_at_sunset(&scan_loc, date, true);
                let elo = crate::astronomy::elongation_at_sunset(&scan_loc, date, false);

                if alt >= 5.0 && elo >= 8.0 {
                    global_visible = true;
                    earliest_altitude = alt;
                    earliest_elongation = elo;
                    earliest_lat = lat;
                    earliest_lon = lon;
                    break 'outer; // Lokasi paling timur ditemukan
                }
            }
        }
    }

    let is_visible = ijtima_ok && global_visible;

    KhgtResult {
        is_visible,
        moon_altitude,
        elongation,
        altitude_ok,
        elongation_ok,
        ijtima_ok,
        global_visible,
        earliest_altitude,
        earliest_elongation,
        earliest_lat,
        earliest_lon,
    }
}
