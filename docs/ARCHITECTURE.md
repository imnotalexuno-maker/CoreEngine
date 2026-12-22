# Bootstrap architecture

- `android/app`: Kotlin Android host and Compose UI.
- `native/crates/cframe-android`: JNI cdylib boundary.
- `native/crates/cframe-core`: core crate boundary.
- `native/crates/cframe-scene`: scene crate boundary.
- `native/crates/cframe-renderer`: renderer crate boundary; currently no backend.

JNI currently returns a diagnostic string only. Compose displays that result. There is no native surface/render loop in Phase 1. The Android library is built for `aarch64-linux-android` and packaged in `arm64-v8a`.

## Verification limits

A successful Actions build proves cross-compilation and APK packaging. Physical-device installation, JNI execution, GPU surface creation, Vulkan/GLES backend selection, memory and performance remain unverified until tested on the POCO M5.
