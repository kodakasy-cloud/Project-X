use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct WorldStatus {
    pub api_version: u32,
    pub version: String,
    pub day: u64,
    pub second_of_day: u32,
}
