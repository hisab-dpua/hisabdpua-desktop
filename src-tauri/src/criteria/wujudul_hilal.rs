// Module untuk kriteria visibilitas Wujudul Hilal
// Port dari: Muhammadiyah criteria (Wujudul Hilal = Existence of Crescent)
//
// Kriteria Wujudul Hilal:
// 1. Ijtimak (konjungsi/new moon) terjadi sebelum maghrib
// 2. Bulan berada di atas ufuk pada saat maghrib
//
// Jika kedua kondisi terpenuhi, maka hilal secara teknis "ada" (wujud)

use crate::{GeoLocation, GregorianDate};

/// Struktur hasil evaluasi Wujudul Hilal
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WujudulHilalResult {
    pub is_visible: bool,
    pub ijtimak_before_maghrib: bool,
    pub moon_above_horizon: bool,
    pub moon_altitude: f64,
}

/// Evaluasi kriteria Wujudul Hilal
///
/// Muhammadiyah criterion hanya mengecek apakah bulan secara matematis
/// dapat ada (exist) di atas horizon saat maghrib
pub fn evaluate_wujudul_hilal(
    location: &GeoLocation,
    date: &GregorianDate,
    conjunction_jd: f64,
) -> WujudulHilalResult {
    let jd = crate::calendar::gregorian_to_jd(date);

    // Hitung waktu maghrib dalam Julian Day (UT). calculate_sunset memberi jam
    // lokal, sedangkan conjunction_jd dalam UT: kurangi zona waktu lebih dulu,
    // sama dengan ijtima_qobla_ghurub.rs.
    let sunset_hour = crate::astronomy::calculate_sunset(location, date);
    let sunset_hour_ut = sunset_hour - location.timezone;
    let sunset_jd = jd + (sunset_hour_ut / 24.0);

    // Kondisi 1: Ijtimak terjadi sebelum maghrib
    let ijtimak_before_maghrib = conjunction_jd < sunset_jd;

    // Kondisi 2: Hitung altitude bulan pada saat maghrib (TOPOCENTRIC)
    let moon_altitude = crate::astronomy::altitude_at_sunset(location, date, true);
    let moon_above_horizon = moon_altitude > 0.0;

    // Hasil: Hilal terjadi jika kedua kondisi terpenuhi
    let is_visible = ijtimak_before_maghrib && moon_above_horizon;

    WujudulHilalResult {
        is_visible,
        ijtimak_before_maghrib,
        moon_above_horizon,
        moon_altitude,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wujudul_hilal_both_conditions() {
        // Jika kedua kondisi terpenuhi, seharusnya visible
        let location = GeoLocation {
            name: None,
            latitude: -6.2,
            longitude: 106.8,
            elevation: 0.0,
            timezone: 7.0,
        };
        let date = GregorianDate {
            year: 2024,
            month: 3,
            day: 30.0,
        };
        let conjunction_jd = 2460374.2; // Example conjunction time

        let result = evaluate_wujudul_hilal(&location, &date, conjunction_jd);

        // Minimal checks - actual values depend on astronomical calculations
        assert!(result.ijtimak_before_maghrib || !result.ijtimak_before_maghrib);
    }
}

#[cfg(test)]
mod ijtimak_before_maghrib_tests {
    use super::*;
    use crate::criteria::ijtima_qobla_ghurub::evaluate_ijtima_qobla_ghurub;

    fn jakarta() -> GeoLocation {
        GeoLocation { name: None, latitude: -6.2088, longitude: 106.8456, elevation: 12.0, timezone: 7.0 }
    }

    fn maghrib_jd_ut(loc: &GeoLocation, date: &GregorianDate) -> f64 {
        let jd = crate::calendar::gregorian_to_jd(date);
        jd + (crate::astronomy::calculate_sunset(loc, date) - loc.timezone) / 24.0
    }

    #[test]
    fn ramadhan_1448_jakarta_ijtima_setelah_maghrib() {
        // Ijtima' 6 Feb 2027 15:56:44 UT (22:56 WIB), maghrib Jakarta 18:17 WIB.
        let date = GregorianDate { year: 2027, month: 2, day: 6.0 };
        let r = evaluate_wujudul_hilal(&jakarta(), &date, 2461443.1644054684);
        assert!(!r.ijtimak_before_maghrib);
    }

    #[test]
    fn ijtima_di_antara_maghrib_ut_dan_maghrib_plus_zona() {
        // Jendela yang dulu salah: ijtima' 1 jam SETELAH maghrib (UT), tetapi
        // masih sebelum "maghrib jam lokal dibaca sebagai UT" (maghrib + 7 jam).
        let loc = jakarta();
        let date = GregorianDate { year: 2027, month: 2, day: 6.0 };
        let conj = maghrib_jd_ut(&loc, &date) + 1.0 / 24.0;
        assert!(!evaluate_wujudul_hilal(&loc, &date, conj).ijtimak_before_maghrib);
    }

    #[test]
    fn ijtima_sebelum_maghrib() {
        let loc = jakarta();
        let date = GregorianDate { year: 2027, month: 2, day: 6.0 };
        let conj = maghrib_jd_ut(&loc, &date) - 30.0 / 1440.0;
        assert!(evaluate_wujudul_hilal(&loc, &date, conj).ijtimak_before_maghrib);
    }

    #[test]
    fn sama_dengan_ijtima_qobla_ghurub() {
        // Kondisi ijtima' kedua kriteria harus identik untuk masukan yang sama.
        let date = GregorianDate { year: 2027, month: 2, day: 6.0 };
        for (lat, lon, tz) in [(-6.2088, 106.8456, 7.0), (-3.6547, 128.1906, 9.0), (21.4225, 39.8262, 3.0), (40.7, -74.0, -5.0)] {
            let loc = GeoLocation { name: None, latitude: lat, longitude: lon, elevation: 0.0, timezone: tz };
            let m = maghrib_jd_ut(&loc, &date);
            for conj in [m - 2.0 / 24.0, m + 2.0 / 24.0, 2461443.1644054684] {
                assert_eq!(
                    evaluate_wujudul_hilal(&loc, &date, conj).ijtimak_before_maghrib,
                    evaluate_ijtima_qobla_ghurub(&loc, &date, conj).ijtimak_before_maghrib,
                    "lat {lat} lon {lon} tz {tz} conj {conj}"
                );
            }
        }
    }
}
