# CFrame Engine 0.1.0-indev

Native Android ARM64 engine bootstrap, developed on `migration/cframe-native-android`.

## Native surface milestone

The Kotlin host embeds an Android `SurfaceView`. Rust acquires and retains its `ANativeWindow`, creates a wgpu surface, asks for a compatible adapter and device, and presents a GPU render-pass clear in a render loop. Both Vulkan and GLES are enabled for Android; the app reports the backend and adapter returned at runtime. Surface callbacks handle resize, pause, resume, and destruction. The renderer is dropped before its retained native window.

This first renderer milestone presents a real GPU frame, but it does not yet draw a 3D cube, provide a perspective camera, or handle touch rotation. It is not a Roblox runtime and does not include Luau or physics.

## Build

Use JDK 17, Android SDK API 36, Build Tools 36.0.0, NDK 28.2.13676358, Rust stable with target `aarch64-linux-android`, and cargo-ndk 4.1.2. The Android app and Rust native library target API 26 or later because the selected NDK NativeWindow bindings link `libnativewindow`. The `CFrame Engine Android ARM64` Actions workflow builds the native library, packages the Debug APK for `arm64-v8a`, checks JNI exports and APK contents, verifies APK signature/alignment, computes SHA-256, and uploads the APK artifact.

## Runtime verification

An Actions success proves cross-compilation and packaging only. Backend initialization, visible frame presentation, pause/resume behavior, cube geometry, touch controls, and device logs must be confirmed on the POCO M5 before claiming Android GPU compatibility.
