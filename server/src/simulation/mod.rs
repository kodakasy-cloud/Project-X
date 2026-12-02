//! Tokio owns scheduling; game-core owns simulation rules.
use axum::{Extension, Json, http::StatusCode};
use project_x_game_core::{
    entities::{EntityId, EntityKind, Facing, SpawnRequest, Transform},
    simulation::{Position, Simulation, TICK_MILLIS, TICKS_PER_SECOND},
};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::{
    sync::watch,
    task::JoinHandle,
    time::{Instant, MissedTickBehavior, interval_at},
};

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Snapshot {
    tick: u64,
    target_tps: u32,
    observed_tps: Option<f64>,
    region_count: usize,
    entity_count: usize,
}

impl Default for Snapshot {
    fn default() -> Self {
        Self {
            tick: 0,
            target_tps: TICKS_PER_SECOND,
            observed_tps: None,
            region_count: Simulation::default().regions().len(),
            entity_count: 0,
        }
    }
}

#[derive(Clone)]
pub struct Feed {
    snapshots: watch::Receiver<Snapshot>,
    runtime: Arc<Mutex<Runtime>>,
    save_gate: Arc<tokio::sync::Mutex<()>>,
}
struct Runtime {
    world: Simulation,
    players: BTreeMap<String, Input>,
    pending: BTreeMap<String, (f32, f32)>,
    stopping: bool,
}
struct Input {
    id: EntityId,
    dx: f32,
    dy: f32,
    last: Instant,
}
pub struct Player {
    feed: Feed,
    username: String,
    id: EntityId,
}
impl Feed {
    #[cfg(test)]
    pub fn join(&self, username: String) -> Option<Player> {
        self.join_at(username, None)
    }
    pub async fn join_saved(
        &self,
        username: String,
        db: &project_x_persistence::Database,
    ) -> Result<Option<Player>, axum::http::StatusCode> {
        let _gate = self.save_gate.lock().await;
        let position = tokio::time::timeout(Duration::from_secs(5), db.load_position(&username))
            .await
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        Ok(self.join_at(username, position))
    }
    fn join_at(&self, username: String, saved: Option<(f32, f32)>) -> Option<Player> {
        let mut rt = self.runtime.lock().ok()?;
        if rt.stopping
            || rt.pending.len() >= 1024
            || rt.players.len() >= 32
            || rt.players.contains_key(&username)
        {
            return None;
        }
        let (x, y) = rt
            .pending
            .get(&username)
            .copied()
            .or(saved)
            .filter(|&(x, y)| project_x_game_core::movement::walkable(x, y))
            .unwrap_or((560., 450.));
        let id = rt
            .world
            .spawn(SpawnRequest {
                kind: EntityKind::Player,
                transform: Transform {
                    region_id: 1,
                    position: Position::new(x, y)?,
                    facing: Facing::South,
                },
            })
            .ok()?;
        rt.players.insert(
            username.clone(),
            Input {
                id,
                dx: 0.,
                dy: 0.,
                last: Instant::now(),
            },
        );
        Some(Player {
            feed: self.clone(),
            username,
            id,
        })
    }
    pub fn stop(&self) {
        if let Ok(mut rt) = self.runtime.lock() {
            rt.stopping = true;
        }
    }
    pub async fn flush(&self, db: &project_x_persistence::Database) -> Result<(), std::io::Error> {
        let _gate = self.save_gate.lock().await;
        let positions: Vec<_> = {
            let rt = self
                .runtime
                .lock()
                .map_err(|_| std::io::Error::other("simulation lock"))?;
            let mut positions = rt.pending.clone();
            for (name, input) in &rt.players {
                if let Some(entity) = rt.world.entities().get(input.id) {
                    positions.insert(name.clone(), entity.transform().position.coordinates());
                }
            }
            positions.into_iter().collect()
        };
        if positions.is_empty() {
            return Ok(());
        }
        tokio::time::timeout(Duration::from_secs(15), db.save_positions(&positions))
            .await
            .map_err(|_| std::io::Error::other("position transaction timeout"))?
            .map_err(|_| std::io::Error::other("position transaction failed"))?;
        let mut rt = self
            .runtime
            .lock()
            .map_err(|_| std::io::Error::other("simulation lock"))?;
        for (name, position) in positions {
            if rt.pending.get(&name) == Some(&position) {
                rt.pending.remove(&name);
            }
        }
        Ok(())
    }
}
mod player;

impl Runtime {
    fn step(&mut self) {
        if self.stopping {
            return;
        }
        for input in self.players.values() {
            if input.last.elapsed() > Duration::from_millis(350) {
                continue;
            }
            if let Some(entity) = self.world.entities().get(input.id) {
                let next =
                    project_x_game_core::movement::advance(entity.transform(), input.dx, input.dy);
                let _ = self.world.relocate(input.id, next);
            }
        }
        self.world.step();
    }
}

fn initial_world() -> Simulation {
    let mut world = Simulation::default();
    // Logical test entities only. No authenticated account or visual sprite is attached.
    for (kind, x) in [
        (EntityKind::Npc, 540.0),
        (EntityKind::Creature, 320.0),
        (EntityKind::Object, 280.0),
    ] {
        world
            .spawn(SpawnRequest {
                kind,
                transform: Transform {
                    region_id: 1,
                    position: Position::new(x, 400.0).expect("finite test position"),
                    facing: Facing::South,
                },
            })
            .expect("valid built-in test entity");
    }
    world
}

pub fn start() -> (Feed, JoinHandle<()>) {
    let world = initial_world();
    let (sender, receiver) = watch::channel(Snapshot {
        entity_count: world.entities().len(),
        ..Snapshot::default()
    });
    let runtime = Arc::new(Mutex::new(Runtime {
        world,
        players: BTreeMap::new(),
        pending: BTreeMap::new(),
        stopping: false,
    }));
    let shared = runtime.clone();
    let task = tokio::spawn(async move {
        let period = Duration::from_millis(TICK_MILLIS);
        let mut sample_start = Instant::now();
        let mut sample_tick = 0;
        let mut measured = None;
        let mut timer = interval_at(sample_start + period, period);
        // Do not queue an unbounded backlog if the server stalls.
        timer.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                _ = sender.closed() => break,
                _ = timer.tick() => {
                    let Ok(mut rt)=shared.lock() else { break; };
                    rt.step();
                    let world=&rt.world;
                    let now = Instant::now();
                    let elapsed = now.duration_since(sample_start);
                    if elapsed >= Duration::from_secs(1) {
                        measured = Some((world.tick() - sample_tick) as f64 / elapsed.as_secs_f64());
                        sample_start = now;
                        sample_tick = world.tick();
                    }
                    sender.send_replace(Snapshot {
                        tick: world.tick(),
                        target_tps: TICKS_PER_SECOND,
                        observed_tps: measured,
                        region_count: world.regions().len(),
                        entity_count: world.entities().len(),
                    });
                }
            }
        }
    });
    (
        Feed {
            snapshots: receiver,
            runtime,
            save_gate: Arc::new(tokio::sync::Mutex::new(())),
        },
        task,
    )
}

pub async fn status(Extension(feed): Extension<Feed>) -> Result<Json<Snapshot>, StatusCode> {
    if feed.snapshots.has_changed().is_err() {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    let snapshot = *feed.snapshots.borrow();
    Ok(Json(snapshot))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn reconnect_restores_pending_position() {
        let (feed, task) = start();
        let player = feed.join_at("alice".into(), Some((200., 400.))).unwrap();
        player.input(1., 0.);
        feed.runtime.lock().unwrap().step();
        drop(player);
        let player = feed.join_at("alice".into(), Some((300., 400.))).unwrap();
        assert_eq!(
            feed.runtime
                .lock()
                .unwrap()
                .world
                .entities()
                .get(player.id)
                .unwrap()
                .transform()
                .position
                .coordinates(),
            (208., 400.)
        );
        feed.stop();
        assert!(player.snapshot().is_none());
        assert!(feed.join("bob".into()).is_none());
        drop(player);
        drop(feed);
        task.await.unwrap();
    }
    #[tokio::test]
    async fn capacity_simulation_smoke() {
        let (feed, task) = start();
        let players: Vec<_> = (0..32)
            .map(|i| feed.join(format!("load{i}")).unwrap())
            .collect();
        for player in &players {
            player.input(1., 0.);
        }
        for _ in 0..100 {
            feed.runtime.lock().unwrap().step();
        }
        for player in &players {
            assert!(player.snapshot().is_some());
        }
        drop(players);
        drop(feed);
        task.await.unwrap();
    }
    #[tokio::test]
    async fn peers_appear_and_disappear() {
        let (feed, task) = start();
        let a = feed.join("alice".into()).unwrap();
        let b = feed.join("bob".into()).unwrap();
        let Some(project_x_protocol::ServerMessage::WorldFrame { entities, .. }) = a.snapshot()
        else {
            panic!("missing frame")
        };
        assert!(
            entities
                .iter()
                .any(|e| e.id == b.id.value() && e.kind == "player")
        );
        assert!(!entities.iter().any(|e| e.id == a.id.value()));
        drop(b);
        let Some(project_x_protocol::ServerMessage::WorldFrame { entities, .. }) = a.snapshot()
        else {
            panic!("missing frame")
        };
        assert_eq!(entities.len(), 3);
        drop(a);
        drop(feed);
        task.await.unwrap();
    }

    #[tokio::test]
    async fn player_capacity_is_bounded() {
        let (feed, task) = start();
        let players: Vec<_> = (0..32)
            .map(|i| feed.join(format!("test{i}")).unwrap())
            .collect();
        assert!(feed.join("overflow".into()).is_none());
        drop(players);
        drop(feed);
        task.await.unwrap();
    }

    #[tokio::test]
    async fn player_lifecycle_and_movement() {
        let (feed, task) = start();
        let player = feed.join("test_player".into()).unwrap();
        assert!(feed.join("test_player".into()).is_none());
        player.input(1., 0.);
        {
            let mut rt = feed.runtime.lock().unwrap();
            rt.step();
            let position = rt
                .world
                .entities()
                .get(player.id)
                .unwrap()
                .transform()
                .position
                .coordinates();
            assert_eq!(position, (568., 450.));
        }
        drop(player);
        assert_eq!(feed.runtime.lock().unwrap().world.entities().len(), 3);
        drop(feed);
        task.await.unwrap();
    }

    #[tokio::test]
    async fn simulation_advances_without_clients() {
        let (mut feed, task) = start();
        tokio::time::timeout(Duration::from_secs(2), feed.snapshots.changed())
            .await
            .unwrap()
            .unwrap();
        assert!(feed.snapshots.borrow().tick >= 1);
        assert_eq!(feed.snapshots.borrow().entity_count, 3);
        drop(feed);
        tokio::time::timeout(Duration::from_secs(2), task)
            .await
            .unwrap()
            .unwrap();
    }
}
