# Changelog

## 0.0.3-indev

- Connected Rook `rook-dom`, `rook-types` and `rook-physics` to a single local Baseplate runtime.
- Added a scene snapshot sourced from the Rook Workspace and a CFrame-owned wgpu cuboid pass with depth and a third-person perspective camera.
- Added JNI command dispatch for directional movement, jump, reset and camera orbit. The non-Send Rook DOM remains on the render thread.
- Added a Roblox OAuth 2.0 Authorization Code + PKCE client using the configured public Client ID and localhost callback; refresh tokens use Android Keystore AES-GCM storage.
- Bumped Android versionCode to 3/versionName to 0.0.3-indev and updated Actions artifact naming.
- Pending: final Actions success, Roblox OAuth device flow, POCO M5 runtime control/lifecycle validation, Luau, place-file/format adapters, editor panels, and rbx-native code integration.
