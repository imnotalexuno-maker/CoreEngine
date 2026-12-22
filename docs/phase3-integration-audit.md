# Phase 3 audit and integration status

Audit date: 2026-12-22
Target branch: `migration/cframe-native-android`

## Audited upstream revisions

| Project | Revision | Version | License |
|---|---|---:|---|
| Rook | `AsyncFinn/rook@81690e1c417c5c73b09e9330461990cf2bfc1985` | 0.8.0 | Apache-2.0 |
| rbx-native | `chteau/rbx-native@1862406a8de08cbe0b3bd73124f1fb2ee0bc80bc` | 0.4.3 | MIT at repository root; vendor/embedded licenses remain separate |

Neither upstream repository is modified.

## Components actually integrated

- Rook `rook-types`: CFrame, Vector3 and Value used by the core.
- Rook `rook-dom`: actual Workspace, Model, Humanoid and Part instances form the one local scene tree.
- Rook `rook-physics`: Rapier-backed physics advances the local character and collidable baseplate. Host tests cover falling/landing and jump state.
- CFrame `cframe-scene`: reads the Parts and camera target from that Rook runtime.
- CFrame `cframe-renderer`: wgpu 0.19.4 renders real box triangles from the scene snapshot, with a perspective camera and depth attachment.
- Kotlin/JNI: native Surface lifecycle, input command queue and OAuth entry UI.

The Android renderer remains CFrame-owned. Rook's `rook-render` uses wgpu 30 and a different scene/content pipeline; enabling it would add another wgpu stack and its audited workspace does not include GLES. It is not integrated.

## Components audited but not integrated

Rook `rook-engine`, `rook-lua`, `rook-scene`, `rook-render`, `rook-formats`, `rook-content`, `rook-platform` and `rook-terrain` are not direct CFrame dependencies. Some crates occur transitively through Rook physics, but CFrame does not call their engine, Luau, format, content, platform, terrain or renderer APIs.

No rbx-native crate is currently integrated. Its `rbx_dom` is a competing instance/value model; `rbx_binary`, `rbx_xml`, `rbx_lua`, `rbx_sim`, `rbx_mesh`, `rbx_viewer` and `rbx_studio` are coupled to that model and/or its desktop GPUI host. A future place-file adapter must convert into the single Rook DOM and pass format fixtures before it can be described as integrated.

## Android and dependency proof

The latest CI run is the evidence source for each commit. Rust ARM64 compilation, host tests, JNI exports, Gradle, APK contents and APK SHA must be reported only from a completed workflow. The existing POCO M5 screenshot from an earlier surface-only APK proves Vulkan surface presentation on that earlier build; it does not prove this scene, controls, OAuth or lifecycle.

The Rook dependencies are pinned by Git revision. The generated Cargo.lock and complete transitive SPDX/license scan still need to be checked into/attached to the build before calling the dependency set reproducible and distribution-ready. Preserve Rook's Apache-2.0 notice and each added dependency's own notices. No rbx-native code is copied, so its MIT notice is not a license for CFrame code.

## Roblox authentication boundary

The app uses the documented Roblox OAuth Authorization Code flow with PKCE as a public Android client, `openid profile` scopes and the supplied localhost callback. State is validated; the refresh token is encrypted with Android Keystore. The OAuth integration remains unverified until Roblox accepts the registered redirect and the flow is exercised on-device. OAuth profile identity does not enable official Roblox game-client/server access.

## Remaining acceptance tests

- Install and open the latest APK on the POCO M5.
- Verify actual geometry, camera, walking, jump and collision.
- Verify background/restart behavior and Surface recreation.
- Complete a real Roblox consent/login/logout and expiration/revocation path.
- Verify a full transitive dependency license inventory.
- Integrate/justify formats, Luau and rbx-native adapters before claiming the requested full fusion.
