use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::{data::models::converters::crypto_types::KeyPoint, model::enums::Media};


#[derive(Deserialize)]
pub struct ServerComMessage{
    pub sender_id : Uuid,
    pub media:Media,
    pub content:String
}

#[derive(Deserialize)]
pub struct LogDataMessage{
    pub profile_picture:String,
    pub server_point: KeyPoint,
}

