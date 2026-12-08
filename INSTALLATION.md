# Installation Guide - Al Falak DPUA

Panduan instalasi aplikasi Al Falak DPUA untuk berbagai platform.

## macOS Installation

### ⚠️ "App cannot be opened" Warning

Ketika pertama kali membuka aplikasi di macOS, Anda mungkin melihat peringatan:

> **"Al Falak DPUA" cannot be opened because Apple cannot verify that it is free from malware.**

Ini **NORMAL** untuk aplikasi yang belum di-notarize oleh Apple Developer Program. Aplikasi ini **AMAN**, hanya belum memiliki sertifikat Apple ($99/tahun).

### Cara Membuka Aplikasi (3 Metode)

#### **Metode 1: Klik Kanan → Open** (Paling Mudah)

1. **Jangan** double-click aplikasi
2. **Klik kanan** (atau Control+Click) pada aplikasi "Al Falak DPUA"
3. Pilih **"Open"** dari menu
4. Klik **"Open"** lagi di dialog konfirmasi
5. Aplikasi akan terbuka dan tersimpan sebagai aplikasi terpercaya

![macOS Open](https://support.apple.com/library/content/dam/edam/applecare/images/en_US/macos/Big-Sur/macos-big-sur-open-anyway-alert.png)

#### **Metode 2: System Settings**

1. Coba buka aplikasi (akan muncul warning)
2. Buka **System Settings** → **Privacy & Security**
3. Scroll ke bawah, cari bagian **Security**
4. Klik **"Open Anyway"** untuk "Al Falak DPUA"
5. Masukkan password Mac Anda
6. Buka aplikasi lagi

#### **Metode 3: Terminal** (Untuk Advanced User)

```bash
# Hapus quarantine attribute
xattr -cr "/Applications/Al Falak DPUA.app"

# Buka aplikasi
open "/Applications/Al Falak DPUA.app"
```

Atau jika aplikasi ada di Downloads:

```bash
xattr -cr ~/Downloads/"Al Falak DPUA.app"
open ~/Downloads/"Al Falak DPUA.app"
```

---

## Windows Installation

### Windows Defender SmartScreen Warning

Anda mungkin melihat: **"Windows protected your PC"**

**Cara bypass:**

1. Klik **"More info"**
2. Klik **"Run anyway"**
3. Instalasi akan berjalan normal

### Installer (.exe) atau MSI

**Setup EXE:**
- Double-click `Al.Falak.DPUA_2.2.2_x64-setup.exe`
- Ikuti wizard instalasi
- Aplikasi akan terinstall di `C:\Program Files\Al Falak DPUA\`

**MSI Installer:**
- Double-click `Al.Falak.DPUA_2.2.2_x64_en-US.msi`
- Lebih cocok untuk deployment enterprise/IT admin
- Bisa install silent: `msiexec /i Al.Falak.DPUA_2.2.2_x64_en-US.msi /quiet`

---

## Android Installation

### APK Installation

1. **Download APK** dari GitHub Releases
2. **Enable Unknown Sources:**
   - Settings → Security → Unknown Sources (ON)
   - Atau: Settings → Apps → Special Access → Install Unknown Apps → Chrome/Browser (Allow)
3. **Install APK:**
   - Buka file APK dari Downloads
   - Tap "Install"
   - Tap "Open" setelah instalasi selesai

### Play Protect Warning

Google Play Protect mungkin warning karena aplikasi belum di-publish ke Play Store.

**Cara bypass:**
1. Tap **"Install anyway"** atau **"More details"** → **"Install anyway"**

---

## Linux Installation (Coming Soon)

Saat ini belum ada build untuk Linux. Untuk build sendiri:

```bash
# Install dependencies
sudo apt install libwebkit2gtk-4.1-dev \
  build-essential curl wget file libssl-dev \
  libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev

# Clone repository
git clone https://github.com/hisab-dpua/hisabdpua-desktop.git
cd Al-Falak-DPUA-tauri/hisab-hilal-tauri

# Install Node dependencies
npm install

# Build
npm run tauri build

# Binary di: src-tauri/target/release/al-falak-dpua
```

---

## Uninstallation

### macOS
- Drag "Al Falak DPUA.app" ke Trash
- Empty Trash

### Windows
- Settings → Apps → Al Falak DPUA → Uninstall
- Atau: Control Panel → Programs → Uninstall a program

### Android
- Settings → Apps → Al Falak DPUA → Uninstall

---

## System Requirements

### macOS
- **macOS 10.13 (High Sierra)** atau lebih baru
- **Apple Silicon (M1/M2/M3)** atau Intel (x86_64)
- ~100 MB disk space

### Windows
- **Windows 10 (64-bit)** atau Windows 11
- **x64 processor**
- ~100 MB disk space

### Android
- **Android 7.0 (API 24)** atau lebih baru
- **ARMv7 atau ARM64** processor
- ~50 MB storage space

---

## Troubleshooting

### macOS: "App is damaged and can't be opened"

```bash
# Fix quarantine
xattr -cr "/path/to/Al Falak DPUA.app"

# Atau hapus extended attributes
sudo xattr -r -d com.apple.quarantine "/Applications/Al Falak DPUA.app"
```

### Windows: "VCRUNTIME140.dll not found"

Install **Microsoft Visual C++ Redistributable**:
- Download: https://aka.ms/vs/17/release/vc_redist.x64.exe
- Install dan restart komputer

### Android: "App not installed"

1. **Uninstall versi lama** terlebih dahulu
2. **Clear cache:** Settings → Apps → Package Installer → Clear Cache
3. **Restart device** dan coba install lagi

### Application Won't Start

1. **Restart komputer/device**
2. **Check antivirus/firewall** - add exception untuk Al Falak DPUA
3. **Reinstall** aplikasi

---

## Privacy & Security

### Data Collection
Aplikasi ini **TIDAK** mengumpulkan data pribadi Anda. Semua perhitungan dilakukan **secara lokal** di device Anda.

### Permissions

**macOS/Windows:**
- **Network Access** (Optional) - Hanya untuk check updates

**Android:**
- **Internet** (Optional) - Check updates
- **Storage** - Save calculation results

### Open Source
Source code tersedia di: https://github.com/hisab-dpua/hisabdpua-desktop

Anda bisa review code atau build sendiri jika tidak percaya dengan binary yang disediakan.

---

## Support

Jika mengalami masalah:

1. **Check dokumentasi** di repository GitHub
2. **Report issue** di: https://github.com/hisab-dpua/hisabdpua-desktop/issues
3. Include:
   - OS version
   - App version
   - Screenshot error (jika ada)
   - Steps to reproduce

---

## Updates

Aplikasi akan **otomatis check updates** saat online (jika diaktifkan di Settings).

Untuk manual update:
1. Download versi terbaru dari GitHub Releases
2. Uninstall versi lama
3. Install versi baru

---

## License

Al Falak DPUA adalah software open-source.
Lihat LICENSE file untuk detail.
