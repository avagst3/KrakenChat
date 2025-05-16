use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::enums::{Media, StatusCode};

#[derive(Serialize)]
pub struct ClientMessage{
    pub client_id:Uuid,
    pub target_id:Uuid,
    pub media:Media,
    pub content:String,
}

