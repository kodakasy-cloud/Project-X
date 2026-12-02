use super::{EntityKind, Facing, Instant, Player};

impl Player {
    pub fn input(&self, dx: f32, dy: f32) {
        if let Ok(mut rt) = self.feed.runtime.lock()
            && let Some(input) = rt.players.get_mut(&self.username)
        {
            input.dx = dx;
            input.dy = dy;
            input.last = Instant::now();
        }
    }
    pub fn snapshot(&self) -> Option<project_x_protocol::ServerMessage> {
        let rt = self.feed.runtime.lock().ok()?;
        if rt.stopping {
            return None;
        }
        let own = rt.world.entities().get(self.id)?;
        let (x, y) = own.transform().position.coordinates();
        let facing = match own.transform().facing {
            Facing::North => "north",
            Facing::South => "south",
            Facing::East => "east",
            Facing::West => "west",
        };
        let entities = rt
            .world
            .entities()
            .iter()
            .filter(|e| e.id() != self.id && e.transform().region_id == own.transform().region_id)
            .map(|e| {
                let (x, y) = e.transform().position.coordinates();
                let kind = match e.kind() {
                    EntityKind::Player => "player",
                    EntityKind::Npc => "npc",
                    EntityKind::Creature => "creature",
                    EntityKind::Object => "object",
                };
                let facing = match e.transform().facing {
                    Facing::North => "north",
                    Facing::South => "south",
                    Facing::East => "east",
                    Facing::West => "west",
                };
                // Do not expose account usernames as public character names.
                let name = (e.kind() == EntityKind::Player)
                    .then(|| format!("Viajante {}", e.id().value()));
                project_x_protocol::VisualEntity {
                    id: e.id().value(),
                    x,
                    y,
                    kind: kind.into(),
                    facing: facing.into(),
                    name,
                }
            })
            .collect();
        Some(project_x_protocol::ServerMessage::WorldFrame {
            tick: rt.world.tick(),
            x,
            y,
            facing: facing.into(),
            entities,
        })
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        if let Ok(mut rt) = self.feed.runtime.lock() {
            if let Some(entity) = rt.world.entities().get(self.id) {
                let position = entity.transform().position.coordinates();
                rt.pending.insert(self.username.clone(), position);
            }
            rt.players.remove(&self.username);
            let _ = rt.world.despawn(self.id);
        }
    }
}
