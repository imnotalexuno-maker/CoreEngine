//! CFrame's local Roblox-like runtime boundary.
 //!
 //! The initial Instance tree and datatypes are provided by Rook's real
 //! runtime crates. This is a deliberately small local subset, not Roblox
 //! compatibility as a whole.
use rook_dom::{Dom, DomError, InstanceId};
pub use rook_types::{CFrame, Value, Vector3};

pub const ENGINE_NAME: &str = "CFrame Engine";

/// Owns the one local DataModel used by the simulation.
pub struct RobloxRuntime {
    pub dom: Dom,
    pub workspace: InstanceId,
}

impl RobloxRuntime {
    pub fn new() -> Result<Self, DomError> {
        let mut dom = Dom::new();
        let workspace = dom.get_service("Workspace")?;
        Ok(Self { dom, workspace })
    }

    pub fn create_model(
        &mut self,
        name: &str,
        parent: InstanceId,
    ) -> Result<InstanceId, DomError> {
        let model = self.dom.create_by_name("Model")?;
        self.dom.set_name(model, name.to_owned())?;
        self.dom.set_parent(model, Some(parent))?;
        Ok(model)
    }

    pub fn create_part(
        &mut self,
        name: &str,
        parent: InstanceId,
        position: Vector3,
        size: Vector3,
        anchored: bool,
    ) -> Result<InstanceId, DomError> {
        let part = self.dom.create_by_name("Part")?;
        self.dom.set_name(part, name.to_owned())?;
        self.dom.set_parent(part, Some(parent))?;
        self.dom.set_property_by_name(part, "Position", Value::Vector3(position))?;
        self.dom.set_property_by_name(part, "Size", Value::Vector3(size))?;
        self.dom.set_property_by_name(part, "Anchored", Value::Bool(anchored))?;
        self.dom
            .set_property_by_name(part, "CanCollide", Value::Bool(true))?;
        Ok(part)
    }

    pub fn instance_count(&self) -> usize {
        self.dom.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_a_real_rook_workspace_instance() {
        let runtime = RobloxRuntime::new().expect("Rook Workspace service");
        assert_eq!(runtime.dom.class_name(runtime.workspace), "Workspace");
        assert!(runtime.dom.parent(runtime.workspace).is_some());
    }

    #[test]
    fn creates_parts_in_the_workspace_with_rook_properties() {
        let mut runtime = RobloxRuntime::new().expect("Rook Workspace service");
        let size = Vector3::new(32.0, 1.0, 32.0);
        let part = runtime
            .create_part(
                "Baseplate",
                runtime.workspace,
                Vector3::new(0.0, -0.5, 0.0),
                size,
                true,
            )
            .expect("Rook Part");
        assert_eq!(runtime.dom.class_name(part), "Part");
        assert_eq!(runtime.dom.parent(part), Some(runtime.workspace));
        assert_eq!(runtime.dom.vector3_property(part, "Size"), Some(size.0));
        assert_eq!(runtime.dom.bool_property(part, "Anchored"), Some(true));
        assert!(runtime.dom.bool_property(part, "CanCollide").unwrap_or(false));
    }
}
