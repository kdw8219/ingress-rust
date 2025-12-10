use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct Pos {
    pub robot_id: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub orig_x: f64,
    pub orig_y: f64,
    pub orig_z: f64,
    pub orig_w: f64,
    pub linear_speed: f64,
    pub angular_speed: f64,
    pub timestamp: String,
}