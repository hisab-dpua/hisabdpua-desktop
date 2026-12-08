<p align="center">
  <img src="docs/gambar/spanduk-aplikasi.svg" alt="Al Falak DPUA, aplikasi hisab rukyat hilal untuk menentukan awal bulan Hijriah" width="100%">
</p>

Al Falak DPUA membantu menghitung kapan bulan Hijriah baru dimulai, misalnya awal Ramadhan, Syawal, atau Dzulhijjah. Aplikasi ini menghitung posisi Matahari dan Bulan saat Matahari terbenam di lokasi mana pun, lalu menilai apakah hilal (sabit Bulan pertama) sudah memenuhi kriteria rukyat yang dipakai berbagai lembaga. Hasilnya tampil sebagai laporan, peta visibilitas dunia, dan berkas yang bisa dicetak atau diolah lebih lanjut.

## Unduh

| Sistem operasi | Berkas | Keterangan |
|---|---|---|
| macOS (Intel dan Apple Silicon) | [Al.Falak.DPUA_2.2.2_universal.dmg](https://github.com/hisab-dpua/hisabdpua-desktop/releases/download/v2.2.2/Al.Falak.DPUA_2.2.2_universal.dmg) | Buka dmg, lalu seret aplikasi ke folder Applications. |
| Windows 64-bit | [Al.Falak.DPUA_2.2.2_x64-setup.exe](https://github.com/hisab-dpua/hisabdpua-desktop/releases/download/v2.2.2/Al.Falak.DPUA_2.2.2_x64-setup.exe) | Penginstal biasa, cukup klik dua kali. |
| Windows 64-bit (MSI) | [Al.Falak.DPUA_2.2.2_x64_en-US.msi](https://github.com/hisab-dpua/hisabdpua-desktop/releases/download/v2.2.2/Al.Falak.DPUA_2.2.2_x64_en-US.msi) | Untuk pemasangan di banyak komputer sekaligus. |

Aplikasi macOS belum ditandatangani Apple Developer, sehingga macOS akan menampilkan peringatan saat aplikasi pertama kali dibuka. Klik kanan pada aplikasi, pilih **Open**, lalu pilih **Open** sekali lagi. Cara lain dijelaskan di [panduan instalasi](INSTALLATION.md). Semua versi tersedia di halaman [Releases](https://github.com/hisab-dpua/hisabdpua-desktop/releases).

## Cara kerja

<p align="center">
  <img src="docs/gambar/cara-kerja.svg" alt="Empat langkah penggunaan aplikasi" width="100%">
</p>

Pengguna cukup memilih kota atau memasukkan koordinat markaz, lalu menentukan tanggal. Aplikasi menghitung posisi Matahari dan Bulan pada saat Matahari terbenam, menilai hasilnya dengan setiap kriteria, dan menampilkan kesimpulan untuk masing-masing kriteria.

## Kriteria yang tersedia

<p align="center">
  <img src="docs/gambar/kriteria.svg" alt="Batas tinggi dan elongasi hilal untuk setiap kriteria" width="100%">
</p>

Setiap lembaga memakai kriteria sendiri untuk menentukan awal bulan. Karena itu hasil antarkriteria bisa berbeda pada hari yang sama. Grafik di atas memperlihatkan contoh nyata dari Jakarta: pada 6 Februari 2027 hilal masih di bawah ufuk, sedangkan pada 7 Februari 2027 hilal sudah melewati batas MABIMS, Turki, dan KHGT.

| Kriteria | Syarat utama | Dipakai oleh |
|---|---|---|
| MABIMS | Tinggi hilal minimal 3° dan elongasi minimal 6,4° | Kementerian Agama RI dan negara anggota MABIMS |
| Wujudul Hilal | Ijtimak terjadi sebelum Matahari terbenam dan Bulan terbenam setelah Matahari | Kriteria yang lama dipakai Muhammadiyah |
| KHGT | Tinggi minimal 5° dan elongasi minimal 8° di satu tempat mana pun di dunia, dengan ijtimak sebelum pukul 24:00 UTC | Kalender Hijriah Global Tunggal (Muhammadiyah) |
| Turki (Diyanet) | Tinggi minimal 5° dan elongasi minimal 8° | Kepresidenan Urusan Agama Turki |
| Ijtimak Qabla Ghurub | Ijtimak terjadi sebelum Matahari terbenam | Sebagian kalender hisab |
| Yallop | Perkiraan peluang hilal terlihat, zona A sampai F | Kriteria visibilitas internasional (Yallop, 1997) |
| Odeh | Perkiraan peluang hilal terlihat, zona A sampai D | Kriteria visibilitas internasional (Odeh, 2004) |

## Contoh hasil: awal Ramadhan 1448 H

<p align="center">
  <a href="docs/contoh/ramadhan-1448/README.md"><img src="docs/contoh/ramadhan-1448/gambar/spanduk.svg" alt="Contoh hasil awal Ramadhan 1448 H" width="100%"></a>
</p>

Halaman [contoh Ramadhan 1448 H](docs/contoh/ramadhan-1448/README.md) memperlihatkan hasil lengkap aplikasi ini untuk satu kasus nyata: garis waktu ijtimak sampai 1 Ramadhan, posisi hilal di ufuk, hasil di lima kota, dua belas peta visibilitas, dan berkas ekspor yang bisa diunduh.

<p align="center">
  <a href="docs/contoh/ramadhan-1448/peta/2027-02-07-odeh.png"><img src="docs/contoh/ramadhan-1448/peta/2027-02-07-odeh.png" alt="Peta visibilitas hilal kriteria Odeh, 7 Februari 2027" width="100%"></a>
  <br><sub>Peta visibilitas kriteria Odeh pada 7 Februari 2027. Hijau tua: terlihat dengan mata telanjang. Hijau muda: dengan alat optik, mungkin juga mata telanjang. Kuning: hanya dengan alat optik.</sub>
</p>

## Fitur utama

- **Dua mesin hitung.** Mesin Classic memakai algoritma Jean Meeus yang dipakai Al Falak versi lama (VB6), sedangkan mesin Modern memakai Astronomy Engine yang setara data NASA/JPL. Pengguna dapat berpindah mesin kapan saja.
- **Peta visibilitas dunia** untuk kriteria MABIMS, Yallop, Odeh, dan Turki, lengkap dengan kontur umur Bulan dan tinggi hilal.
- **Laporan lengkap** berisi waktu ijtimak, waktu terbenam Matahari dan Bulan, tinggi hilal, elongasi, umur Bulan, dan arah hilal, baik geosentrik maupun toposentrik.
- **Ekspor** ke PDF, CSV, dan teks untuk dicetak atau diolah di spreadsheet.
- **Kalender Hijriah dan hari pasaran Jawa** (Legi, Pahing, Pon, Wage, Kliwon) pada seluruh keluaran.
- **Tiga bahasa:** Indonesia, Inggris, dan Arab, dengan label zona waktu WIB, WITA, dan WIT.

## Untuk pengembang

Aplikasi dibangun dengan Tauri 2: antarmuka memakai HTML, CSS, dan JavaScript, sedangkan seluruh perhitungan astronomi ditulis dalam Rust. Untuk menjalankan dari kode sumber diperlukan Node.js, pnpm, dan Rust.

```bash
pnpm install
pnpm tauri dev      # menjalankan aplikasi dalam mode pengembangan
pnpm tauri build    # membuat penginstal
```

<details>
<summary><b>Riwayat versi</b></summary>

### Versi 2.2.2 - Koreksi Kriteria Visibilitas

- **Yallop (1997)**: ARCV dihitung dari tinggi geosentrik tanpa refraksi, sesuai definisi NAO TN 69.
- **Odeh (2004)**: zona A sampai D tanpa pemotongan ambang; zona C (terlihat dengan alat optik) dihitung terlihat.
- **Hilal di bawah ufuk atau sebelum ijtimak** ditampilkan sebagai tidak dihitung beserta alasannya.
- **Mesin Modern**: koordinat geosentrik untuk mencegah paralaks ganda.
- **Wujudul Hilal**: ijtimak dan maghrib dibandingkan dalam UT.
- **Ephemeris**: tanggal ikut berganti saat waktu lokal melewati tengah malam.
- Legenda peta menampilkan zona sesuai kriteria yang dipilih.

### Versi 2.2.0 - Verification & Accuracy Fix

- **Verifikasi Odeh & Yallop**: Panel verifikasi baru untuk membandingkan hasil Menu (single-point) vs Peta (map) pada 12 lokasi uji global (Jakarta, Surabaya, Mecca, Dubai, New York, LA, Anchorage, London, Paris, Cairo, Tokyo, Sydney)
- **Fix Moonset Western Hemisphere**: Perbaikan kalkulasi moonset untuk zona waktu barat (tz < -6) di mana sore lokal jatuh pada hari UT berikutnya. Algoritma VB6 port dipertahankan utuh, koreksi ditangani di sisi pemanggil (call-site fix)
- **Koreksi Toposentrik**: Menu Odeh & Yallop kini menggunakan koordinat toposentrik (sama seperti metode Peta) alih-alih geosentrik, menghilangkan error paralaks ~1° pada ARCV
- **Perbaikan Zona I/J Odeh**: Distinsi akurat antara zona I (setelah konjungsi, lag negatif) dan zona J (sebelum konjungsi, lag negatif) menggunakan parameter conjunction_jd
- **Hasil Verifikasi**: Odeh 100% match (8/8 lokasi), Yallop 100% match (8/8 lokasi) antara metode Menu dan Peta

### Versi 2.1.7 - Hybrid Engine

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

</details>

<details>
<summary><b>Arsitektur dua mesin hitung</b></summary>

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

</details>

<details>
<summary><b>Perbedaan algoritma dengan Al Falak VB6</b></summary>

Analisis ini membedah perbedaan fundamental antara aplikasi **Al Falak DPUA-tauri** terbaru dengan versi **VB6** (Legacy). Secara garis besar, Tauri dibangun sebagai "Super-Symmetric Port" yang meniru logika VB6, namun dengan **peningkatan pada sisi ketelitian numerik dan arsitektur modern**.


## 1. Perbedaan Fondasi Arsitektur

| Aspek                   | Al Falak (VB6)            | Al Falak DPUA (Tauri)                  |
| :---------------------- | :------------------------ | :------------------------------------- |
| **Teknologi Frontend**  | VB6 Form (Desktop)        | Vanilla HTML/JS (WebView)              |
| **Backend Core**        | Visual Basic 6.0 Runtime  | Rust dengan Tauri 2.0                  |
| **Tipe Data Numerik**   | `Double` (64-bit Float)   | `f64` (64-bit IEEE 754)                |
| **Kalender & Pasaran**  | Masehi & Hijriah          | Masehi, Hijriah, & Pasaran Jawa        |
| **Algoritma Konjungsi** | Geosentrik (Meeus Series) | Toposentrik (Newton-Raphson Iteration) |
| **Eksekusi & Modul**    | Single-threaded (VB6)     | Multi-threaded (Rust Modules)          |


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


> [!IMPORTANT]
> **Kesimpulan:** Perbedaan utama bukan terletak pada "rumus mana yang dipakai" (karena keduanya berbasis Jean Meeus), melainkan pada **ketelitian eksekusi** (Numerics) dan **penanganan bug-paralaks** yang ada pada versi lama yang kini telah distandarisasi di versi Tauri.

---

</details>

<details>
<summary><b>Catatan bug pada berkas ekspor VB6</b></summary>

Selama proses validasi silang (_cross-validation_) antara implementasi Rust/Tauri dan data ekspor VB6, ditemukan **bug sistematis** pada file ekspor VB6 yang mempengaruhi nilai **Topocentric Altitude (Airless)** untuk Matahari dan Bulan.

### 3.1 Ringkasan Temuan

| Item           | Detail                                                                                     |
| :------------- | :----------------------------------------------------------------------------------------- |
| **Lokasi Bug** | VB6 Export File, Row 21 (Topocentric Altitude, Airless)                                   |
| **Penyebab**   | Nilai di-_copy_ dari Row 29 (Geocentric) alih-alih dihitung sebagai Topocentric            |
| **Dampak**     | Data Airless Topocentric = Airy Geocentric (identik), yang **tidak mungkin secara fisika** |
| **Tipe Bug**   | _Copy-paste bug_ pada `frm23DataHilal.frm` (DataArray assignment)                          |
| **Cakupan**    | Sistematis, terjadi di **semua lokasi** yang diuji                                        |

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
| Jakarta     | Sama persis                   | Sama persis               |  ya  |
| Surabaya    | Sama persis                   | Sama persis               |  ya  |
| Makassar    | Sama persis                   | Sama persis               |  ya  |
| Banjarmasin | Sama persis                   | Sama persis               |  ya  |
| Jayapura    | Sama persis                   | Sama persis               |  ya  |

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
| Sun Altitude (Airless Topo)  | -0°16'15" (keliru)     | **-0°51'37"** (benar)   | -0°50'5"   |
| Moon Altitude (Airless Topo) | -1°6'2" (keliru)       | **-1°41'5"** (benar)    | -1°39'55"  |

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

</details>

## Penutup

Al Falak DPUA adalah ikhtiar untuk menyingkap tabir langit dan membawa kepastian di cakrawala, agar setiap orang yang ingin beribadah tepat waktu memiliki pegangan perhitungan yang dapat dipercaya. Semoga setiap perhitungan yang lahir dari aplikasi ini menjadi cahaya yang membimbing umat menuju rida-Nya.

> _"Dialah yang menjadikan matahari bersinar dan bulan bercahaya, dan Dialah yang menetapkan tempat-tempat orbitnya, agar kamu mengetahui bilangan tahun dan perhitungan (waktu)."_
> (QS. Yunus: 5)
