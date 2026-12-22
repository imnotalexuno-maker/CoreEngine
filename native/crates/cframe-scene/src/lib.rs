//! Scene extraction from the one Rook-backed CFrame runtime.
use cframe_core::{RenderPart, RobloxRuntime, Vector3};

pub struct SceneSnapshot {
    pub parts: Vec<RenderPart>,
    pub camera_target: Vector3,
}

pub fn snapshot(runtime: &RobloxRuntime) -> SceneSnapshot {
    SceneSnapshot { parts: runtime.render_parts(), camera_target: runtime.camera_target() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshot_uses_the_runtime_baseplate_and_character_parts() {
        let runtime = RobloxRuntime::new().expect("runtime");
        let scene = snapshot(&runtime);
        assert_eq!(scene.parts.len(), 10);
        assert!(scene.parts.iter().any(|part| part.size.x() > 100.0));
    }
}
