use crate::simulation::Position;

/// Runtime identity; never reused within a registry's lifetime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntityId(pub(crate) u64);

impl EntityId {
    pub fn value(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityKind {
    Player,
    Npc,
    Creature,
    Object,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Facing {
    North,
    East,
    #[default]
    South,
    West,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    pub region_id: u32,
    pub position: Position,
    pub facing: Facing,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entity {
    pub(crate) id: EntityId,
    pub(crate) kind: EntityKind,
    pub(crate) transform: Transform,
    pub(crate) spawned_at_tick: u64,
}

impl Entity {
    pub fn id(&self) -> EntityId {
        self.id
    }

    pub fn kind(&self) -> EntityKind {
        self.kind
    }

    pub fn transform(&self) -> Transform {
        self.transform
    }

    pub fn spawned_at_tick(&self) -> u64 {
        self.spawned_at_tick
    }
}
