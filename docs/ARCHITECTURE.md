# CFrame Engine native integration

This document describes the implementation on `migration/cframe-native-android`. It does not claim complete Roblox compatibility.

## Runtime and platform layers

- `android/app`: Kotlin and Jetpack Compose host. The welcome screen starts the official Roblox authorization page in the system browser, then enters the local CFrame Baseplate after an OAuth profile is returned.
- `RobloxOAuthClient`: Authorization Code with PKCE, state validation, the registered localhost callback, Roblox userinfo, refresh-token rotation, and local sign-out. The refresh token is encrypted with AES-GCM through Android Keystore. No Client Secret or Roblox password is stored.
- `EngineSurfaceView`: owns Android Surface lifecycle, render thread, and viewport touch events. It stops and joins the render thread before surface release.
- `cframe-android`: JNI boundary. Primitive input commands cross JNI through a synchronized queue. The non-Send Rook DOM lives in thread-local state on the render thread; it is never moved into the process-wide mutex.
- `cframe-core`: one Rook-backed DataModel/Workspace, Parts, local character and Rapier physics.
- `cframe-scene`: extracts renderable Parts and camera target from that same runtime.
- `cframe-renderer`: wgpu 0.19.4 creates the Android surface and renders the scene cuboids with a perspective camera and depth attachment. Vulkan and GLES backends are requested; an Android device report is required to claim which backend actually runs.

## Frame and input flow

The Kotlin render thread calls JNI for each frame. JNI initializes one Rook runtime on that thread, drains movement, jump, reset and orbit commands, advances Rook physics, extracts the Rook scene, then sends its geometry through the wgpu render pass. Movement buttons and the jump/reset controls call the native path. Viewport drags update the third-person camera.

The acquired `ANativeWindow` remains owned by the renderer until the wgpu Surface is dropped. Surface changes reconfigure the swapchain and rebuild the depth texture. Pause stops and joins the render thread, then releases GPU resources. On resume a fresh runtime and Surface are created; the current implementation restarts at the local spawn instead of preserving simulation state.

## Roblox OAuth boundary

The app uses only the official Roblox OAuth endpoints with `openid profile`. Roblox documents OAuth as beta and requires PKCE for public clients. The profile is fetched through the OpenID Connect user-information endpoint. This is identity authorization; it does not authenticate the app as an official Roblox game client and does not provide access to Roblox game servers.

## Implemented scope and current limits

Implemented source paths include Rook types, DOM and Rapier physics. CFrame's own wgpu renderer consumes parts from that DOM. The current scene contains a baseplate, spawn marker, two blocks and a blocky local character.

Not implemented: Luau, Roblox place-file loading, a Rook or rbx-native renderer, rbx-native code adapters, lighting/shadow system, editable properties, Explorer, console, object interaction, or official Roblox experience/server execution. The background clear color is not a sky system. Do not treat visual rendering, touch movement, jump, OAuth, or pause/resume as device-verified until the new APK is installed and exercised on the POCO M5.

CI can prove ARM64 compilation, Rust tests, JNI export checks and APK packaging. It cannot prove OAuth acceptance by the registered Roblox app or visible runtime behavior on the physical device.
