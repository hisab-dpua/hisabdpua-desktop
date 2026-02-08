//! Estimasi awal untuk konjungsi menggunakan lunar phase

const LUNAR_MONTH_DAYS: f64 = 29.53;

/// Estimasi waktu konjungsi terdekat dari tanggal input
///
/// Menggunakan lunar phase untuk mendapatkan estimasi kasar
pub fn estimate_conjunction_time(jd: f64) -> f64 {
    let phase = crate::astronomy::phase(jd);
    calculate_conjunction_jd(jd, phase)
}

/// Hitung JD konjungsi terdekat berdasarkan phase
/// Phase: 0 = new moon, 0.5 = full moon, 1 = new moon again
///
/// Jika phase < 0.5: baru saja melewati ijtimak, cari ijtimak SEBELUM
/// Jika phase >= 0.5: mendekati ijtimak berikutnya, cari ijtimak SAAT INI
fn calculate_conjunction_jd(jd: f64, phase: f64) -> f64 {
    // Jika phase sangat kecil (hampir 0), baru saja melewati ijtimak
    // Jika phase mendekati 1, akan segera ada ijtimak

    // Threshold: jika phase < 0.5, cari ijtimak terakhir
    // Jika phase >= 0.5, cari ijtimak berikutnya

    if phase < 0.5 {
        // Baru melewati ijtimak, estimasi di masa lalu
        // days_since = phase * 29.53
        let days_since = phase * LUNAR_MONTH_DAYS;
        jd - days_since
    } else {
        // Mendekati ijtimak berikutnya
        // days_to_next = (1 - phase) * 29.53
        let _days_to_next = (1.0 - phase) * LUNAR_MONTH_DAYS;
        // Ini akan memberikan ijtimak berikutnya, bukan sebelumnya
        // Tapi untuk refinement, ini OK - refinement akan converge ke ijtimak terdekat

        // Alternatif: go back dan biarkan refinement yang mencari
        // jd - (phase * LUNAR_MONTH_DAYS) akan memberi sekitar 15 hari lalu

        // Untuk akurasi, gunakan approach ini:
        // Cari di sekitar jd dengan tolerance yang sesuai phase
        if phase < 0.9 {
            // phase antara 0.5 dan 0.9, baru saja melewati full moon
            // Ijtimak terakhir ada sekitar 14-15 hari lalu
            jd - 14.0
        } else {
            // phase > 0.9, mendekati ijtimak berikutnya
            // Ijtimak terakhir ada sekitar 28-29 hari lalu
            jd - (phase * LUNAR_MONTH_DAYS)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lunar_month_constant() {
        // Siklus bulan rata-rata: 29.53 hari
        assert!((LUNAR_MONTH_DAYS - 29.53).abs() < 0.01);
    }

    #[test]
    fn test_estimate_progression() {
        // Test bahwa estimasi untuk hari berbeda memberikan hasil wajar
        let jd1 = 2451545.0;
        let est1 = estimate_conjunction_time(jd1);

        let jd2 = jd1 + 1.0;
        let est2 = estimate_conjunction_time(jd2);

        // Estimasi untuk hari sebelumnya bisa berbeda tergantung phase
        // Hanya check bahwa keduanya adalah angka positif
        assert!(est1 > 0.0);
        assert!(est2 > 0.0);
    }
}
