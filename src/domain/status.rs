use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct Status {
    pub robot_id: String,
    pub battery: f64,
    pub status: String,
    pub error: String,
    pub timestamp: String,
}