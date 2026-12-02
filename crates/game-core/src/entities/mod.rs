mod components;
mod registry;

pub use components::{Entity, EntityId, EntityKind, Facing, Transform};
pub use registry::{EntityError, MAX_ENTITIES, Registry, SpawnRequest};
