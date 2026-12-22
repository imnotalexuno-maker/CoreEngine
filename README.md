# CFrame Engine 0.1.0-indev

Native Android ARM64 engine bootstrap. This branch replaces the temporary React/Vite scaffold; the original repository state is preserved on `backup/pre-cframe-native-migration-2026-12-22`.

## Phase 1 scope

Kotlin + Jetpack Compose host, Rust Cargo workspace, JNI bridge, ARM64 NDK build, Gradle Wrapper, and GitHub Actions. The core, scene, and renderer crates are module boundaries only. This bootstrap does not claim a 3D renderer, physics, Luau runtime, Roblox compatibility, or physical-device JNI validation.

## Build

Requires JDK 17, Android SDK API 36, Build Tools 36.0.0, NDK 28.2.13676358, Rust stable target `aarch64-linux-android`, and cargo-ndk 4.1.2. CI builds Debug APK for `arm64-v8a` and uploads it with SHA-256 output.

The next phase is to validate JNI on the POCO M5 and implement a real wgpu renderer against an Android surface before claiming viewport support.
