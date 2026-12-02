use super::{Entity, EntityId, EntityKind, Transform};
use crate::simulation::Region;
use std::collections::BTreeMap;

pub const MAX_ENTITIES: usize = 16_384;

#[derive(Debug, Clone, Copy)]
pub struct SpawnRequest {
    pub kind: EntityKind,
    pub transform: Transform,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityError {
    UnknownRegion,
    OutsideRegion,
    CapacityReached,
    IdExhausted,
    NotFound,
}

#[derive(Debug, Default)]
pub struct Registry {
    last_id: u64,
    entities: BTreeMap<EntityId, Entity>,
}

impl Registry {
    pub fn len(&self) -> usize {
        self.entities.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }

    pub fn get(&self, id: EntityId) -> Option<&Entity> {
        self.entities.get(&id)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Entity> {
        self.entities.values()
    }

    pub(crate) fn spawn(
        &mut self,
        request: SpawnRequest,
        regions: &[Region],
        tick: u64,
    ) -> Result<EntityId, EntityError> {
        validate(request.transform, regions)?;
        if self.len() >= MAX_ENTITIES {
            return Err(EntityError::CapacityReached);
        }
        let next = self
            .last_id
            .checked_add(1)
            .ok_or(EntityError::IdExhausted)?;
        let id = EntityId(next);
        self.entities.insert(
            id,
            Entity {
                id,
                kind: request.kind,
                transform: request.transform,
                spawned_at_tick: tick,
            },
        );
        self.last_id = next;
        Ok(id)
    }

    pub(crate) fn despawn(&mut self, id: EntityId) -> Result<Entity, EntityError> {
        self.entities.remove(&id).ok_or(EntityError::NotFound)
    }

    pub(crate) fn relocate(
        &mut self,
        id: EntityId,
        transform: Transform,
        regions: &[Region],
    ) -> Result<(), EntityError> {
        validate(transform, regions)?;
        let entity = self.entities.get_mut(&id).ok_or(EntityError::NotFound)?;
        entity.transform = transform;
        Ok(())
    }
}

fn validate(transform: Transform, regions: &[Region]) -> Result<(), EntityError> {
    let region = regions
        .iter()
        .find(|region| region.id == transform.region_id)
        .ok_or(EntityError::UnknownRegion)?;
    if !region.contains(transform.position) {
        return Err(EntityError::OutsideRegion);
    }
    Ok(())
}
