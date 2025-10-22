use std::str::FromStr;

use num_bigint::BigUint;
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
    pub fn to_point(&self) -> Point {
        Point { x: BigUint::from_str(&self.x.as_str()).unwrap(), y: BigUint::from_str(&self.y.as_str()).unwrap() }
    }
}