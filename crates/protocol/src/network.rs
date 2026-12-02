use crate::VisualEntity;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ClientMessage {
    Ping { nonce: u32 },
    Move { dx: f32, dy: f32 },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    Welcome {
        protocol: u32,
    },
    Pong {
        nonce: u32,
    },
    WorldFrame {
        tick: u64,
        x: f32,
        y: f32,
        facing: String,
        entities: Vec<VisualEntity>,
    },
}
