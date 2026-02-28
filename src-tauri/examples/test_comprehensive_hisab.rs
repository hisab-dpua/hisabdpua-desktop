//! Test Komprehensif Hisab Hilal - 1 Syawal 1447 H
//! Tanggal: 19-20 Maret 2026
//! Data Referensi: ADATA HISAB 1 SYAWAL 1447 H.xlsx
//!
//! Kota-kota yang diuji (berdasarkan data referensi yang tersedia):
//! - ACEH, PADANG, PALEMBANG, SERANG BANTEN, DKI JAKARTA
//! - BANDUNG BUAH BATU, TASIKMALAYA, SEMARANG, SURABAYA
//! - SAMARINDA, PALANGKARAYA, BANJARMASIN
//! - MAKASSAR, KENDARI, AMBON
//!
//! Parameter yang diuji:
//! 1. GHURUB AL-SYAMS (LT) - Sunset waktu lokal
//! 2. GHURUB AL-QOMAR (LT) - Moonset waktu lokal
//! 3. IJTIMA' (LT) - Waktu konjungsi/conjunction waktu lokal
//! 4. IRTIFA'UL HILAL 19 MAR 2026 - Ketinggian hilal pada sunset 19 Maret
//! 5. ELONGASI - Elongasi matahari-bulan
//! 6. IRTIFA'UL HILAL 20 MAR 2026 - Ketinggian hilal pada sunset 20 Maret

use tauri_app_lib::astronomy::astro_provider::EngineType;
use tauri_app_lib::astronomy::calculate_sunset;
use tauri_app_lib::astronomy::conjunction::find_conjunction;
use tauri_app_lib::astronomy::ephemeris_utils::calculate_moonset;
use tauri_app_lib::commands::hilal::calculate_hilal_visibility_command;
use tauri_app_lib::{GeoLocation, GregorianDate};

fn main() {
    println!("╔════════════════════════════════════════════════════════════════════════════════╗");
    println!("║     TEST KOMPREHENSIF HISAB HILAL - 1 SYAWAL 1447 H                           ║");
    println!("║     Tanggal: 19-20 Maret 2026                                                  ║");
    println!("║     Data Referensi: ACCURATE TIMES                                            ║");
    println!(
        "╚════════════════════════════════════════════════════════════════════════════════╝\n"
    );

    // Data referensi dari ADATA HISAB 1 SYAWAL 1447 H.xlsx
    // HANYA menggunakan data yang benar-benar ada di file referensi
    let cities = vec![
        // REG I ACEH
        CityData {
            name: "Aceh".to_string(),
            latitude: 5.55,
            longitude: 95.32,
            elevation: 10.0,
            timezone: 7.0,
            reference: ReferenceData {
                addurul_aniq: MethodData {
                    sunset: time_to_decimal(18, 50, 32),
                    moonset: time_to_decimal(19, 5, 53),
                    ijtima: time_to_decimal(8, 25, 28),
                    altitude_19mar: dms_to_decimal(2, 51, 21),
                    elongation: dms_to_decimal(6, 9, 15),
                    altitude_20mar: dms_to_decimal(15, 0, 36),
                },
                accurate_times: MethodData {
                    sunset: time_to_decimal(18, 50, 0),
                    moonset: time_to_decimal(19, 6, 0),
                    ijtima: time_to_decimal(8, 23, 0),
                    altitude_19mar: dms_to_decimal(2, 47, 28),
                    elongation: dms_to_decimal(6, 6, 38),
                    altitude_20mar: dms_to_decimal(14, 57, 13),
                },
                al_falak_kemenag: MethodData {
                    sunset: time_to_decimal(18, 50, 5),
                    moonset: time_to_decimal(19, 5, 22),
                    ijtima: time_to_decimal(8, 23, 21),
                    altitude_19mar: dms_to_decimal(2, 45, 14),
                    elongation: dms_to_decimal(6, 6, 33),
                    altitude_20mar: dms_to_decimal(15, 44, 23),
                },
            },
        },
        // REG I PADANG
        CityData {
            name: "Padang".to_string(),
            latitude: -0.95,
            longitude: 100.35,
            elevation: 10.0,
            timezone: 7.0,
            reference: ReferenceData {
                addurul_aniq: MethodData {
                    sunset: time_to_decimal(18, 31, 30),
                    moonset: time_to_decimal(18, 42, 39),
                    ijtima: time_to_decimal(8, 25, 28),
                    altitude_19mar: dms_to_decimal(1, 48, 18),
                    elongation: dms_to_decimal(5, 59, 11),
                    altitude_20mar: dms_to_decimal(13, 14, 25),
                },
                accurate_times: MethodData {
                    sunset: time_to_decimal(18, 32, 0),
                    moonset: time_to_decimal(18, 44, 0),
                    ijtima: time_to_decimal(8, 23, 0),
                    altitude_19mar: dms_to_decimal(1, 37, 41),
                    elongation: dms_to_decimal(5, 56, 52),
                    altitude_20mar: dms_to_decimal(13, 7, 1),
                },
                al_falak_kemenag: MethodData {
                    sunset: time_to_decimal(18, 29, 13),
                    moonset: time_to_decimal(18, 41, 48),
                    ijtima: time_to_decimal(8, 23, 21),
                    altitude_19mar: dms_to_decimal(2, 8, 44),
                    elongation: dms_to_decimal(5, 55, 37),
                    altitude_20mar: dms_to_decimal(13, 26, 48),
                },
            },
        },
        // REG I PALEMBANG
        CityData {
            name: "Palembang".to_string(),
            latitude: -2.98,
            longitude: 104.75,
            elevation: 10.0,
            timezone: 7.0,
            reference: ReferenceData {
                addurul_aniq: MethodData {
                    sunset: time_to_decimal(18, 12, 36),
                    moonset: time_to_decimal(18, 24, 35),
                    ijtima: time_to_decimal(8, 25, 28),
                    altitude_19mar: dms_to_decimal(2, 0, 46),
                    elongation: dms_to_decimal(5, 49, 14),
                    altitude_20mar: dms_to_decimal(13, 10, 57),
                },
                accurate_times: MethodData {
                    sunset: time_to_decimal(18, 12, 0),
                    moonset: time_to_decimal(18, 24, 0),
                    ijtima: time_to_decimal(8, 23, 0),
                    altitude_19mar: dms_to_decimal(1, 55, 38),
                    elongation: dms_to_decimal(5, 46, 47),
                    altitude_20mar: dms_to_decimal(13, 9, 45),
                },
                al_falak_kemenag: MethodData {
                    sunset: time_to_decimal(18, 12, 21),
                    moonset: time_to_decimal(18, 23, 45),
                    ijtima: time_to_decimal(8, 23, 21),
                    altitude_19mar: dms_to_decimal(1, 52, 20),
                    elongation: dms_to_decimal(5, 46, 49),
                    altitude_20mar: dms_to_decimal(12, 55, 15),
                },
            },
        },
        // REG II SERANG BANTEN
        CityData {
            name: "Serang Banten".to_string(),
            latitude: -6.12,
            longitude: 106.15,
            elevation: 10.0,
            timezone: 7.0,
            reference: ReferenceData {
                addurul_aniq: MethodData {
                    sunset: time_to_decimal(18, 8, 3),
                    moonset: time_to_decimal(18, 19, 3),
                    ijtima: time_to_decimal(8, 25, 28),
                    altitude_19mar: dms_to_decimal(1, 46, 8),
                    elongation: dms_to_decimal(5, 46, 50),
                    altitude_20mar: dms_to_decimal(12, 30, 58),
                },
                accurate_times: MethodData {
                    sunset: time_to_decimal(18, 8, 0),
                    moonset: time_to_decimal(18, 18, 0),
                    ijtima: time_to_decimal(8, 23, 0),
                    altitude_19mar: dms_to_decimal(1, 40, 42),
                    elongation: dms_to_decimal(5, 44, 24),
                    altitude_20mar: dms_to_decimal(12, 30, 42),
                },
                al_falak_kemenag: MethodData {
                    sunset: time_to_decimal(18, 7, 54),
                    moonset: time_to_decimal(18, 18, 11),
                    ijtima: time_to_decimal(8, 23, 21),
                    altitude_19mar: dms_to_decimal(1, 36, 26),
                    elongation: dms_to_decimal(5, 44, 29),
                    altitude_20mar: dms_to_decimal(12, 14, 43),
                },
            },
        },
        // REG II DKI JAKARTA
        CityData {
            name: "Jakarta".to_string(),
            latitude: -6.17,
            longitude: 106.83,
            elevation: 10.0,
            timezone: 7.0,
            reference: ReferenceData {
                addurul_aniq: MethodData {
                    sunset: time_to_decimal(18, 4, 28),
                    moonset: time_to_decimal(18, 15, 15),
                    ijtima: time_to_decimal(8, 25, 28),
                    altitude_19mar: dms_to_decimal(1, 42, 49),
                    elongation: dms_to_decimal(5, 44, 57),
                    altitude_20mar: dms_to_decimal(12, 26, 42),
                },
                accurate_times: MethodData {
                    sunset: time_to_decimal(18, 4, 0),
                    moonset: time_to_decimal(18, 14, 0),
                    ijtima: time_to_decimal(8, 23, 0),
                    altitude_19mar: dms_to_decimal(1, 37, 14),
                    elongation: dms_to_decimal(5, 42, 32),
                    altitude_20mar: dms_to_decimal(12, 26, 21),
                },
                al_falak_kemenag: MethodData {
                    sunset: time_to_decimal(18, 4, 10),
                    moonset: time_to_decimal(18, 14, 19),
                    ijtima: time_to_decimal(8, 23, 21),
                    altitude_19mar: dms_to_decimal(1, 34, 30),
                    elongation: dms_to_decimal(5, 42, 33),
                    altitude_20mar: dms_to_decimal(12, 12, 3),
                },
            },
        },
        // REG II BANDUNG BUAH BATU
        CityData {
            name: "Bandung".to_string(),
            latitude: -6.91,
            longitude: 107.60,
            elevation: 768.0,
            timezone: 7.0,
            reference: ReferenceData {
                addurul_aniq: MethodData {
                    sunset: time_to_decimal(18, 3, 51),
                    moonset: time_to_decimal(18, 11, 35),
                    ijtima: time_to_decimal(8, 25, 28),
                    altitude_19mar: dms_to_decimal(0, 57, 16),
                    elongation: dms_to_decimal(5, 44, 37),
                    altitude_20mar: dms_to_decimal(11, 35, 23),
                },
                accurate_times: MethodData {
                    sunset: time_to_decimal(18, 4, 0),
                    moonset: time_to_decimal(18, 14, 0),
                    ijtima: time_to_decimal(8, 23, 0),
                    altitude_19mar: dms_to_decimal(0, 42, 49),
                    elongation: dms_to_decimal(5, 42, 32),
                    altitude_20mar: dms_to_decimal(11, 26, 38),
                },
                al_falak_kemenag: MethodData {
                    sunset: time_to_decimal(18, 1, 0),
                    moonset: time_to_decimal(18, 10, 48),
                    ijtima: time_to_decimal(8, 23, 21),
                    altitude_19mar: dms_to_decimal(1, 29, 36),
                    elongation: dms_to_decimal(5, 40, 54),
                    altitude_20mar: dms_to_decimal(12, 0, 37),
                },
            },
        },
        // REG II TASIKMALAYA
        CityData {
            name: "Tasikmalaya".to_string(),
            latitude: -7.33,
            longitude: 108.22,
            elevation: 10.0,
            timezone: 7.0,
            reference: ReferenceData {
                addurul_aniq: MethodData {
                    sunset: time_to_decimal(17, 59, 32),
                    moonset: time_to_decimal(18, 9, 49),
                    ijtima: time_to_decimal(8, 25, 28),
                    altitude_19mar: dms_to_decimal(1, 35, 31),
                    elongation: dms_to_decimal(5, 42, 21),
                    altitude_20mar: dms_to_decimal(12, 6, 2),
                },
                accurate_times: MethodData {
                    sunset: time_to_decimal(17, 59, 0),
                    moonset: time_to_decimal(18, 9, 0),
                    ijtima: time_to_decimal(8, 23, 0),
                    altitude_19mar: dms_to_decimal(1, 30, 8),
                    elongation: dms_to_decimal(5, 39, 57),
                    altitude_20mar: dms_to_decimal(12, 6, 29),
                },
                al_falak_kemenag: MethodData {
                    sunset: time_to_decimal(17, 59, 26),
                    moonset: time_to_decimal(18, 8, 57),
                    ijtima: time_to_decimal(8, 23, 21),
                    altitude_19mar: dms_to_decimal(1, 25, 18),
                    elongation: dms_to_decimal(5, 40, 5),
                    altitude_20mar: dms_to_decimal(11, 49, 33),
                },
            },
        },
        // REG II SEMARANG
        CityData {
            name: "Semarang".to_string(),
            latitude: -6.99,
            longitude: 110.42,
            elevation: 10.0,
            timezone: 7.0,
            reference: ReferenceData {
                addurul_aniq: MethodData {
                    sunset: time_to_decimal(17, 51, 5),
                    moonset: time_to_decimal(18, 0, 28),
                    ijtima: time_to_decimal(8, 25, 28),
                    altitude_19mar: dms_to_decimal(1, 21, 50),
                    elongation: dms_to_decimal(5, 37, 55),
                    altitude_20mar: dms_to_decimal(11, 59, 9),
                },
                accurate_times: MethodData {
                    sunset: time_to_decimal(17, 51, 0),
                    moonset: time_to_decimal(18, 1, 0),
                    ijtima: time_to_decimal(8, 23, 0),
                    altitude_19mar: dms_to_decimal(1, 14, 0),
                    elongation: dms_to_decimal(5, 35, 39),
                    altitude_20mar: dms_to_decimal(11, 56, 52),
                },
                al_falak_kemenag: MethodData {
                    sunset: time_to_decimal(17, 50, 5),
                    moonset: time_to_decimal(17, 59, 32),
                    ijtima: time_to_decimal(8, 23, 21),
                    altitude_19mar: dms_to_decimal(1, 24, 49),
                    elongation: dms_to_decimal(5, 35, 13),
                    altitude_20mar: dms_to_decimal(11, 55, 15),
                },
            },
        },
        // REG II SURABAYA
        CityData {
            name: "Surabaya".to_string(),
            latitude: -7.25,
            longitude: 112.75,
            elevation: 10.0,
            timezone: 7.0,
            reference: ReferenceData {
                addurul_aniq: MethodData {
                    sunset: time_to_decimal(17, 38, 40),
                    moonset: time_to_decimal(17, 48, 27),
                    ijtima: time_to_decimal(8, 25, 28),
                    altitude_19mar: dms_to_decimal(1, 27, 50),
                    elongation: dms_to_decimal(5, 31, 26),
                    altitude_20mar: dms_to_decimal(12, 3, 15),
                },
                accurate_times: MethodData {
                    sunset: time_to_decimal(17, 38, 0),
                    moonset: time_to_decimal(17, 48, 0),
                    ijtima: time_to_decimal(8, 23, 0),
                    altitude_19mar: dms_to_decimal(1, 21, 56),
                    elongation: dms_to_decimal(5, 29, 8),
                    altitude_20mar: dms_to_decimal(12, 2, 57),
                },
                al_falak_kemenag: MethodData {
                    sunset: time_to_decimal(17, 38, 18),
                    moonset: time_to_decimal(17, 47, 19),
                    ijtima: time_to_decimal(8, 23, 21),
                    altitude_19mar: dms_to_decimal(1, 18, 52),
                    elongation: dms_to_decimal(5, 29, 7),
                    altitude_20mar: dms_to_decimal(11, 47, 6),
                },
            },
        },
        // REG III SAMARINDA
        CityData {
            name: "Samarinda".to_string(),
            latitude: -0.50,
            longitude: 117.15,
            elevation: 10.0,
            timezone: 8.0,
            reference: ReferenceData {
                addurul_aniq: MethodData {
                    sunset: time_to_decimal(18, 23, 6),
                    moonset: time_to_decimal(18, 34, 2),
                    ijtima: time_to_decimal(9, 25, 28),
                    altitude_19mar: dms_to_decimal(1, 45, 5),
                    elongation: dms_to_decimal(5, 23, 21),
                    altitude_20mar: dms_to_decimal(13, 13, 58),
                },
                accurate_times: MethodData {
                    sunset: time_to_decimal(18, 23, 0),
                    moonset: time_to_decimal(18, 34, 0),
                    ijtima: time_to_decimal(9, 23, 0),
                    altitude_19mar: dms_to_decimal(1, 39, 49),
                    elongation: dms_to_decimal(5, 21, 6),
                    altitude_20mar: dms_to_decimal(13, 11, 35),
                },
                al_falak_kemenag: MethodData {
                    sunset: time_to_decimal(18, 22, 39),
                    moonset: time_to_decimal(18, 33, 11),
                    ijtima: time_to_decimal(9, 23, 21),
                    altitude_19mar: dms_to_decimal(1, 40, 19),
                    elongation: dms_to_decimal(5, 21, 1),
                    altitude_20mar: dms_to_decimal(13, 0, 6),
                },
            },
        },
        // REG III PALANGKARAYA
        CityData {
            name: "Palangkaraya".to_string(),
            latitude: -2.21,
            longitude: 113.91,
            elevation: 10.0,
            timezone: 7.0,
            reference: ReferenceData {
                addurul_aniq: MethodData {
                    sunset: time_to_decimal(17, 36, 5),
                    moonset: time_to_decimal(17, 47, 2),
                    ijtima: time_to_decimal(8, 25, 28),
                    altitude_19mar: dms_to_decimal(1, 45, 31),
                    elongation: dms_to_decimal(5, 30, 7),
                    altitude_20mar: dms_to_decimal(13, 1, 23),
                },
                accurate_times: MethodData {
                    sunset: time_to_decimal(17, 36, 0),
                    moonset: time_to_decimal(17, 46, 0),
                    ijtima: time_to_decimal(8, 23, 0),
                    altitude_19mar: dms_to_decimal(1, 40, 19),
                    elongation: dms_to_decimal(5, 27, 49),
                    altitude_20mar: dms_to_decimal(12, 59, 47),
                },
                al_falak_kemenag: MethodData {
                    sunset: time_to_decimal(17, 35, 45),
                    moonset: time_to_decimal(17, 46, 11),
                    ijtima: time_to_decimal(8, 23, 21),
                    altitude_19mar: dms_to_decimal(1, 39, 9),
                    elongation: dms_to_decimal(5, 27, 47),
                    altitude_20mar: dms_to_decimal(12, 46, 42),
                },
            },
        },
        // REG III BANJARMASIN
        CityData {
            name: "Banjarmasin".to_string(),
            latitude: -3.32,
            longitude: 114.59,
            elevation: 10.0,
            timezone: 8.0,
            reference: ReferenceData {
                addurul_aniq: MethodData {
                    sunset: time_to_decimal(18, 33, 6),
                    moonset: time_to_decimal(18, 43, 44),
                    ijtima: time_to_decimal(9, 25, 28),
                    altitude_19mar: dms_to_decimal(1, 40, 49),
                    elongation: dms_to_decimal(5, 28, 33),
                    altitude_20mar: dms_to_decimal(12, 47, 57),
                },
                accurate_times: MethodData {
                    sunset: time_to_decimal(18, 33, 0),
                    moonset: time_to_decimal(18, 43, 0),
                    ijtima: time_to_decimal(9, 23, 0),
                    altitude_19mar: dms_to_decimal(1, 35, 37),
                    elongation: dms_to_decimal(5, 26, 15),
                    altitude_20mar: dms_to_decimal(12, 46, 49),
                },
                al_falak_kemenag: MethodData {
                    sunset: time_to_decimal(18, 32, 50),
                    moonset: time_to_decimal(18, 42, 51),
                    ijtima: time_to_decimal(9, 23, 21),
                    altitude_19mar: dms_to_decimal(1, 33, 12),
                    elongation: dms_to_decimal(5, 26, 17),
                    altitude_20mar: dms_to_decimal(12, 32, 19),
                },
            },
        },
        // REG IV MAKASSAR
        CityData {
            name: "Makassar".to_string(),
            latitude: -5.15,
            longitude: 119.42,
            elevation: 10.0,
            timezone: 8.0,
            reference: ReferenceData {
                addurul_aniq: MethodData {
                    sunset: time_to_decimal(18, 13, 58),
                    moonset: time_to_decimal(18, 23, 39),
                    ijtima: time_to_decimal(9, 25, 28),
                    altitude_19mar: dms_to_decimal(1, 26, 22),
                    elongation: dms_to_decimal(5, 18, 35),
                    altitude_20mar: dms_to_decimal(12, 18, 41),
                },
                accurate_times: MethodData {
                    sunset: time_to_decimal(18, 14, 0),
                    moonset: time_to_decimal(18, 23, 0),
                    ijtima: time_to_decimal(9, 23, 0),
                    altitude_19mar: dms_to_decimal(1, 21, 3),
                    elongation: dms_to_decimal(5, 16, 22),
                    altitude_20mar: dms_to_decimal(12, 18, 9),
                },
                al_falak_kemenag: MethodData {
                    sunset: time_to_decimal(18, 13, 51),
                    moonset: time_to_decimal(18, 22, 43),
                    ijtima: time_to_decimal(9, 23, 21),
                    altitude_19mar: dms_to_decimal(1, 17, 20),
                    elongation: dms_to_decimal(5, 16, 28),
                    altitude_20mar: dms_to_decimal(12, 1, 45),
                },
            },
        },
        // REG IV KENDARI
        CityData {
            name: "Kendari".to_string(),
            latitude: -3.99,
            longitude: 122.52,
            elevation: 10.0,
            timezone: 8.0,
            reference: ReferenceData {
                addurul_aniq: MethodData {
                    sunset: time_to_decimal(18, 1, 45),
                    moonset: time_to_decimal(18, 10, 48),
                    ijtima: time_to_decimal(9, 25, 28),
                    altitude_19mar: dms_to_decimal(1, 17, 7),
                    elongation: dms_to_decimal(5, 12, 14),
                    altitude_20mar: dms_to_decimal(12, 19, 26),
                },
                accurate_times: MethodData {
                    sunset: time_to_decimal(18, 2, 0),
                    moonset: time_to_decimal(18, 11, 0),
                    ijtima: time_to_decimal(9, 23, 0),
                    altitude_19mar: dms_to_decimal(1, 10, 31),
                    elongation: dms_to_decimal(5, 10, 7),
                    altitude_20mar: dms_to_decimal(12, 17, 8),
                },
                al_falak_kemenag: MethodData {
                    sunset: time_to_decimal(18, 1, 18),
                    moonset: time_to_decimal(18, 10, 8),
                    ijtima: time_to_decimal(9, 23, 21),
                    altitude_19mar: dms_to_decimal(1, 16, 53),
                    elongation: dms_to_decimal(5, 10, 1),
                    altitude_20mar: dms_to_decimal(12, 10, 27),
                },
            },
        },
        // REG IV AMBON
        CityData {
            name: "Ambon".to_string(),
            latitude: -3.70,
            longitude: 128.18,
            elevation: 10.0,
            timezone: 9.0,
            reference: ReferenceData {
                addurul_aniq: MethodData {
                    sunset: time_to_decimal(18, 39, 1),
                    moonset: time_to_decimal(18, 47, 56),
                    ijtima: time_to_decimal(10, 25, 28),
                    altitude_19mar: dms_to_decimal(1, 14, 50),
                    elongation: dms_to_decimal(5, 0, 29),
                    altitude_20mar: dms_to_decimal(12, 18, 45),
                },
                accurate_times: MethodData {
                    sunset: time_to_decimal(18, 39, 0),
                    moonset: time_to_decimal(18, 47, 0),
                    ijtima: time_to_decimal(10, 23, 0),
                    altitude_19mar: dms_to_decimal(1, 9, 24),
                    elongation: dms_to_decimal(4, 58, 25),
                    altitude_20mar: dms_to_decimal(12, 17, 31),
                },
                al_falak_kemenag: MethodData {
                    sunset: time_to_decimal(18, 38, 47),
                    moonset: time_to_decimal(18, 46, 58),
                    ijtima: time_to_decimal(10, 23, 21),
                    altitude_19mar: dms_to_decimal(1, 8, 4),
                    elongation: dms_to_decimal(4, 58, 28),
                    altitude_20mar: dms_to_decimal(12, 2, 54),
                },
            },
        },
    ];

    // Run tests untuk 19 Maret 2026
    println!(
        "\n══════════════════════════════════════════════════════════════════════════════════"
    );
    println!("                      HASIL PERHITUNGAN 19 MARET 2026                            ");
    println!(
        "══════════════════════════════════════════════════════════════════════════════════\n"
    );

    let mut total_tests = 0;
    let mut passed_tests = 0;

    for city in &cities {
        println!(
            "\n┌────────────────────────────────────────────────────────────────────────────────┐"
        );
        println!("│ {:^78} │", city.name.to_uppercase());
        println!(
            "├────────────────────────────────────────────────────────────────────────────────┤"
        );
        println!(
            "│ Koordinat: {:.4}° {:.4}° | Elev: {:.0}m | TZ: UTC{:+.0}                         │",
            city.latitude, city.longitude, city.elevation, city.timezone
        );
        println!(
            "└────────────────────────────────────────────────────────────────────────────────┘"
        );

        let location = GeoLocation {
            name: Some(city.name.clone()),
            latitude: city.latitude,
            longitude: city.longitude,
            elevation: city.elevation,
            timezone: city.timezone,
        };

        let date_19 = GregorianDate {
            year: 2026,
            month: 3,
            day: 19.0,
        };

        // Calculate sunset for 19 Maret
        let sunset_19 = calculate_sunset(&location, &date_19);

        // Calculate moonset untuk 19 Maret
        let moonset_19 = calculate_moonset(&location, &date_19);

        // Calculate conjunction
        let conjunction = find_conjunction(&date_19);

        // Calculate hilal visibility untuk 19 Maret (untuk altitude dan elongation)
        match calculate_hilal_visibility_command(location.clone(), 2026, 3, 19, EngineType::Meeus) {
            Ok(result_19) => {
                // Calculate untuk 20 Maret juga (untuk altitude 20 Maret)
                match calculate_hilal_visibility_command(
                    location.clone(),
                    2026,
                    3,
                    20,
                    EngineType::Meeus,
                ) {
                    Ok(result_20) => {
                        // Ambil altitude dari hasil perhitungan (gunakan topocentric)
                        let calc_altitude_19 = result_19.ephemeris.center_altitude_topo;
                        let calc_altitude_20 = result_20.ephemeris.center_altitude_topo;
                        // FIX: Gunakan elongation_geo karena referensi ADATA HISAB menggunakan geocentric
                        let calc_elongation = result_19.ephemeris.elongation_geo;

                        // Convert conjunction ke LT (simplified)
                        let jd_day = (conjunction.jd_utc - 0.5).floor() + 0.5;
                        let conjunction_ut_hours = (conjunction.jd_utc - jd_day) * 24.0;
                        let conjunction_lt_hours = conjunction_ut_hours + city.timezone;
                        let calc_ijtima = if conjunction_lt_hours < 0.0 {
                            conjunction_lt_hours + 24.0
                        } else if conjunction_lt_hours >= 24.0 {
                            conjunction_lt_hours - 24.0
                        } else {
                            conjunction_lt_hours
                        };

                        // Print hasil perbandingan untuk setiap metode
                        println!("\n  ┌─────────────────────────────────────────────────────────────────────────────┐");
                        println!("  │ {:^73} │", "PERBANDINGAN DENGAN ACCURATE TIMES");
                        println!("  ├──────────────┬──────────────────┬──────────────────┬────────────────────────┤");
                        println!("  │ Parameter    │ Referensi        │ Rust Calc        │ Selisih                │");
                        println!("  ├──────────────┼──────────────────┼──────────────────┼────────────────────────┤");

                        // Sunset
                        let ref_sunset = city.reference.accurate_times.sunset;
                        let diff_sunset = (sunset_19 - ref_sunset).abs();
                        let (pass_sunset, _) = check_time_tolerance(diff_sunset, 2.0);
                        total_tests += 1;
                        passed_tests += if pass_sunset { 1 } else { 0 };
                        print_comparison_row(
                            "Gh. Syams",
                            ref_sunset,
                            sunset_19,
                            diff_sunset,
                            "menit",
                        );

                        // Moonset
                        let ref_moonset = city.reference.accurate_times.moonset;
                        let diff_moonset = (moonset_19 - ref_moonset).abs();
                        let (pass_moonset, _) = check_time_tolerance(diff_moonset, 3.0);
                        total_tests += 1;
                        passed_tests += if pass_moonset { 1 } else { 0 };
                        print_comparison_row(
                            "Gh. Qomar",
                            ref_moonset,
                            moonset_19,
                            diff_moonset,
                            "menit",
                        );

                        // Ijtima (Conjunction)
                        let ref_ijtima = city.reference.accurate_times.ijtima;
                        let diff_ijtima = (calc_ijtima - ref_ijtima).abs();
                        let (pass_ijtima, _) = check_time_tolerance(diff_ijtima, 5.0);
                        total_tests += 1;
                        passed_tests += if pass_ijtima { 1 } else { 0 };
                        print_comparison_row(
                            "Ijtima'",
                            ref_ijtima,
                            calc_ijtima,
                            diff_ijtima,
                            "menit",
                        );

                        // Altitude 19 Mar
                        let ref_alt_19 = city.reference.accurate_times.altitude_19mar;
                        let diff_alt_19 = (calc_altitude_19 - ref_alt_19).abs();
                        let (pass_alt_19, _) = check_angle_tolerance(diff_alt_19, 0.5);
                        total_tests += 1;
                        passed_tests += if pass_alt_19 { 1 } else { 0 };
                        print_comparison_row(
                            "Irtifa' 19",
                            ref_alt_19,
                            calc_altitude_19,
                            diff_alt_19,
                            "°",
                        );

                        // Elongation
                        let ref_elong = city.reference.accurate_times.elongation;
                        let diff_elong = (calc_elongation - ref_elong).abs();
                        let (pass_elong, _) = check_angle_tolerance(diff_elong, 0.5);
                        total_tests += 1;
                        passed_tests += if pass_elong { 1 } else { 0 };
                        print_comparison_row(
                            "Elongasi",
                            ref_elong,
                            calc_elongation,
                            diff_elong,
                            "°",
                        );

                        // Altitude 20 Mar
                        let ref_alt_20 = city.reference.accurate_times.altitude_20mar;
                        let diff_alt_20 = (calc_altitude_20 - ref_alt_20).abs();
                        let (pass_alt_20, _) = check_angle_tolerance(diff_alt_20, 0.5);
                        total_tests += 1;
                        passed_tests += if pass_alt_20 { 1 } else { 0 };
                        print_comparison_row(
                            "Irtifa' 20",
                            ref_alt_20,
                            calc_altitude_20,
                            diff_alt_20,
                            "°",
                        );

                        println!("  └──────────────┴──────────────────┴──────────────────┴────────────────────────┘");
                    }
                    Err(e) => {
                        println!("  ❌ ERROR calculating 20 March: {}", e);
                    }
                }
            }
            Err(e) => {
                println!("  ❌ ERROR calculating 19 March: {}", e);
            }
        }
    }

    // Print summary
    println!(
        "\n\n╔════════════════════════════════════════════════════════════════════════════════╗"
    );
    println!("║                              RINGKASAN HASIL TEST                             ║");
    println!("╠════════════════════════════════════════════════════════════════════════════════╣");
    println!("║                                                                                ║");
    println!(
        "║  Total Parameter Diuji:     {:>3}                                               ║",
        total_tests
    );
    println!(
        "║  Passed (dalam toleransi):  {:>3}  ({:>5.1}%)                                 ║",
        passed_tests,
        (passed_tests as f64 / total_tests.max(1) as f64) * 100.0
    );
    println!(
        "║  Failed (di luar toleransi): {:>3}  ({:>5.1}%)                                 ║",
        total_tests - passed_tests,
        ((total_tests - passed_tests) as f64 / total_tests.max(1) as f64) * 100.0
    );
    println!("║                                                                                ║");
    println!("╠════════════════════════════════════════════════════════════════════════════════╣");
    println!("║  Toleransi yang digunakan:                                                     ║");
    println!("║  - Waktu (Gh. Syams/Qomar, Ijtima'): ±2-5 menit                               ║");
    println!("║  - Sudut (Irtifa', Elongasi): ±0.5° (30 arcmin)                               ║");
    println!("║                                                                                ║");
    println!("╠════════════════════════════════════════════════════════════════════════════════╣");
    println!("║  CATATAN:                                                                      ║");
    println!("║  Kota-kota berikut TIDAK tersedia di file referensi:                          ║");
    println!("║  - Medan, Yogyakarta, Denpasar, Mataram, Kupang, Pontianak, Manado, Jayapura  ║");
    println!("║                                                                                ║");
    println!("╚════════════════════════════════════════════════════════════════════════════════╝");
}

// Helper struct untuk data kota
struct CityData {
    name: String,
    latitude: f64,
    longitude: f64,
    elevation: f64,
    timezone: f64,
    reference: ReferenceData,
}

// Helper struct untuk data referensi
struct ReferenceData {
    addurul_aniq: MethodData,
    accurate_times: MethodData,
    al_falak_kemenag: MethodData,
}

// Helper struct untuk data per metode
struct MethodData {
    sunset: f64,         // GHURUB AL-SYAMS (LT)
    moonset: f64,        // GHURUB AL-QOMAR (LT)
    ijtima: f64,         // IJTIMA' (LT)
    altitude_19mar: f64, // IRTIFA'UL HILAL 19 MAR 2026
    elongation: f64,     // ELONGASI
    altitude_20mar: f64, // IRTIFA'UL HILAL 20 MAR 2026
}

// Helper function untuk konversi time (HH.MM.SS) ke decimal hours
fn time_to_decimal(h: i32, m: i32, s: i32) -> f64 {
    h as f64 + (m as f64 / 60.0) + (s as f64 / 3600.0)
}

// Helper function untuk konversi DMS (deg, min, sec) ke decimal degrees
fn dms_to_decimal(d: i32, m: i32, s: i32) -> f64 {
    let sign = if d < 0 { -1.0 } else { 1.0 };
    sign * (d.abs() as f64 + (m as f64 / 60.0) + (s as f64 / 3600.0))
}

// Helper function untuk format time
fn format_time(decimal_hours: f64) -> String {
    let hours = decimal_hours.floor() as i32;
    let minutes_frac = (decimal_hours - hours as f64) * 60.0;
    let minutes = minutes_frac.floor() as i32;
    let seconds = ((minutes_frac - minutes as f64) * 60.0).round() as i32;
    format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
}

// Helper function untuk format DMS
fn format_dms(decimal_deg: f64) -> String {
    let sign = if decimal_deg < 0.0 { "-" } else { "" };
    let abs_deg = decimal_deg.abs();
    let deg = abs_deg.floor() as i32;
    let minutes_frac = (abs_deg - deg as f64) * 60.0;
    let minutes = minutes_frac.floor() as i32;
    let seconds = ((minutes_frac - minutes as f64) * 60.0).round() as i32;
    format!("{}{}° {:02}' {:02}\"", sign, deg, minutes, seconds)
}

// Check tolerance untuk waktu (dalam menit)
fn check_time_tolerance(diff_hours: f64, tolerance_minutes: f64) -> (bool, f64) {
    let diff_minutes = diff_hours * 60.0;
    (diff_minutes <= tolerance_minutes, diff_minutes)
}

// Check tolerance untuk sudut (dalam derajat)
fn check_angle_tolerance(diff_deg: f64, tolerance_deg: f64) -> (bool, f64) {
    (diff_deg <= tolerance_deg, diff_deg)
}

// Print comparison row
fn print_comparison_row(param: &str, reference: f64, calculated: f64, diff: f64, unit: &str) {
    let status = if unit == "menit" {
        let diff_min = diff * 60.0;
        if diff_min <= 5.0 {
            "✓"
        } else {
            "✗"
        }
    } else {
        if diff <= 0.5 {
            "✓"
        } else {
            "✗"
        }
    };

    let ref_str = if unit == "menit" {
        format_time(reference)
    } else {
        format_dms(reference)
    };

    let calc_str = if unit == "menit" {
        format_time(calculated)
    } else {
        format_dms(calculated)
    };

    let diff_str = if unit == "menit" {
        format!("{:.1} menit", diff * 60.0)
    } else {
        format!("{:.2}°", diff)
    };

    println!(
        "  │ {} {:<8} │ {:<16} │ {:<16} │ {:<22} │",
        status, param, ref_str, calc_str, diff_str
    );
}
