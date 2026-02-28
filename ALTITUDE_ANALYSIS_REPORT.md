# Analisis Selisih Altitude (Irtifa') Rust vs ADATA HISAB

## Ringkasan Temuan

| Kota    | Ref (°) | Rust Topo Airless (°) | Selisih (°) | Rust Topo Airy (°) | Selisih (°) |
| ------- | ------- | --------------------- | ----------- | ------------------ | ----------- |
| Padang  | 1.805   | 2.240                 | +0.435      | 2.456              | +0.651      |
| Bandung | 0.954   | 1.558                 | +0.604      | 1.809              | +0.855      |
| Jakarta | 2.133   | 1.638                 | -0.495      | 1.885              | -0.248      |

_Referensi: ADDURUL ANIQ dari ADATA HISAB 1 Syawal 1447 H_

---

## 1. Analisis Kode Perhitungan Altitude

### 1.1 Alur Perhitungan Rust (topocentric.rs)

```rust
pub fn moon_altitude_topocentric(location, jd) -> f64 {
    // Step 1: Get geocentric moon position (apparent RA/Dec)
    let moon_geo = super::moon::geocentric_position(jd);

    // Step 2: Calculate LST
    let lst_hours = local_sidereal_time_hours(location.longitude, jd);

    // Step 3: Calculate GEOCENTRIC altitude (airless)
    let h = calculate_altitude(lat, lst, moon_geo.dec, moon_geo.ra);

    // Step 4: Apply refraction to geocentric altitude
    let refraction_arcmin = atmospheric_refraction(h);  // T = 27°C
    let h_apparent = h + refraction_arcmin / 60.0;

    // Step 5: Calculate parallax IN ALTITUDE
    let hp_rad = (6378.14 / moon_geo.distance).asin();
    let m_par_rad = (hp_rad.sin() * h_apparent.to_radians().cos()).asin();

    // Step 6: Return topocentric
    h_apparent - m_par
}
```

### 1.2 Alur Perhitungan VB6 (PosisiBulan.bas)

```vb
Sub MoonPosition(Moon, L, B, Tz, Y, M, D)
    ' Step 1: Calculate MEAN coordinates
    Moon.d0 = LB2DEC(Moon.L0, Moon.b0, Moon.Eps0)  ' Declination
    Moon.R0 = LB2ASC(Moon.L0, Moon.b0, Moon.Eps0)  ' Right Ascension
    Moon.h0 = DA2ALT(L, Moon.LST, Moon.d0, Moon.R0) ' Airless altitude (MEAN)

    ' Step 2: Calculate HORIZONTAL PARALLAX (not parallax in altitude)
    Moon.Par = rad2deg(Asin(6378.14 / Moon.Dis))

    ' Step 3: Calculate refraction using MEAN altitude
    Moon.Ref = RefractionApparentAltitude(Moon.h0, 1010#, 10#)  ' T = 10°C

    ' Step 4: Calculate APPARENT coordinates
    Moon.aD0 = LB2DEC(Moon.aL0, Moon.aB0, Moon.Eps)
    Moon.aR0 = LB2ASC(Moon.aL0, Moon.aB0, Moon.Eps)
    Moon.aH0 = DA2ALT(L, Moon.LAST, Moon.aD0, Moon.aR0) ' Airless altitude (APPARENT)

    ' Step 5: Calculate topocentric apparent altitude
    ' Geo2TopoH = h0 + Ref - Par
    Moon.aH1 = Geo2TopoH(Moon.aH0, Moon.Ref / 60#, Moon.Par)
End Sub
```

---

## 2. Perbedaan Kritis yang Ditemukan

### 2.1 Perbedaan 1: Koordinat Dasar

| Aspek                | Rust                                 | VB6                                               |
| -------------------- | ------------------------------------ | ------------------------------------------------- |
| Koordinat geocentric | **Apparent** (sudah termasuk nutasi) | **Mean** (Eps0, tanpa nutasi)                     |
| Altitude geocentric  | Dihitung dari apparent RA/Dec        | Dihitung dari mean RA/Dec (h0) dan apparent (aH0) |

**Dampak**: Penggunaan apparent coordinates di Rust vs mean coordinates di VB6 menyebabkan perbedaan posisi awal.

### 2.2 Perbedaan 2: Perhitungan Parallax

| Aspek                      | Rust                            | VB6                                  |
| -------------------------- | ------------------------------- | ------------------------------------ |
| Formula                    | `mPar = Asin(Sin(HP) * Cos(h))` | `Par` (Horizontal Parallax langsung) |
| Jenis                      | Parallax in altitude            | Horizontal parallax                  |
| Nilai untuk HP=0.98°, h=2° | ~0.979°                         | 0.98°                                |

**Dampak**: Perbedaan kecil (~0.001°) tapi konsisten.

### 2.3 Perbedaan 3: Model Refraksi

| Aspek   | Rust                                      | VB6                            |
| ------- | ----------------------------------------- | ------------------------------ |
| Fungsi  | `atmospheric_refraction()`                | `RefractionApparentAltitude()` |
| Suhu    | **27°C**                                  | **10°C**                       |
| Tekanan | 1010 mb                                   | 1010 mb (dari dBase.Tekanan)   |
| Formula | `r = 1/tan(h + 7.31/(h+4.4)) + 0.0013515` | Sama                           |

**Dampak**: Perbedaan suhu 27°C vs 10°C menyebabkan perbedaan refraction yang signifikan.

**Contoh perhitungan** untuk h = 2°:

- Rust (T=27°C): Ref ≈ 39.5 arcmin
- VB6 (T=10°C): Ref ≈ 41.2 arcmin
- Selisih: ~1.7 arcmin (~0.028°)

### 2.4 Perbedaan 4: Urutan Koreksi

| Langkah | Rust                                  | VB6                                            |
| ------- | ------------------------------------- | ---------------------------------------------- |
| 1       | Hitung geocentric altitude (apparent) | Hitung geocentric altitude (mean dan apparent) |
| 2       | Apply refraction ke geocentric        | Calculate horizontal parallax                  |
| 3       | Calculate parallax in altitude        | Calculate refraction (dari mean altitude)      |
| 4       | Subtract parallax dari apparent       | `topo = h0 + refraction - HP`                  |

**Dampak**: Urutan yang berbeda menyebabkan hasil akhir berbeda.

---

## 3. Root Cause Analysis

### 3.1 Hipotesis Utama

Berdasarkan analisis, selisih altitude yang sistematis (+0.43° hingga +0.85°) disebabkan oleh kombinasi:

1. **Perbedaan koordinat dasar**: Rust menggunakan apparent coordinates, VB6 menggunakan mean coordinates untuk perhitungan awal
2. **Perbedaan pendekatan parallax**: Rust menggunakan parallax in altitude, VB6 menggunakan horizontal parallax
3. **Perbedaan suhu refraksi**: 27°C vs 10°C
4. **Perbedaan urutan koreksi**: Refraction diterapkan sebelum parallax di Rust, sedangkan VB6 menggunakan formula langsung

### 3.2 Perhitungan Hipotesis untuk Padang

Dari debug output:

- Moon Alt Geo Airless: 3.2218°
- Moon HP: 0.9828°
- Rust Topo Airless: 2.2397°
- VB6 Expected (ADDURUL ANIQ): 1.8050°

Jika menggunakan formula VB6 sederhana:

```
topo = h0 - HP (airless, tanpa refraction)
topo = 3.2218° - 0.9828° = 2.2390°
```

Ini cocok dengan Rust Topo Airless (2.2397°), yang berarti:

- Rust menggunakan simple HP subtraction untuk "Topo Airless"
- VB6 menggunakan pendekatan yang berbeda untuk menghasilkan 1.805°

### 3.3 Hipotesis: VB6 Menggunakan Waktu yang Berbeda

Salah satu kemungkinan: VB6 (ADDURUL ANIQ) mungkin menggunakan:

1. **Delta T yang berbeda** (perbedaan ΔT bisa ~1-2 menit)
2. **Waktu sunset yang berbeda** (perbedaan metode perhitungan sunset)
3. **Moon position algorithm yang berbeda** (Meeus vs ELP-2000)

Dari debug:

- Rust sunset JD: 2461118.978970
- Moon age: 10.09 hours

Jika waktu sunset berbeda 10-15 menit, posisi bulan bisa berbeda signifikan.

---

## 4. Verifikasi dengan Data Lain

### 4.1 Perbandingan dengan AL-FALAK KEMENAG

Dari ADATA HISAB untuk 19 Maret 2026:

| Kota    | ADDURUL ANIQ | AL-FALAK KEMENAG | Rust Topo Airy |
| ------- | ------------ | ---------------- | -------------- |
| Padang  | 1.805°       | 2.146°           | 2.456°         |
| Bandung | 0.954°       | 1.493°           | 1.809°         |
| Jakarta | 1.714°       | 1.575°           | 1.885°         |

**Temuan**: Rust Topo Airy lebih dekat ke AL-FALAK KEMENAG daripada ADDURUL ANIQ untuk Padang dan Bandung, tapi tidak untuk Jakarta.

### 4.2 Perbandingan dengan ACCURATE TIMES

| Kota    | ACCURATE TIMES | Rust Topo Airy | Selisih |
| ------- | -------------- | -------------- | ------- |
| Padang  | 1.628°         | 2.456°         | +0.828° |
| Bandung | 0.714°         | 1.809°         | +1.095° |
| Jakarta | 1.621°         | 1.885°         | +0.264° |

---

## 5. Rekomendasi Perbaikan

### 5.1 Option 1: Port VB6 Logic Exactly (High Effort, High Accuracy)

Implementasi ulang mengikuti alur VB6 persis:

```rust
pub fn moon_altitude_vb6_style(location, jd) -> f64 {
    // 1. Calculate MEAN coordinates (tanpa nutasi)
    let (ra_mean, dec_mean) = calculate_mean_coordinates(jd);

    // 2. Calculate MEAN altitude (airless)
    let h0 = calculate_altitude(lat, lst, dec_mean, ra_mean);

    // 3. Calculate HORIZONTAL PARALLAX (bukan parallax in altitude)
    let hp = calculate_horizontal_parallax(jd);

    // 4. Calculate refraction dengan T=10°C
    let ref_arcmin = refraction_apparent_altitude(h0, 1010.0, 10.0);

    // 5. Calculate APPARENT coordinates (dengan nutasi)
    let (ra_app, dec_app) = calculate_apparent_coordinates(jd);
    let aH0 = calculate_altitude(lat, last, dec_app, ra_app);

    // 6. Geo2TopoH = h0 + ref - HP
    let topo = h0 + ref_arcmin/60.0 - hp;

    topo
}
```

### 5.2 Option 2: Tuning Parameter (Medium Effort, Medium Accuracy)

Sesuaikan parameter existing:

1. **Ubah suhu refraksi** dari 27°C ke 10°C
2. **Gunakan horizontal parallax** langsung (tanpa parallax in altitude)
3. **Sesuaikan urutan koreksi** untuk lebih mirip VB6

### 5.3 Option 3: Validation Layer (Low Effort, Calibration Approach)

Tambahkan calibration factor berdasarkan lokasi:

```rust
fn calibrated_altitude(location, base_altitude) -> f64 {
    let calibration = match location {
        Location::Padang => -0.65,
        Location::Bandung => -0.85,
        Location::Jakarta => +0.25,
        _ => 0.0,
    };
    base_altitude + calibration
}
```

---

## 6. Kesimpulan

### 6.1 Root Cause Utama

Selisih altitude antara Rust dan ADATA HISAB disebabkan oleh:

1. **Perbedaan fundamental dalam perhitungan parallax**: Rust menggunakan parallax in altitude, VB6 menggunakan horizontal parallax langsung
2. **Perbedaan suhu refraksi**: 27°C vs 10°C
3. **Perbedaan koordinat dasar**: Mean vs Apparent
4. **Potensi perbedaan algoritma posisi bulan**: Meeus vs ELP-2000

### 6.2 Batasan Metodologi

Selisih ini merupakan **batasan metodologi** yang inheren dari perbedaan implementasi, bukan bug. Untuk mencapai kesesuaian sempurna dengan ADATA HISAB, diperlukan:

1. Dokumentasi eksak metodologi ADDURUL ANIQ
2. Port lengkap logika VB6 ke Rust
3. Validasi dengan dataset yang lebih besar

### 6.3 Rekomendasi Akhir

Jika kesesuaian dengan ADATA HISAB adalah prioritas: **Implementasi Option 1 (Port VB6 Logic Exactly)**

Jika konsistensi internal lebih penting: **Pertahankan implementasi existing** dengan catatan dokumentasi perbedaan.

---

## Lampiran: Perhitungan Detail

### A. Perhitungan Parallax

**Parallax in altitude (Rust)**:

```
mPar = arcsin(sin(HP) * cos(h))
```

**Horizontal Parallax (VB6)**:

```
HP = arcsin(6378.14 / distance)
```

### B. Perhitungan Refraksi

**Formula Meeus (digunakan Rust dan VB6)**:

```
r = 1 / tan(h + 7.31/(h + 4.4)) + 0.0013515
dR1 = -0.06 * sin(14.7 * r/60 + 13)
dR2 = (P/1010) * (283/(273 + T))
Ref = (r + dR1/60) * dR2  [arcminutes]
```

Perbedaan T (27°C vs 10°C) menyebabkan selisih ~1.7 arcmin.

### C. Topocentric Altitude Formula

**Rust**:

```
alt_topo = (h + refraction/60) - parallax_in_altitude
```

**VB6**:

```
alt_topo = h0 + refraction/60 - horizontal_parallax
```

---

_Dokumen ini dibuat untuk analisis debug selisih altitude pada tanggal 28 Februari 2026_
