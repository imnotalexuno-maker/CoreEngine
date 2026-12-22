# Phase 3 Repository Audit and Integration Decision

Audit date: 2026-12-22
Target branch: `migration/cframe-native-android`
CFrame Engine base commit: `e544b53e3f28ea15088569c78d8ce750b427b000`

This is a source-level audit. It does not claim Android compatibility for either upstream repository.

## Repository identity and pinned revisions

The requested Rook URL, `rojo-rbx/rook`, is not the repository audited. The correct URL supplied by the user is `https://github.com/AsyncFinn/rook`.

| Project | Default branch | Revision audited | Version | Root license | Relevant layout |
|---|---|---|---|---|---|
| Rook | `main` | `81690e1c417c5c73b09e9330461990cf2bfc1985` | 0.8.0 | Apache-2.0 | Rust workspace; edition 2024; declared Rust 1.97.1 |
| rbx-native | `dev` | `1862406a8de08cbe0b3bd73124f1fb2ee0bc80bc` | 0.4.3 | MIT | Rust workspace; edition 2021; declared Rust 1.96 |

The source repositories remain untouched. CFrame Engine's current native renderer is wgpu 0.19.4 and its Android host is Kotlin/Compose + JNI + ANativeWindow.

## Rook architecture and reusable modules

Rook has a single Roblox-like runtime built around its own DataModel and change journal:

- `rook-types`: Roblox datatypes including Vector3, CFrame, Color3, and dynamic Value.
- `rook-dom`: Instance tree, class/property reflection, Workspace/service lookup, and mutation journal.
- `rook-engine`: runtime services, scheduler, and script orchestration.
- `rook-lua`: Luau runtime built through mlua with vendored Luau.
- `rook-physics`: Roblox-oriented physics semantics implemented over Rapier.
- `rook-scene` + `rook-render`: scene extraction and wgpu rendering.
- `rook-formats`: Roblox place/model file loading and saving.
- `rook-content`: mesh, image, terrain, audio and asset decoding.
- `rook-platform`: replaceable host services; its `native` feature adds desktop-oriented filesystem, networking, clipboard, credential, and worker implementations.

Rook's renderer is not a standalone cube renderer. It consumes Rook scene snapshots and its own types/content. `rook-render` uses wgpu 30 and requests Vulkan, Metal, and DX12; the audited workspace does not enable GLES. Its `WindowSurface` expects a wgpu surface target and owns a complete Renderer. Integrating it would replace/adapt the existing 0.19.4 Android surface renderer and introduce a substantial renderer/content dependency graph.

Rook's physics is real Rapier-backed simulation at 240 Hz, but `rook-physics` is coupled to `rook-dom`, reflection, terrain, content and other Rook crates. It is not a small drop-in physics library. Rook declares offline local play; its README says joining official Roblox servers is not supported or a goal.

## rbx-native architecture and reusable modules

rbx-native is a native Roblox Studio-style desktop editor. Its workspace includes:

- `rbx_dom`: a custom WeakDom, instance/property/value types.
- `rbx_binary` and `rbx_xml`: place/model readers and writers built on that custom DOM.
- `rbx_reflection`: embedded API reflection data.
- `rbx_lua`: Luau bindings integrated with its editor and other services.
- `rbx_sim`: local run with physics, content, assets and Lua.
- `rbx_mesh`: Roblox mesh decoding with Draco support.
- `rbx_viewer` and `rbx_studio`: wgpu viewer and GPUI desktop editor.

The editor's GPUI host and desktop window integration are not an Android UI layer. The custom DOM is incompatible with Rook's `rook-dom` and `rook-types`; its formats, reflection, simulation, Lua and rendering crates depend on that custom DOM. Its mesh decoder also overlaps Rook's existing mesh/content decoder.

## Compatibility and integration matrix

| Component | Rook | rbx-native | CFrame Android decision |
|---|---|---|---|
| Rust | Edition 2024, Rust 1.97.1+ | Edition 2021, Rust 1.96+ | Rust stable in Actions must meet Rook's MSRV; verify by a real workflow |
| DOM / Instance | `rook-dom`, Rook reflection and Value | custom `rbx_dom` / WeakDom | Select Rook DOM as the one runtime tree; no parallel DOM |
| Roblox math types | `rook-types` | custom value types under `rbx_dom` | Select Rook Vector3/CFrame types |
| Luau | mlua + vendored Luau, coupled to Rook services | mlua + custom editor/plugin services | Defer both until the runtime API is established; never run two VMs |
| Physics | Rapier through Rook DOM, terrain and content | Rapier plus rbx-native runtime/content | Evaluate Rook's physics crate against Android; avoid adding a second physics world |
| Renderer | wgpu 30 + Rook scene/content pipeline | wgpu 30 + GPUI desktop viewer | Keep the proven CFrame Android wgpu surface for the first simulation slice; evaluate a deliberate Rook renderer migration separately |
| Place formats | Rook formats over Rojo rbx-dom types | custom binary/XML format stack over custom DOM | Rook formats are the candidate; rbx-native parser requires an explicit conversion adapter and is not needed for the procedural test world |
| Mesh decode | Rook content mesh decoder | Draco-capable `rbx_mesh` | No duplicate decoder in the initial simulation |
| Android host | no Android application host in audited workspace | GPUI desktop host | Keep Kotlin/Compose + JNI + Surface lifecycle in CFrame Engine |
| Official services | Rook says official Roblox server joining is not supported | tools include Open Cloud / editor integrations; not an official client runtime | No official-server authentication or client compatibility claimed |

## Dependency and license audit

- Rook's root work is Apache-2.0 and includes a NOTICE file. Its workspace directly uses permissive dependencies such as glam, rbx-dom crates, Rapier, wgpu, and mlua/Luau. The complete dependency license inventory must be generated from the exact Cargo.lock used by CFrame Engine before distributing a binary; Rook's lockfile is large and includes dependencies beyond the minimal modules proposed here.
- rbx-native's root work is MIT. The repository contains vendored components and third-party notices, including separate vendor license files and embedded-program notices. The root MIT license must not be treated as the license for every vendored or embedded component.
- The first candidate integration is limited to Rook's `rook-types` and `rook-dom`, pinned to the audited Rook commit. Their direct dependency graph includes Rook's terrain/reflection types plus glam, rbx_types, slotmap, rustc-hash, serde-related reflection data, and thiserror. These must be resolved and license-scanned from the resulting CFrame Cargo.lock; no binary release is cleared by this source audit alone.
- No rbx-native source is selected for the initial simulation because its DOM, file parsers, simulation, Luau, and mesh decoder overlap or are coupled to a competing runtime. If a later format interoperability adapter is needed, it must preserve the MIT notice, identify the pinned source revision and changed files, and include a tested conversion boundary.
- Rook's Apache-2.0 and NOTICE must be preserved if its code is vendored or redistributed. A Git dependency also requires retaining appropriate license and NOTICE attribution in source/binary distribution. The CFrame Engine's own Apache-2.0 policy does not relicense third-party code.

## Android risks and proof required

1. Rook's Rust MSRV is higher than CFrame Engine's current toolchain may be; the ARM64 Actions build is the authority.
2. Rook's full renderer uses wgpu 30 while CFrame Engine currently uses wgpu 0.19.4. Keeping both would duplicate GPU stacks and increase APK size; a migration needs a separate API and device verification.
3. Rook's physics crate pulls a broad runtime/content graph. Android ARM64 compatibility, link behavior, memory use, and frame cost remain unproven until cross-compiled.
4. A successful Rust build is not proof of JNI execution or rendering. The APK must contain the ARM64 library, and the POCO M5 must show movement, collision, jump, and pause/resume behavior.
5. The earlier POCO M5 screenshot proves only the initial Vulkan surface/frame on Mali-G57 MC2. It does not prove 3D geometry, physics, touch movement, or lifecycle recovery.

## Planned integration sequence

1. Pin and build Rook's types/DOM as the single Roblox-like object model; add focused Rust tests for Workspace, Part, Model, and player records.
2. Build the local simulation model and renderer bridge over the existing ANativeWindow/wgpu surface, with explicit capability labels and no fake fallbacks.
3. Evaluate Rook physics as the sole engine physics implementation against Android ARM64. If its dependency graph or integration boundary is not viable, document the evidence before selecting another physics implementation.
4. Add touch controls, camera, reset, FPS/backend/physics status, then obtain device evidence for behavior and Surface recreation.
5. Add .rbxl/.rbxlx import only after the selected single DOM conversion path has tests.
6. Revisit rbx-native only for a demonstrably non-duplicated feature with a tested adapter and complete third-party notices.

This document records source findings and selection decisions; it does not mark any of the planned integration or Android runtime checks as complete.
