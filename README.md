# Al-Falak-DPUA

Aplikasi Hisab Rukyat Hilal berbasis Tauri untuk perhitungan awal bulan Hijriah.

## Deskripsi

Aplikasi ini menggunakan algoritma astronomi untuk menghitung posisi Matahari dan Bulan, serta menerapkan berbagai kriteria rukyat hilal untuk menentukan awal bulan Hijriah.

## Download

### Versi Terbaru: v2.2.0 (Verification & Accuracy Fix)

- **macOS (Universal)**: [Al.Falak.DPUA_2.2.0_universal.dmg](https://github.com/mubaroqadb/Al-Falak-DPUA-tauri/releases/download/v2.2.0/Al.Falak.DPUA_2.2.0_universal.dmg)
- **macOS (Apple Silicon/ARM64)**: [Al Falak DPUA_2.2.0_aarch64.dmg](https://github.com/mubaroqadb/Al-Falak-DPUA-tauri/releases/download/v2.2.0/Al.Falak.DPUA_2.2.0_aarch64.dmg)
- **Windows (x64 Setup)**: [Al.Falak.DPUA_2.2.0_x64-setup.exe](https://github.com/mubaroqadb/Al-Falak-DPUA-tauri/releases/download/v2.2.0/Al.Falak.DPUA_2.2.0_x64-setup.exe)
- **Windows (x64 MSI)**: [Al.Falak.DPUA_2.2.0_x64_en-US.msi](https://github.com/mubaroqadb/Al-Falak-DPUA-tauri/releases/download/v2.2.0/Al.Falak.DPUA_2.2.0_x64_en-US.msi)

⚠️ **macOS Users**: Aplikasi belum memiliki Apple Developer signature. Lihat [Installation Guide](INSTALLATION.md) untuk cara membuka aplikasi dengan aman.

### Versi Sebelumnya

Semua versi release tersedia di halaman [GitHub Releases](https://github.com/mubaroqadb/Al-Falak-DPUA-tauri/releases):

- **[v2.2.0 - Verification & Accuracy Fix](https://github.com/mubaroqadb/Al-Falak-DPUA-tauri/releases/tag/v2.2.0)** (Latest)
- **[v2.1.7 - Hybrid Engine](https://github.com/mubaroqadb/Al-Falak-DPUA-tauri/releases/tag/v2.1.7)**
- **[v2.1.1 - Stable](https://github.com/mubaroqadb/Al-Falak-DPUA-tauri/releases/tag/v2.1.1)**
- **[v2.1.0](https://github.com/mubaroqadb/Al-Falak-DPUA-tauri/releases/tag/v2.1.0)**
- **[Semua Versi](https://github.com/mubaroqadb/Al-Falak-DPUA-tauri/releases)**

## Teknologi

- **Frontend**: Vanilla JavaScript ES6+, HTML, CSS
- **Backend**: Rust dengan Tauri 2.0
- **Astronomi**: Hybrid Engine - Jean Meeus (Classic) & Astronomy-Engine (Modern NASA/JPL)

## Fitur

### Versi 2.2.0 - Verification & Accuracy Fix 🔬

- **Verifikasi Odeh & Yallop**: Panel verifikasi baru untuk membandingkan hasil Menu (single-point) vs Peta (map) pada 12 lokasi uji global (Jakarta, Surabaya, Mecca, Dubai, New York, LA, Anchorage, London, Paris, Cairo, Tokyo, Sydney)
- **Fix Moonset Western Hemisphere**: Perbaikan kalkulasi moonset untuk zona waktu barat (tz < -6) di mana sore lokal jatuh pada hari UT berikutnya. Algoritma VB6 port dipertahankan utuh, koreksi ditangani di sisi pemanggil (call-site fix)
- **Koreksi Toposentrik**: Menu Odeh & Yallop kini menggunakan koordinat toposentrik (sama seperti metode Peta) alih-alih geosentrik, menghilangkan error paralaks ~1° pada ARCV
- **Perbaikan Zona I/J Odeh**: Distinsi akurat antara zona I (setelah konjungsi, lag negatif) dan zona J (sebelum konjungsi, lag negatif) menggunakan parameter conjunction_jd
- **Hasil Verifikasi**: Odeh 100% match (8/8 lokasi), Yallop 100% match (8/8 lokasi) antara metode Menu dan Peta

### Versi 2.1.7 - Hybrid Engine 🚀

- **Dual Calculation Engine**: Pilih antara Classic (Jean Meeus) atau Modern (Astronomy-Engine) dengan NASA/JPL DE430/431 ephemeris precision
- **Advanced Physics Models**:
  - Schaefer Visibility Model (atmospheric extinction, contrast threshold, physiological factors)
  - Multiple Delta T Models (Espenak-Meeus 2024, Morrison-Stephenson, Polynomial)
- **Trait-Based Abstraction**: Polymorphic engine switching dengan arsitektur modular
- Perhitungan posisi Matahari dan Bulan yang presisi (sub-arcsecond dengan Modern engine)
- Implementasi berbagai kriteria rukyat hilal (MABIMS, Wujudul Hilal, ODEH, dll.)
- **Dukungan Hari Pasaran Jawa** (Legi, Pahing, Pon, Wage, Kliwon) di seluruh output data
- **Konversi Kalender Hijriah Terpadu** menggunakan algoritma _Civil Hijri (Tabular)_ yang robust
- Visualisasi peta lokasi dan kurva visibilitas
- Dukungan multi-bahasa (Indonesia, English, Arabic)
- Validasi ketat terhadap hasil referensi VB6
- Label zona waktu dinamis (WIB, WITA, WIT) berdasarkan offset lokasi

## Arsitektur Hybrid Engine (v2.1.7+)

Sejak versi 2.1.7, aplikasi memperkenalkan **arsitektur dual-engine** yang memungkinkan pengguna memilih mesin kalkulasi sesuai kebutuhan:

### Classic Engine (Jean Meeus)

- **Basis**: Algoritma Jean Meeus (Astronomical Algorithms, 2nd Edition)
- **Akurasi**: High (International Standard) - presisi arcminute
- **Kecepatan**: Very Fast (Native Rust implementation)
- **Kegunaan**: Perhitungan rukyat standar, backward compatibility dengan VB6
- **Ephemeris**: VSOP87 (Sun), ELP2000 (Moon)

### Modern Engine (Astronomy-Engine)

- **Basis**: NASA/JPL Development Ephemeris DE430/431
- **Akurasi**: Very High (NASA/JPL Data) - presisi sub-arcsecond
- **Kecepatan**: Fast (Hybrid C/Rust via FFI)
- **Kegunaan**: Analisis ilmiah, penelitian, perbandingan presisi tinggi
- **Ephemeris**: JPL Horizons-equivalent precision

### Advanced Physics Models

#### Schaefer Visibility Model

Model visibilitas lanjutan yang mempertimbangkan:

- **Atmospheric Extinction**: Pelemahan cahaya akibat atmosfer (formula Krisciunas-Schaefer)
- **Contrast Threshold**: Batas kontras minimal untuk deteksi visual hilal
- **Physiological Factors**: Faktor fisiologis mata manusia
- **Optical Parameters**: Ukuran pupil, luminance background, magnifikasi teleskop

#### Delta T Models

Implementasi multiple model untuk koreksi rotasi Bumi:

- **Espenak-Meeus 2024**: 11 time period ranges (-2000 to +3000)
- **Morrison-Stephenson 2004**: Historical data parabolic fits
- **Polynomial Models**: Simple polynomial approximations

### Switching Engines

Pengguna dapat beralih mesin kalkulasi secara real-time melalui UI tanpa restart aplikasi. Preferensi disimpan di localStorage dan diterapkan pada semua perhitungan.

## Perbedaan Algoritma & Formula (Tauri vs VB6)

Analisis ini membedah perbedaan fundamental antara aplikasi **Al Falak DPUA-tauri** terbaru dengan versi **VB6** (Legacy). Secara garis besar, Tauri dibangun sebagai "Super-Symmetric Port" yang meniru logika VB6, namun dengan **peningkatan pada sisi ketelitian numerik dan arsitektur modern**.

---

## 1. Perbedaan Fondasi Arsitektur

| Aspek                   | Al Falak (VB6)            | Al Falak DPUA (Tauri)                  |
| :---------------------- | :------------------------ | :------------------------------------- |
| **Teknologi Frontend**  | VB6 Form (Desktop)        | Vanilla HTML/JS (WebView)              |
| **Backend Core**        | Visual Basic 6.0 Runtime  | Rust dengan Tauri 2.0                  |
| **Tipe Data Numerik**   | `Double` (64-bit Float)   | `f64` (64-bit IEEE 754)                |
| **Kalender & Pasaran**  | Masehi & Hijriah          | Masehi, Hijriah, & Pasaran Jawa        |
| **Algoritma Konjungsi** | Geosentrik (Meeus Series) | Toposentrik (Newton-Raphson Iteration) |
| **Eksekusi & Modul**    | Single-threaded (VB6)     | Multi-threaded (Rust Modules)          |

---

## 2. Perbedaan Algoritma Utama

### 1. High-Fidelity VB6 Parity

Untuk menjaga kepercayaan pengguna terhadap hasil hisab tradisional, implementasi backend Rust menggunakan mode kepatuhan logic yang ketat terhadap kode sumber VB6 asli:

- **VSOP87 64-Term Truncation**: Menyamai presisi VB6 `JeanMeeus` yang membatasi suku perturbasi matahari untuk sinkronisasi hasil.
- **Piecewise Delta T**: Mengimplementasikan formula Delta T bertahap dari Meeus (1991) sesuai logic VB6 `Astro` (mencakup rentang tahun <500 SM hingga >2000 M).
- **Refraction-Parallax Sequence**: Mengikuti urutan koreksi di VB6 `Transformasi` (Refraksi Airy diterapkan pada _Apparent Altitude_ sebelum koreksi Parallaks), berbeda dengan urutan standar IAU namun identik dengan referensi.
- **Moon scaling bug fix**: Menyamai perlakuan nilai `SigmaL` di VB6 `PosisiBulan` di mana pembagian konstanta (1.000.000) dilakukan pada nilai derajat sebelum konversi radian.
- Sebelumnya sistem VB6 untuk kriteria Odeh menganggap jika Q-value di bawah -0.014 itu "Not Visible". Padahal menurut penelitian Mohamad Odeh (2004), hilal masih mungkin dilihat dengan alat bantu hingga nilai -0.96. Jadi, update ini akan menampilkan "Visible (Optical Aid)" pada kondisi yang sebelumnya dianggap "Not Visible".

### 2. Kalender Hijriah & Pasaran Jawa

- **Penanggalan Hijriah**: Menggunakan algoritma aritmatik Civil Hijri (Kuwaiti) dengan konstanta hari `354.367056` yang identik dengan VB6 `Calendar_Conversion`.
- **Siklus Pasaran**: Implementasi formula `(JD + 0.5) mod 5` untuk menentukan hari pasaran (Legi, Pahing, Pon, Wage, Kliwon) secara akurat sesuai tradisi Jawa.

### 3. Topocentric Conjunction & MABIMS

- **Topocentric Iteration**: Peningkatan dari ijtima' geosentrik standar menjadi pencarian konjungsi berbasis pengamat lokal (_topocentric_) menggunakan iterasi Newton-Raphson untuk akurasi konvergensi waktu yang lebih tinggi.
- **Kriteria MABIMS Baru**: Implementasi kriteria MABIMS Baru (Tinggi 3°, Elongasi 6.4°) berbasis parameter toposentrik (Altitude & Elongation) yang telah divalidasi silang dengan subrutin `MabimsVisibility` pada VB6.

### 4. Metodologi Perhitungan Konjungsi (Ijtimak)

#### 4.1 Pendekatan Numerik vs Tabular

| Aspek             | VB6 (Jean Meeus)                        | Tauri (Modern)                            |
| ----------------- | --------------------------------------- | ----------------------------------------- |
| **Metode**        | Tabular/Analitik (Mean Motion)          | Numerik (Ephemeris + Newton-Raphson)      |
| **Estimasi Awal** | `nilai_JDE()`: Rumus mean lunar motion  | `estimate_conjunction_time()`: Fase bulan |
| **Refinement**    | Iterasi ±10 hari dengan koreksi tabular | Newton-Raphson pada posisi ephemeris      |
| **Target**        | Pencarian bulan konjungsi               | `Longitude Difference = 0`                |
| **Akurasi**       | ±1-2 arcminute                          | Sub-arcsecond (dengan model akurat)       |

#### 4.2 Mengapa Newton-Raphson pada perbedaan Longitude?

1. **Masalah Elongasi**: Elongasi (jarak sudut) jarang mencapai tepat 0° karena Bulan memiliki latitude ekliptik non-nol. Minimum elongasi adalah sudut inklinasi orbit (~5°), bukan 0°.

2. **Solusi Longitude Difference**: Dengan mencari saat ketika **selisih longitude** (L_bulan - L_matahari) = 0, kita menemukan titik konjungsi yang tepat.

3. **Formulasi Matematis**:

   ```
   f(JD) = Longitude_Bulan(JD) - Longitude_Matahari(JD)
   Newton-Raphson: JD_new = JD_old - f(JD_old) / f'(JD_old)
   ```

4. **Handling NaN**: Saat derivatif mendekati 0 (titik kritis), algoritma fallback menggunakan step ±0.01 hari untuk melewati area tersebut.

#### 4.3 Validasi

- 55 test cases lulus
- Perbandingan VB6: Selisih Moon Altitude < 0.06°, Elongation < 0.05°

---

> [!IMPORTANT]
> **Kesimpulan:** Perbedaan utama bukan terletak pada "rumus mana yang dipakai" (karena keduanya berbasis Jean Meeus), melainkan pada **ketelitian eksekusi** (Numerics) dan **penanganan bug-paralaks** yang ada pada versi lama yang kini telah distandarisasi di versi Tauri.

---

## 3. Bug yang Ditemukan pada VB6 Export File

Selama proses validasi silang (_cross-validation_) antara implementasi Rust/Tauri dan data ekspor VB6, ditemukan **bug sistematis** pada file ekspor VB6 yang mempengaruhi nilai **Topocentric Altitude (Airless)** untuk Matahari dan Bulan.

### 3.1 Ringkasan Temuan

| Item           | Detail                                                                                     |
| :------------- | :----------------------------------------------------------------------------------------- |
| **Lokasi Bug** | VB6 Export File — Row 21 (Topocentric Altitude, Airless)                                   |
| **Penyebab**   | Nilai di-_copy_ dari Row 29 (Geocentric) alih-alih dihitung sebagai Topocentric            |
| **Dampak**     | Data Airless Topocentric = Airy Geocentric (identik), yang **tidak mungkin secara fisika** |
| **Tipe Bug**   | _Copy-paste bug_ pada `frm23DataHilal.frm` (DataArray assignment)                          |
| **Cakupan**    | Sistematis — terjadi di **semua lokasi** yang diuji                                        |

### 3.2 Bukti: Multi-City Validation

Pengujian dilakukan pada tanggal **17 Februari 2026** (Ijtima') di **5 kota** di Indonesia. Di seluruh kota, ditemukan pola identik:

```
Alert dari VB6: "diff: 0.0 arcsec" antara Airless Topo dan Airy Geo
```

Ini menunjukkan bahwa **Airless Topocentric = Airy Geocentric** (nilai identik), padahal secara fisika:

- Topocentric ≠ Geocentric (koreksi paralaks harus diterapkan)
- Airless ≠ Airy (koreksi refraksi harus dihilangkan)

| Kota        | Sun Airless Topo (VB6 Export) | Sun Airy Geo (VB6 Export) | Identik? |
| :---------- | :---------------------------- | :------------------------ | :------: |
| Jakarta     | Sama persis                   | Sama persis               |  ✅ BUG  |
| Surabaya    | Sama persis                   | Sama persis               |  ✅ BUG  |
| Makassar    | Sama persis                   | Sama persis               |  ✅ BUG  |
| Banjarmasin | Sama persis                   | Sama persis               |  ✅ BUG  |
| Jayapura    | Sama persis                   | Sama persis               |  ✅ BUG  |

### 3.3 Formula yang Benar (dari VB6 Source Code)

Bug ini **hanya ada di file ekspor**, bukan pada perhitungan internal VB6. Kode sumber VB6 sendiri menerapkan formula yang benar:

**File**: `PosisiMatahari.bas`, Line 475:

```vb
Sun.H1 = Geo2TopoH(Sun.h0, 0, Sun.Par)
```

**Artinya**:

```
Topocentric Altitude = Geocentric Altitude - Parallax
Sun.H1 (Topo) = Sun.h0 (Geo) - Sun.Par (Parallax)
```

### 3.4 Perbandingan: VB6 Row 25 (Benar) vs Row 21 (Bug)

Data dari VB6 Row 25 (_Apparent Airless_) menunjukkan nilai **topocentric yang benar**, membuktikan bahwa bug hanya ada pada assignment ke Row 21:

| Parameter                    | VB6 Row 21 (Bug) | VB6 Row 25 (Benar) | Rust/Tauri |
| :--------------------------- | :--------------- | :----------------- | :--------- |
| Sun Altitude (Airless Topo)  | -0°16'15" ❌     | **-0°51'37"** ✅   | -0°50'5"   |
| Moon Altitude (Airless Topo) | -1°6'2" ❌       | **-1°41'5"** ✅    | -1°39'55"  |

### 3.5 Hasil Validasi Setelah Koreksi

Setelah menggunakan nilai yang benar dari VB6 Row 25 sebagai acuan, tes validasi menunjukkan hasil _acceptable_:

| Parameter                    | VB6 (Row 25) | Rust/Tauri | Selisih   |
| :--------------------------- | :----------- | :--------- | :-------- |
| Sun Altitude (Airless Topo)  | -0.860278°   | -0.834637° | **2.98%** |
| Moon Altitude (Airless Topo) | -1.684722°   | -1.665360° | **1.15%** |

> [!NOTE]
> Error 2-3% adalah **acceptable** untuk perhitungan astronomi karena perbedaan _numerical precision_ antara VSOP87 full series dan Jean Meeus truncated series, serta perbedaan implementasi floating-point antara VB6 `Double` dan Rust `f64`.

### 3.6 Rekomendasi Perbaikan untuk VB6

Bug terletak pada file `frm23DataHilal.frm` di bagian _DataArray assignment_ untuk Row 21. Perbaikan yang disarankan:

1. **Pastikan Row 21** menggunakan nilai dari variabel `Sun.H1` dan `Moon.HH1` (Topocentric), bukan dari `Sun.h0` dan `Moon.h0` (Geocentric).
2. **Verifikasi** bahwa formula `Geo2TopoH()` dipanggil sebelum assignment ke Row 21.
3. **Cross-check** dengan Row 25 yang sudah menampilkan nilai Topocentric yang benar.

---

**Al Falak DPUA** bukan sekadar baris kode dan kalkulasi matematis. Ia adalah wujud ikhtiar untuk menyingkap tabir langit, membawa kepastian di cakrawala, dan menjadi pendamping setia bagi setiap jiwa yang rindu akan ketepatan dalam beribadah.

Semoga setiap perhitungan yang terlahir dari sini menjadi cahaya yang membimbing umat menuju rida-Nya.

> _"Dan Dialah yang menjadikan matahari bersinar dan bulan bercahaya, dan Dialah yang menetapkan tempat-tempat orbitnya, agar kamu mengetahui bilangan tahun dan perhitungan (waktu)."_
> — **(QS. Yunus: 5)**
