use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct VisualEntity {
    pub id: u64,
    pub x: f32,
    pub y: f32,
    pub kind: String,
    pub facing: String,
    pub name: Option<String>,
}
