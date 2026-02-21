# Android Build Guide

Panduan untuk build aplikasi Al Falak DPUA untuk platform Android.

## Prerequisites

1. **Android Studio** (untuk development lokal)
2. **Java 17 JDK**
3. **Android SDK** (API 24+)
4. **Android NDK**
5. **Rust** dengan target Android

## Setup Lokal

### 1. Install Rust Targets untuk Android

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
```

### 2. Initialize Android di Tauri

```bash
npm install
npm run tauri android init
```

Ini akan membuat folder `src-tauri/gen/android/` dengan konfigurasi Android.

### 3. Build APK Lokal

**Debug Build:**
```bash
npm run tauri android build -- --apk
```

**Release Build:**
```bash
npm run tauri android build -- --apk --release
```

APK akan tersimpan di:
- Debug: `src-tauri/gen/android/app/build/outputs/apk/universal/debug/`
- Release: `src-tauri/gen/android/app/build/outputs/apk/universal/release/`

## Setup Android Signing (untuk Production)

### 1. Generate Keystore

```bash
keytool -genkey -v -keystore al-falak-dpua.keystore -alias alfalak -keyalg RSA -keysize 2048 -validity 10000
```

**PENTING:** Simpan password dengan aman!

### 2. Konfigurasi Signing di Tauri

Edit file `src-tauri/gen/android/app/build.gradle.kts`:

```kotlin
android {
    signingConfigs {
        create("release") {
            storeFile = file("../../../al-falak-dpua.keystore")
            storePassword = System.getenv("ANDROID_KEYSTORE_PASSWORD")
            keyAlias = "alfalak"
            keyPassword = System.getenv("ANDROID_KEY_PASSWORD")
        }
    }

    buildTypes {
        release {
            signingConfig = signingConfigs.getByName("release")
            // ... existing config
        }
    }
}
```

### 3. Setup GitHub Secrets

Untuk build di GitHub Actions, tambahkan secrets di repository:

1. Go to: `Settings` → `Secrets and variables` → `Actions`
2. Tambahkan secrets:
   - `ANDROID_KEYSTORE_PASSWORD` = password keystore Anda
   - `ANDROID_KEY_PASSWORD` = password key alias Anda

3. Upload keystore file:
   - Encode keystore ke base64:
     ```bash
     base64 al-falak-dpua.keystore > keystore.txt
     ```
   - Copy isi `keystore.txt` dan tambahkan sebagai secret:
     - `ANDROID_KEYSTORE_BASE64` = isi file keystore.txt

4. Update workflow untuk decode keystore (sudah included di `.github/workflows/build-android.yml`)

## GitHub Actions Build

### Manual Trigger

1. Go to: `Actions` → `Build Android APK`
2. Click `Run workflow`
3. Pilih `release_type`:
   - **debug** - Build debug APK (tidak perlu signing)
   - **release** - Build release APK (perlu signing key)
4. Download APK dari Artifacts

### Tag-based Release

Push tag untuk trigger otomatis release build:

```bash
git tag v2.1.8-android
git push origin v2.1.8-android
```

APK akan otomatis ter-upload ke GitHub Releases.

## Struktur APK Output

```
src-tauri/gen/android/app/build/outputs/apk/
├── universal/
│   ├── debug/
│   │   └── app-universal-debug.apk
│   └── release/
│       └── app-universal-release.apk
└── split/
    ├── arm64-v8a/
    ├── armeabi-v7a/
    ├── x86/
    └── x86_64/
```

**Universal APK** = Support semua arsitektur (ARM, x86)
**Split APK** = APK terpisah per arsitektur (ukuran lebih kecil)

## Troubleshooting

### Error: Android SDK not found

```bash
export ANDROID_HOME=$HOME/Android/Sdk
export PATH=$PATH:$ANDROID_HOME/tools:$ANDROID_HOME/platform-tools
```

### Error: NDK not found

Install NDK via Android Studio:
- SDK Manager → SDK Tools → NDK (Side by side)

### Error: Gradle build failed

```bash
cd src-tauri/gen/android
./gradlew clean
cd ../../..
npm run tauri android build -- --apk
```

## Testing APK

### Install di Device/Emulator

```bash
adb install src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk
```

### Check Logs

```bash
adb logcat | grep -i tauri
```

## File Size

- Debug APK: ~40-60 MB
- Release APK: ~20-40 MB (dengan ProGuard/R8)

## Minimum Requirements

- Android 7.0 (API Level 24)
- ~50 MB storage space
- ARMv7 atau ARM64 processor

## Notes

- GitHub Actions build time: ~15-20 menit
- Universal APK lebih besar tapi kompatibel dengan semua device
- Release APK harus signed untuk publish ke Play Store
- Debug APK bisa install langsung tanpa signing

## Resources

- [Tauri Android Guide](https://tauri.app/v2/guides/building/android/)
- [Android Signing Guide](https://developer.android.com/studio/publish/app-signing)
- [GitHub Actions for Android](https://github.com/android-actions)
