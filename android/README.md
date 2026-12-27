# Building MM Kart for Android (APK)

MM Kart uses Bevy's `GameActivity` (`androidx.games:games-activity:3.0.5`) entrypoint in `src/lib.rs` (`#[cfg(target_os = "android")] #[bevy::prelude::bevy_main]`), `crate-type = ["cdylib", "rlib"]` in `Cargo.toml`, and multi-touch steering wheel + gas/brake HUD controls (`Touch Controls: On` enabled automatically on Android).

## Option 1: Build & Download APK Automatically on GitHub Actions (Recommended)

This repository includes `.github/workflows/android-apk.yml`, which compiles `libmmkart.so` (`arm64-v8a`) and packages a ready-to-install debug APK on every push to `main` (or when triggered manually):

1. Open your repository on GitHub and click the **Actions** tab.
2. Select **Build Android APK** -> click the latest completed run (or **Run workflow**).
3. Under **Artifacts**, download **MMKart-Android-APK** (contains `app-debug.apk`).
4. Copy `app-debug.apk` to your Android phone (`arm64-v8a`, Android 8.0+) and tap to install (allow install from unknown sources if prompted).

## Option 2: Build Locally

1. Install Android Studio / Android SDK (API 35) + NDK + JDK 17 + Gradle 8.10.
2. Add the Rust Android target and `cargo-ndk`:
   ```bash
   rustup target add aarch64-linux-android
   cargo install cargo-ndk
   ```
3. Compile `libmmkart.so` + copy `libc++_shared.so`:
   ```powershell
   .\android\build_android.ps1
   ```
4. Build the APK with Gradle:
   ```bash
   gradle -p android assembleDebug
   adb install -r android/app/build/outputs/apk/debug/app-debug.apk
   ```
