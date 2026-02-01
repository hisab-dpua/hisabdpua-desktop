//! Tipe-tipe data untuk perhitungan konjungsi

use crate::GregorianDate;

/// Informasi konjungsi (new moon/ijtimak)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Conjunction {
    pub jd_utc: f64,     // Julian Day dalam UTC
    pub year: i32,       // Tahun
    pub month: u8,       // Bulan (1-12)
    pub day: f64,        // Hari (decimal)
    pub elongation: f64, // Elongasi pada konjungsi (derajat)
}

/// Informasi lengkap konjungsi dengan data Geocentric dan Topocentric
/// Sesuai dengan format VB6 Al Falak
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ConjunctionInfo {
    // Geocentric Conjunction (Ijtima' Geosentrik)
    pub geocentric: Conjunction,
    // Topocentric Conjunction (Ijtima' Toposentrik)
    pub topocentric: Conjunction,
    // Selisih waktu antara keduanya
    pub time_difference_hours: f64,
}

impl ConjunctionInfo {
    /// Buat ConjunctionInfo dari kedua jenis konjungsi
    pub fn new(geocentric: Conjunction, topocentric: Conjunction) -> Self {
        let time_difference_hours = (topocentric.jd_utc - geocentric.jd_utc) * 24.0;
        Self {
            geocentric,
            topocentric,
            time_difference_hours,
        }
    }
}

impl Conjunction {
    /// Konversi Conjunction ke GregorianDate
    pub fn to_gregorian_date(&self) -> GregorianDate {
        GregorianDate {
            year: self.year,
            month: self.month,
            day: self.day,
        }
    }

    /// Buat Conjunction dari Julian Day
    pub fn from_jd(jd: f64) -> Self {
        let gregorian = crate::calendar::jd_to_gregorian(jd);
        Self {
            jd_utc: jd,
            year: gregorian.year,
            month: gregorian.month,
            day: gregorian.day,
            elongation: 0.0, // Akan dihitung oleh caller
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_conjunction_conversion() {
        let conj = Conjunction {
            jd_utc: 2451545.0,
            year: 2000,
            month: 1,
            day: 1.5,
            elongation: 0.1,
        };

        let date = conj.to_gregorian_date();
        assert_eq!(date.year, 2000);
        assert_eq!(date.month, 1);
    }
}
