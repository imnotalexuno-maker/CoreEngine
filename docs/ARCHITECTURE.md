# Native Android renderer milestone

- `android/app`: Kotlin and Compose host. `EngineSurfaceView` owns the Android `SurfaceHolder` callbacks and a render thread that stops before a surface is released or the Activity enters the background.
- `native/crates/cframe-android`: JNI entry points. It calls `ANativeWindow_fromSurface` through `ndk::NativeWindow`, transfers the acquired reference into renderer state, serializes lifecycle and draw calls, and releases renderer resources on pause or surface destruction.
- `native/crates/cframe-renderer`: wgpu 0.19 renderer. It enables Vulkan and GLES backends, creates an Android NDK surface, requests a compatible adapter/device/queue, configures the swapchain, and presents a real GPU clear frame. The selected backend and adapter are reported at runtime.
- `native/crates/cframe-core` and `native/crates/cframe-scene`: remain the engine and scene boundaries; this milestone does not add scene geometry.

The Android minimum SDK and cargo-ndk platform are both API 26 because `ndk`'s `nativewindow` feature links the `libnativewindow` NDK library.

## Handle lifetime and threading

The JNI surface callback acquires an `ANativeWindow` reference. GPU initialization and frame presentation run on one dedicated Kotlin render thread. Rust serializes JNI lifecycle calls with a mutex. The renderer owns both `wgpu::Surface` and the acquired window; the surface is declared before its backing window so it is dropped first. Kotlin stops and joins the render thread before releasing the native surface. Pause releases wgpu resources; resume reacquires a fresh window and rebuilds the surface.

Surface resize reconfigures the surface. `Lost` and `Outdated` frame errors trigger one reconfigure/reacquire attempt. Other errors are shown in the status line. Both Vulkan and GLES are enabled, but a backend is only identified after an adapter is actually returned; build success alone is not evidence that either backend works on a device.

## Scope and verification

This is the first surface/frame increment. The frame is a GPU render-pass clear over a native Android surface, not a static image. A 3D cube, perspective camera, and touch-driven rotation are not implemented yet. CI can prove ARM64 compilation, JNI symbols in the APK, and APK packaging. GPU initialization and visible presentation still require installation and runtime observation on the POCO M5.
