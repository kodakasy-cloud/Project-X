//! Deterministic, transport-independent simulation foundation.
use crate::entities::{Entity, EntityError, EntityId, Registry, SpawnRequest, Transform};

pub const TICKS_PER_SECOND: u32 = 20;
pub const TICK_MILLIS: u64 = 1_000 / TICKS_PER_SECOND as u64;

pub use crate::world::{INITIAL_REGION, Position, Region};

#[derive(Debug, Default)]
pub struct Simulation {
    tick: u64,
    entities: Registry,
}

impl Simulation {
    pub fn entities(&self) -> &Registry {
        &self.entities
    }

    pub fn spawn(&mut self, request: SpawnRequest) -> Result<EntityId, EntityError> {
        self.entities.spawn(request, &[INITIAL_REGION], self.tick)
    }

    pub fn despawn(&mut self, id: EntityId) -> Result<Entity, EntityError> {
        self.entities.despawn(id)
    }

    /// Server-only relocation primitive; not a movement or collision system.
    pub fn relocate(&mut self, id: EntityId, transform: Transform) -> Result<(), EntityError> {
        self.entities.relocate(id, transform, &[INITIAL_REGION])
    }

    pub fn step(&mut self) {
        self.tick = self.tick.saturating_add(1);
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn regions(&self) -> &'static [Region] {
        &[INITIAL_REGION]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_tick_period() {
        assert_eq!(TICK_MILLIS * u64::from(TICKS_PER_SECOND), 1_000);
    }

    #[test]
    fn counts_executed_steps() {
        let mut world = Simulation::default();
        for _ in 0..TICKS_PER_SECOND {
            world.step();
        }
        assert_eq!(world.tick(), 20);
    }

    #[test]
    fn rejects_invalid_positions() {
        assert!(Position::new(f32::NAN, 0.0).is_none());
        assert!(Position::new(0.0, f32::INFINITY).is_none());
    }

    #[test]
    fn region_has_half_open_bounds() {
        let world = Simulation::default();
        let region = world.regions()[0];
        assert!(region.contains(Position::new(0.0, 0.0).unwrap()));
        assert!(region.contains(Position::new(1279.5, 100.0).unwrap()));
        assert!(!region.contains(Position::new(1280.0, 0.0).unwrap()));
        assert!(!region.contains(Position::new(-0.1, 0.0).unwrap()));
    }
}

#[cfg(test)]
mod entity_tests {
    use super::*;
    use crate::entities::{EntityKind, Facing, MAX_ENTITIES};

    fn request(kind: EntityKind, region_id: u32, x: f32) -> SpawnRequest {
        SpawnRequest {
            kind,
            transform: Transform {
                region_id,
                position: Position::new(x, 10.0).unwrap(),
                facing: Facing::South,
            },
        }
    }

    #[test]
    fn all_kinds_and_unique_ids() {
        let mut sim = Simulation::default();
        for (i, kind) in [
            EntityKind::Player,
            EntityKind::Npc,
            EntityKind::Creature,
            EntityKind::Object,
        ]
        .into_iter()
        .enumerate()
        {
            let id = sim.spawn(request(kind, 1, 10.0)).unwrap();
            assert_eq!(id.value(), i as u64 + 1);
            assert_eq!(sim.entities().get(id).unwrap().kind(), kind);
        }
        assert_eq!(sim.entities().iter().count(), 4);
    }

    #[test]
    fn rejects_invalid_spawn_without_mutation() {
        let mut sim = Simulation::default();
        assert_eq!(
            sim.spawn(request(EntityKind::Npc, 2, 10.0)),
            Err(EntityError::UnknownRegion)
        );
        assert_eq!(
            sim.spawn(request(EntityKind::Npc, 1, 1280.0)),
            Err(EntityError::OutsideRegion)
        );
        assert!(sim.entities().is_empty());
        assert_eq!(
            sim.spawn(request(EntityKind::Npc, 1, 10.0))
                .unwrap()
                .value(),
            1
        );
    }

    #[test]
    fn removal_never_reuses_id() {
        let mut sim = Simulation::default();
        let req = request(EntityKind::Object, 1, 10.0);
        let id = sim.spawn(req).unwrap();
        assert_eq!(sim.despawn(id).unwrap().id(), id);
        assert_eq!(sim.despawn(id), Err(EntityError::NotFound));
        assert!(sim.spawn(req).unwrap() > id);
    }

    #[test]
    fn relocation_is_validated_and_atomic() {
        let mut sim = Simulation::default();
        let req = request(EntityKind::Player, 1, 10.0);
        let id = sim.spawn(req).unwrap();
        assert_eq!(
            sim.relocate(id, request(EntityKind::Player, 1, -1.0).transform),
            Err(EntityError::OutsideRegion)
        );
        assert_eq!(sim.entities().get(id).unwrap().transform(), req.transform);
        let new = request(EntityKind::Player, 1, 100.0).transform;
        sim.relocate(id, new).unwrap();
        assert_eq!(sim.entities().get(id).unwrap().transform(), new);
    }

    #[test]
    fn records_spawn_tick_and_survives_steps() {
        let mut sim = Simulation::default();
        sim.step();
        let id = sim.spawn(request(EntityKind::Creature, 1, 10.0)).unwrap();
        sim.step();
        assert_eq!(sim.entities().get(id).unwrap().spawned_at_tick(), 1);
    }

    #[test]
    fn capacity_is_bounded() {
        let mut sim = Simulation::default();
        let req = request(EntityKind::Object, 1, 10.0);
        for _ in 0..MAX_ENTITIES {
            sim.spawn(req).unwrap();
        }
        assert_eq!(sim.spawn(req), Err(EntityError::CapacityReached));
        assert_eq!(sim.entities().len(), MAX_ENTITIES);
    }
}
