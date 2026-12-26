# Building MMKart for Android (APK)

MMKart includes a Bevy Android entrypoint in `src/lib.rs` (`#[cfg(target_os = "android")] #[bevy::prelude::bevy_main]`), `crate-type = ["cdylib", "rlib"]` in `Cargo.toml`, and built-in on-screen touch controls (`Touch Controls: On`, enabled automatically on Android).

## Prerequisites

1. Install Android Studio / Android SDK + NDK (r25c or newer recommended).
2. Add Rust Android targets:
   ```bash
   rustup target add aarch64-linux-android armv7-linux-androideabi
   ```
3. Install `cargo-ndk`:
   ```bash
   cargo install cargo-ndk
   ```

## Step 1: Compile `libmmkart.so`

Run the helper script from the repository root:

```powershell
.\android\build_android.ps1
```

Or manually:

```bash
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build --release
```

## Step 2: Package the APK

1. Clone or copy Bevy's official `android_example` Gradle wrapper (`https://github.com/bevyengine/bevy/tree/main/examples/mobile/android_example`) into `android/`.
2. Set `android:label="MMKart"` and ensure `System.loadLibrary("mmkart")` (or `GameActivity` meta-data `android.app.lib_name` = `mmkart`) matches `Cargo.toml`'s `[package] name = "mmkart"`.
3. Build and install via Gradle + ADB:
   ```bash
   cd android
   ./gradlew assembleRelease
   adb install -r app/build/outputs/apk/release/app-release.apk
   ```
