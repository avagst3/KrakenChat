use serde::{Deserialize, Serialize};

use crate::modules::crypto::elliptic::Point;

#[derive(Serialize,Deserialize)]
pub struct KeyPoint{
    pub x: String,
    pub y:String,
}

impl KeyPoint {
    pub fn from_point(point:Point) -> KeyPoint {
        KeyPoint { x: point.x.to_string(), y: point.y.to_string() }
    }
}