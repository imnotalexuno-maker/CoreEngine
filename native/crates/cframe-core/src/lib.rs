//! CFrame's local Roblox-like runtime boundary.
 //!
 //! Rook supplies the Instance/DataModel, Roblox math types, and Rapier-backed
 //! Roblox physics. This is a deliberately small local subset, not complete
 //! Roblox compatibility.
use rook_dom::{Dom, DomError, InstanceId};
use rook_physics::Physics;
pub use rook_types::{CFrame, Value, Vector3};

pub const ENGINE_NAME: &str = "CFrame Engine";
const WALK_SPEED: f32 = 8.0;
const JUMP_SPEED: f32 = 38.0;

#[derive(Clone, Copy, Debug)]
pub struct RenderPart {
    pub center: Vector3,
    pub size: Vector3,
    pub color: [f32; 3],
}

/// Owns the single local DataModel, Workspace, scene fixtures and physics world.
pub struct RobloxRuntime {
    pub dom: Dom,
    pub workspace: InstanceId,
    pub baseplate: InstanceId,
    pub character: InstanceId,
    pub root_part: InstanceId,
    pub physics: Physics,
    visual_parts: Vec<(InstanceId, Vector3)>,
    renderable_parts: Vec<InstanceId>,
    move_direction: Vector3,
}

impl RobloxRuntime {
    pub fn new() -> Result<Self, DomError> {
        let mut dom = Dom::new();
        let workspace = dom.get_service("Workspace")?;
        let baseplate = create_part(
            &mut dom, "Baseplate", workspace, Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(128.0, 1.0, 128.0), true, true,
        )?;
        let mut renderable_parts = vec![baseplate];

        let spawn = create_part(
            &mut dom, "SpawnLocation", workspace, Vector3::new(0.0, 0.5, 0.0),
            Vector3::new(6.0, 1.0, 6.0), true, true,
        )?;
        renderable_parts.push(spawn);

        for (name, position, size) in [
            ("Block_A", Vector3::new(6.0, 1.5, 0.0), Vector3::new(3.0, 2.0, 3.0)),
            ("Block_B", Vector3::new(-5.0, 2.0, -4.0), Vector3::new(2.0, 3.0, 2.0)),
        ] {
            renderable_parts.push(create_part(&mut dom, name, workspace, position, size, true, true)?);
        }

        let character = dom.create_by_name("Model")?;
        dom.set_name(character, "LocalPlayer".to_owned())?;
        dom.set_parent(character, Some(workspace))?;
        let humanoid = dom.create_by_name("Humanoid")?;
        dom.set_name(humanoid, "Humanoid".to_owned())?;
        dom.set_parent(humanoid, Some(character))?;
        let root_part = create_part(
            &mut dom, "HumanoidRootPart", character, Vector3::new(0.0, 8.0, 0.0),
            Vector3::new(2.0, 4.0, 2.0), false, true,
        )?;
        dom.set_property_by_name(root_part, "Transparency", Value::Float32(1.0))?;

        let mut visual_parts = Vec::new();
        for (name, offset, size) in [
            ("Torso", Vector3::new(0.0, 0.45, 0.0), Vector3::new(1.5, 2.0, 0.9)),
            ("Head", Vector3::new(0.0, 2.0, 0.0), Vector3::new(1.2, 1.2, 1.2)),
            ("LeftArm", Vector3::new(-1.05, 0.45, 0.0), Vector3::new(0.55, 1.8, 0.65)),
            ("RightArm", Vector3::new(1.05, 0.45, 0.0), Vector3::new(0.55, 1.8, 0.65)),
            ("LeftLeg", Vector3::new(-0.4, -1.45, 0.0), Vector3::new(0.65, 1.8, 0.75)),
            ("RightLeg", Vector3::new(0.4, -1.45, 0.0), Vector3::new(0.65, 1.8, 0.75)),
        ] {
            let part = create_part(
                &mut dom, name, character,
                Vector3::new(offset.x(), 8.0 + offset.y(), offset.z()), size, true, false,
            )?;
            visual_parts.push((part, offset));
            renderable_parts.push(part);
        }

        let mut runtime = Self {
            dom, workspace, baseplate, character, root_part, physics: Physics::new(),
            visual_parts, renderable_parts, move_direction: Vector3::ZERO,
        };
        runtime.physics.sync(&mut runtime.dom);
        Ok(runtime)
    }

    pub fn set_move_direction(&mut self, x: f32, z: f32) -> Result<(), DomError> {
        let direction = Vector3::new(x.clamp(-1.0, 1.0), 0.0, z.clamp(-1.0, 1.0));
        self.move_direction = if direction.magnitude() > 1.0 { direction.unit() } else { direction };
        let current = self.dom.vector3_property(self.root_part, "AssemblyLinearVelocity").unwrap_or_default();
        self.dom.set_property_by_name(
            self.root_part, "AssemblyLinearVelocity",
            Value::Vector3(Vector3::new(self.move_direction.x() * WALK_SPEED, current.y, self.move_direction.z() * WALK_SPEED)),
        )
    }

    pub fn jump(&mut self) -> Result<bool, DomError> {
        let position = self.dom.cframe_property(self.root_part, "CFrame")
            .map(|cframe| cframe.position).unwrap_or_default();
        let velocity = self.dom.vector3_property(self.root_part, "AssemblyLinearVelocity").unwrap_or_default();
        if position.y > 3.1 || velocity.y.abs() > 0.5 { return Ok(false); }
        self.dom.set_property_by_name(
            self.root_part, "AssemblyLinearVelocity",
            Value::Vector3(Vector3::new(self.move_direction.x() * WALK_SPEED, JUMP_SPEED, self.move_direction.z() * WALK_SPEED)),
        )?;
        Ok(true)
    }

    pub fn advance(&mut self, dt: f64) -> Result<(), DomError> {
        self.physics.sync(&mut self.dom);
        self.physics.step(dt.clamp(0.0, 0.05));
        let _moved = self.physics.write_back(&mut self.dom);
        self.update_character_visuals()
    }

    fn update_character_visuals(&mut self) -> Result<(), DomError> {
        let root = self.dom.cframe_property(self.root_part, "CFrame")
            .map(|cframe| cframe.position).unwrap_or_default();
        for (id, offset) in &self.visual_parts {
            self.dom.set_property_by_name(
                *id, "CFrame",
                Value::CFrame(CFrame::from_position(Vector3::new(
                    root.x + offset.x(), root.y + offset.y(), root.z + offset.z(),
                ).0)),
            )?;
        }
        Ok(())
    }

    pub fn render_parts(&self) -> Vec<RenderPart> {
        self.renderable_parts.iter().filter_map(|id| {
            let center = self.dom.cframe_property(*id, "CFrame")?.position;
            let size = self.dom.vector3_property(*id, "Size")?;
            let color = match self.dom.name(*id) {
                "Baseplate" => [0.30, 0.52, 0.32],
                "SpawnLocation" => [0.95, 0.67, 0.18],
                "Block_A" => [0.20, 0.52, 0.88],
                "Block_B" => [0.85, 0.32, 0.24],
                "Head" => [0.95, 0.78, 0.52],
                "Torso" => [0.18, 0.42, 0.78],
                _ if self.dom.name(*id).contains("Arm") => [0.20, 0.45, 0.82],
                _ => [0.16, 0.25, 0.45],
            };
            Some(RenderPart { center, size, color })
        }).collect()
    }

    pub fn camera_target(&self) -> Vector3 {
        self.dom.cframe_property(self.root_part, "CFrame")
            .map(|cframe| cframe.position).unwrap_or_default()
    }

    pub fn instance_count(&self) -> usize { self.dom.len() }
}

fn create_part(
    dom: &mut Dom, name: &str, parent: InstanceId, position: Vector3,
    size: Vector3, anchored: bool, can_collide: bool,
) -> Result<InstanceId, DomError> {
    let part = dom.create_by_name("Part")?;
    dom.set_name(part, name.to_owned())?;
    dom.set_parent(part, Some(parent))?;
    dom.set_property_by_name(part, "CFrame", Value::CFrame(CFrame::from_position(position.0)))?;
    dom.set_property_by_name(part, "Size", Value::Vector3(size))?;
    dom.set_property_by_name(part, "Anchored", Value::Bool(anchored))?;
    dom.set_property_by_name(part, "CanCollide", Value::Bool(can_collide))?;
    Ok(part)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn creates_a_rook_workspace_and_local_character() {
        let runtime = RobloxRuntime::new().expect("Rook Workspace service");
        assert_eq!(runtime.dom.class_name(runtime.workspace), "Workspace");
        assert_eq!(runtime.dom.class_name(runtime.character), "Model");
        assert_eq!(runtime.dom.class_name(runtime.root_part), "Part");
        assert_eq!(runtime.dom.parent(runtime.root_part), Some(runtime.character));
        assert!(runtime.dom.parent(runtime.workspace).is_some());
    }
    #[test]
    fn creates_anchored_baseplate_and_collision_blocks() {
        let runtime = RobloxRuntime::new().expect("Rook Workspace service");
        assert_eq!(runtime.dom.name(runtime.baseplate), "Baseplate");
        assert_eq!(runtime.dom.bool_property(runtime.baseplate, "Anchored"), Some(true));
        assert_eq!(runtime.dom.bool_property(runtime.baseplate, "CanCollide"), Some(true));
        assert_eq!(runtime.render_parts().len(), 10);
    }
    #[test]
    fn rapier_physics_brings_the_character_to_the_baseplate() {
        let mut runtime = RobloxRuntime::new().expect("Rook Workspace service");
        for _ in 0..120 { runtime.advance(1.0 / 60.0).expect("physics frame"); }
        let position = runtime.dom.cframe_property(runtime.root_part, "CFrame").unwrap().position;
        assert!(position.y > 2.0 && position.y < 3.1, "expected grounded root, got y={}", position.y);
    }
    #[test]
    fn jump_only_starts_from_near_the_ground() {
        let mut runtime = RobloxRuntime::new().expect("Rook Workspace service");
        assert!(!runtime.jump().expect("jump check while falling"));
        for _ in 0..150 { runtime.advance(1.0 / 60.0).expect("physics frame"); }
        assert!(runtime.jump().expect("ground jump"));
    }
}
