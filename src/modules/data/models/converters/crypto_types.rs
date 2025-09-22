use serde::{Deserialize, Serialize};

#[derive(Serialize,Deserialize)]
pub struct KeyPoint{
    pub x: String,
    pub y:String,
}